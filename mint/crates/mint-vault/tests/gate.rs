use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use bitcoin::{Address, ScriptBuf};
use mint_core::{ChainSource, LabNetwork, LedgerStore, MemoryChain, WatchedDescriptor};
use mint_vault::lab::{LabKey, lab_key};
use mint_vault::{
    BsslTemplate, GateError, LabCoSigner, TillResolver, Vault, VaultGate, VaultPolicy,
    WatchedVault, finalize, sign_psbt,
};
use quay::{ActionKind, Decision, GovernedRequest, Ledger, Profile, Role, Status, actor};

const NET: LabNetwork = LabNetwork::Regtest;
const FUNDING: u64 = 1_000_000;
const REFILL: u64 = 250_000;
const DELAY: u32 = 6;

struct FixedTill(Address);

#[async_trait]
impl TillResolver for FixedTill {
    async fn till_address(&self, _intent_id: &str) -> Result<Address, GateError> {
        Ok(self.0.clone())
    }
}

struct Keys {
    a: LabKey,
    b: LabKey,
    c: LabKey,
}

fn keys() -> Keys {
    Keys {
        a: lab_key(&[1u8; 32], NET).expect("a"),
        b: lab_key(&[2u8; 32], NET).expect("b"),
        c: lab_key(&[3u8; 32], NET).expect("c"),
    }
}

fn bssl(keys: &Keys, fallback: u32, recovery: u32) -> VaultPolicy {
    VaultPolicy::Bitvault(BsslTemplate {
        key_a: keys.a.expression.clone(),
        key_b: keys.b.expression.clone(),
        key_c: keys.c.expression.clone(),
        delay_blocks: DELAY,
        fallback_height: fallback,
        recovery_height: recovery,
    })
}

fn temp_dir(tag: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("mint-vault-{tag}-{stamp}"));
    std::fs::create_dir_all(&dir).expect("dir");
    dir
}

fn ledger_store(dir: &std::path::Path) -> LedgerStore {
    let profile = Profile::from_toml_str(
        r#"
name = "vault-test"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["vault_rebalance"]
connectors = ["bitvault-vault", "descriptor-vault"]
destinations = ["till-onchain"]
units = ["sat"]
"#,
    )
    .expect("profile");
    let store = LedgerStore::open(dir.join("ledger.json"), "vault-gate");
    store
        .create_if_missing(&Ledger::from_profile(profile))
        .expect("ledger");
    store
}

fn approve_rebalance(store: &LedgerStore, connector: &str, amount: u64) -> String {
    store
        .update_as(|ledger| {
            let id = ledger.create_governed_intent(
                &actor("maker-1", Role::Maker),
                GovernedRequest::movement(
                    ActionKind::VaultRebalance,
                    connector,
                    "till-onchain",
                    "sat",
                    amount,
                    "ticket-7",
                ),
                "t0",
            )?;
            ledger.decide(
                &actor("checker-1", Role::Checker),
                &id,
                Decision::Approve,
                "t1",
            )?;
            Ok(id)
        })
        .expect("intent")
}

fn till_address() -> Address {
    let key = lab_key(&[9u8; 32], NET).expect("till key");
    let desc = WatchedDescriptor::parse(
        &format!("tr({})", key.expression.replace("/0/*", "/0/0")),
        NET,
    )
    .expect("till descriptor");
    desc.address(0).expect("address")
}

struct Rig {
    dir: PathBuf,
    chain: Arc<MemoryChain>,
    vault: Arc<WatchedVault>,
    gate: VaultGate,
    store: LedgerStore,
    till: Address,
    keys: Keys,
}

async fn rig(tag: &str, policy: VaultPolicy) -> Rig {
    let dir = temp_dir(tag);
    let chain = Arc::new(MemoryChain::new());
    let keys = keys();
    let vault = Arc::new(
        WatchedVault::new(
            "vault-reserve".parse().expect("name"),
            policy,
            NET,
            10,
            0,
            chain.clone() as Arc<dyn ChainSource>,
        )
        .expect("vault"),
    );
    chain.fund(
        &vault.descriptor().script_pubkey(0).expect("script"),
        FUNDING,
    );
    let store = ledger_store(&dir);
    let till = till_address();
    let gate = VaultGate::new(
        NET,
        store.clone(),
        vec![vault.clone()],
        Arc::new(LabCoSigner::new(keys.c.master, NET).expect("cosigner")),
        Arc::new(FixedTill(till.clone())),
        5_000,
        dir.join("pending.json"),
    )
    .expect("gate");
    Rig {
        dir,
        chain,
        vault,
        gate,
        store,
        till,
        keys,
    }
}

#[tokio::test]
async fn bitvault_refill_waits_out_the_delay_then_releases() {
    let rig = rig("refill", bssl(&keys(), 400, 900)).await;
    assert_eq!(rig.vault.watch_balance().await.expect("balance"), FUNDING);
    let intent = approve_rebalance(&rig.store, "bitvault-vault", REFILL);

    let mut psbt = rig
        .vault
        .propose_spend(REFILL, &rig.till.script_pubkey(), 1_000)
        .await
        .expect("proposal");
    assert!(sign_psbt(&mut psbt, &rig.keys.a.master).expect("sign a") > 0);
    let spend = rig.gate.cosign(&intent, psbt).await.expect("cosign");
    assert_eq!(spend.release_height, rig.chain.height() + DELAY);

    assert!(rig.gate.release_due().await.expect("early").is_empty());
    rig.chain.mine(DELAY - 1);
    assert!(
        rig.gate
            .release_due()
            .await
            .expect("still early")
            .is_empty()
    );
    rig.chain.mine(1);
    let released = rig.gate.release_due().await.expect("release");
    assert_eq!(released, vec![spend.txid]);
    rig.chain.mine(1);

    assert_eq!(
        rig.vault.watch_balance().await.expect("balance"),
        FUNDING - REFILL - 1_000
    );
    let ledger = rig.store.read().expect("ledger");
    let recorded = ledger.intent(&intent).expect("intent");
    assert_eq!(recorded.status, Status::Executed);
    assert_eq!(
        recorded.outcome_ref.as_deref(),
        Some(spend.txid.to_string().as_str())
    );
    assert!(
        ledger
            .evidence()
            .iter()
            .any(|event| event.kind == "vault.cosigned")
    );
    let _ = std::fs::remove_dir_all(&rig.dir);
}

#[tokio::test]
async fn gate_refuses_spends_that_do_not_match_the_intent() {
    let rig = rig("refuse", bssl(&keys(), 400, 900)).await;
    let intent = approve_rebalance(&rig.store, "bitvault-vault", REFILL);

    let elsewhere = lab_key(&[42u8; 32], NET).expect("other");
    let other = WatchedDescriptor::parse(
        &format!("tr({})", elsewhere.expression.replace("/0/*", "/0/0")),
        NET,
    )
    .expect("other")
    .address(0)
    .expect("address");

    fn refused<T: std::fmt::Debug>(result: Result<T, GateError>, why: &str) {
        match result {
            Err(GateError::Refused(_)) => {}
            other => panic!("{why}: expected a refusal, got {other:?}"),
        }
    }

    let wrong_address = rig
        .vault
        .propose_spend(REFILL, &other.script_pubkey(), 1_000)
        .await
        .expect("proposal");
    refused(
        rig.gate.check(&intent, &wrong_address).await,
        "wrong address",
    );

    let wrong_amount = rig
        .vault
        .propose_spend(REFILL + 1, &rig.till.script_pubkey(), 1_000)
        .await
        .expect("proposal");
    refused(rig.gate.check(&intent, &wrong_amount).await, "wrong amount");

    let mut short_delay = rig
        .vault
        .propose_spend(REFILL, &rig.till.script_pubkey(), 1_000)
        .await
        .expect("proposal");
    short_delay.unsigned_tx.lock_time =
        bitcoin::absolute::LockTime::from_height(rig.chain.height() + 1).expect("height");
    refused(rig.gate.check(&intent, &short_delay).await, "short delay");

    let mut extra_output = rig
        .vault
        .propose_spend(REFILL, &rig.till.script_pubkey(), 1_000)
        .await
        .expect("proposal");
    extra_output.unsigned_tx.output.push(bitcoin::TxOut {
        value: bitcoin::Amount::from_sat(1_000),
        script_pubkey: other.script_pubkey(),
    });
    extra_output.outputs.push(Default::default());
    refused(rig.gate.check(&intent, &extra_output).await, "extra output");

    let big_fee = rig
        .vault
        .propose_spend(REFILL, &rig.till.script_pubkey(), 50_000)
        .await
        .expect("proposal");
    refused(rig.gate.check(&intent, &big_fee).await, "fee cap");

    let unsigned = rig
        .vault
        .propose_spend(REFILL, &rig.till.script_pubkey(), 1_000)
        .await
        .expect("proposal");
    refused(
        rig.gate.cosign(&intent, unsigned).await,
        "no maker signature",
    );

    let unapproved = rig
        .vault
        .propose_spend(REFILL, &rig.till.script_pubkey(), 1_000)
        .await
        .expect("proposal");
    assert!(matches!(
        rig.gate.cosign("int-999", unapproved).await,
        Err(GateError::NotApproved(_))
    ));
    assert!(rig.gate.pending().await.is_empty());
    let _ = std::fs::remove_dir_all(&rig.dir);
}

#[tokio::test]
async fn cancel_during_the_delay_drops_the_spend() {
    let rig = rig("cancel", bssl(&keys(), 400, 900)).await;
    let intent = approve_rebalance(&rig.store, "bitvault-vault", REFILL);
    let mut psbt = rig
        .vault
        .propose_spend(REFILL, &rig.till.script_pubkey(), 1_000)
        .await
        .expect("proposal");
    sign_psbt(&mut psbt, &rig.keys.a.master).expect("sign");
    rig.gate.cosign(&intent, psbt).await.expect("cosign");
    rig.gate
        .cancel(&intent, "key A reported lost during the delay")
        .await
        .expect("cancel");
    rig.chain.mine(DELAY + 1);
    assert!(rig.gate.release_due().await.expect("release").is_empty());
    assert_eq!(rig.vault.watch_balance().await.expect("balance"), FUNDING);
    let ledger = rig.store.read().expect("ledger");
    assert_eq!(
        ledger.intent(&intent).expect("intent").status,
        Status::Failed
    );
    let _ = std::fs::remove_dir_all(&rig.dir);
}

#[tokio::test]
async fn user_fallback_needs_no_cosigner_after_its_timelock() {
    let keys = keys();
    let fallback = 30;
    let rig = rig("fallback", bssl(&keys, fallback, 60)).await;
    let exit = till_address();

    let mut early = rig
        .vault
        .propose_spend(REFILL, &exit.script_pubkey(), 1_000)
        .await
        .expect("proposal");
    sign_psbt(&mut early, &rig.keys.a.master).expect("sign a");
    sign_psbt(&mut early, &rig.keys.b.master).expect("sign b");
    assert!(
        finalize(early).is_err(),
        "A and B alone cannot spend before the fallback height"
    );

    rig.chain.mine(fallback);
    let mut late = rig
        .vault
        .propose_spend(REFILL, &exit.script_pubkey(), 1_000)
        .await
        .expect("proposal");
    late.unsigned_tx.lock_time =
        bitcoin::absolute::LockTime::from_height(fallback).expect("height");
    sign_psbt(&mut late, &rig.keys.a.master).expect("sign a");
    sign_psbt(&mut late, &rig.keys.b.master).expect("sign b");
    let tx = finalize(late).expect("fallback spend finalizes without key C");
    rig.chain.broadcast(&tx).await.expect("broadcast");
    rig.chain.mine(1);
    assert_eq!(
        rig.vault.watch_balance().await.expect("balance"),
        FUNDING - REFILL - 1_000
    );
    let _ = std::fs::remove_dir_all(&rig.dir);
}

#[tokio::test]
async fn descriptor_vaults_use_the_same_gate() {
    let keys = keys();
    let policy = VaultPolicy::Descriptor {
        descriptor: format!(
            "wsh(and_v(v:pk({}),pk({})))",
            keys.a.expression, keys.c.expression
        ),
        min_delay_blocks: 0,
    };
    let rig = rig("descriptor", policy).await;
    let intent = approve_rebalance(&rig.store, "descriptor-vault", REFILL);
    let mut psbt = rig
        .vault
        .propose_spend(REFILL, &rig.till.script_pubkey(), 1_000)
        .await
        .expect("proposal");
    sign_psbt(&mut psbt, &rig.keys.a.master).expect("sign a");
    let spend = rig.gate.cosign(&intent, psbt).await.expect("cosign");
    let released = rig.gate.release_due().await.expect("release");
    assert_eq!(released, vec![spend.txid]);
    let _ = std::fs::remove_dir_all(&rig.dir);
}

#[test]
fn software_keys_are_regtest_only() {
    assert!(lab_key(&[1u8; 32], LabNetwork::Signet).is_err());
    let key = lab_key(&[1u8; 32], NET).expect("key");
    assert!(LabCoSigner::new(key.master, LabNetwork::Signet).is_err());
    let template = BsslTemplate {
        key_a: key.expression.clone(),
        key_b: key.expression.clone(),
        key_c: key.expression,
        delay_blocks: 3,
        fallback_height: 10,
        recovery_height: 20,
    };
    assert!(
        template.validate(LabNetwork::Signet).is_err(),
        "signet needs 12..=2160 blocks"
    );
    assert!(template.validate(NET).is_ok());
    let _ = ScriptBuf::new();
}
