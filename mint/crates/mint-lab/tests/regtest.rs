//! Scenarios against a live BLVM regtest node. Enabled with the
//! `regtest-e2e` feature; `lab/regtest-e2e.sh` starts the node and runs them.
//!
//! - BLVM_RPC_URL (default http://127.0.0.1:18443)
//! - BLVM_COOKIE (default ./data/.cookie)
#![cfg(feature = "regtest-e2e")]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use bitcoin::Address;
use mint_core::tokens::hash_token;
use mint_core::{
    ChainSource, LabNetwork, LedgerStore, MintdConfig, RpcAuth, RpcChain, WatchedDescriptor,
};
use mint_lab::lab_lp::LabLp;
use mint_lab::{CoreBank, Desk};
use mint_vault::lab::lab_key;
use mint_vault::{
    BsslTemplate, GateError, LabCoSigner, TillResolver, Vault, VaultGate, VaultPolicy,
    WatchedVault, finalize, sign_psbt,
};
use quay::{ActionKind, Decision, GovernedRequest, Ledger, Profile, Role, Status, actor};
use rand::RngCore;

const NET: LabNetwork = LabNetwork::Regtest;

fn rpc_url() -> String {
    std::env::var("BLVM_RPC_URL").unwrap_or_else(|_| "http://127.0.0.1:18443".into())
}

fn cookie() -> PathBuf {
    PathBuf::from(std::env::var("BLVM_COOKIE").unwrap_or_else(|_| "data/.cookie".into()))
}

fn chain() -> RpcChain {
    RpcChain::new(rpc_url(), RpcAuth::Cookie { path: cookie() }).expect("rpc")
}

fn rpc_parts() -> (String, u16, String, String) {
    let url = rpc_url();
    let hostport = url.trim_start_matches("http://").trim_end_matches('/');
    let (host, port) = hostport.rsplit_once(':').expect("port");
    let text = std::fs::read_to_string(cookie()).expect("cookie");
    let (user, password) = text.trim().split_once(':').expect("cookie format");
    (
        host.to_string(),
        port.parse().expect("port"),
        user.to_string(),
        password.to_string(),
    )
}

fn seed32() -> [u8; 32] {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes
}

fn seed64() -> [u8; 64] {
    let mut bytes = [0u8; 64];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes
}

fn tr_address(seed: [u8; 32]) -> Address {
    let key = lab_key(&seed, NET).expect("key");
    WatchedDescriptor::parse(
        &format!("tr({})", key.expression.replace("/0/*", "/0/0")),
        NET,
    )
    .expect("descriptor")
    .address(0)
    .expect("address")
}

fn scratch(tag: &str) -> PathBuf {
    let suffix: String = seed32()[..4]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let dir = std::env::temp_dir().join(format!("quay-regtest-{tag}-{suffix}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dir");
    dir
}

fn lab_ledger(dir: &Path) -> LedgerStore {
    let store = LedgerStore::open(dir.join("ledger.json"), "regtest");
    store
        .create_if_missing(&Ledger::from_profile(
            Profile::load(mint_lab::lab::repo_profile("credit-union-mint")).expect("profile"),
        ))
        .expect("ledger");
    store
}

struct FixedTill(Address);

#[async_trait]
impl TillResolver for FixedTill {
    async fn till_address(&self, _intent_id: &str) -> Result<Address, GateError> {
        Ok(self.0.clone())
    }
}

/// What runs on BLVM today: the mint starts on its real LDK backend and
/// reports the LDK door, and the lab LP's LDK wallet syncs its funds from
/// BLVM and broadcasts a channel funding transaction BLVM accepts into its
/// mempool.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn mint_and_lab_lp_run_ldk_against_blvm() {
    let rpc = chain();
    NET.check_node_chain(&rpc.chain_name().await.expect("chain"))
        .expect("regtest node");
    let burn = tr_address(seed32()).to_string();
    let dir = scratch("ldk");
    let (app, mint_node, _cashu_url, server) = start_ldk_mint(&dir, &rpc).await;
    let status = app.status().await.expect("status");
    let door = status
        .doors
        .iter()
        .find(|door| door.connector == "ldk-lightning")
        .expect("door");
    assert_eq!(door.balance, Some(0), "{door:?}");

    let (host, port, user, password) = rpc_parts();
    let lp = LabLp::start(
        &dir.join("lp"),
        (&host, port, &user, &password),
        "127.0.0.1:19736",
    )
    .expect("lab LP");
    rpc.generate_to_address(1, &lp.new_address().expect("address"))
        .await
        .expect("fund the LP");
    rpc.generate_to_address(101, &burn).await.expect("mature");
    lp.wait_for("LP funds", Duration::from_secs(90), |lp| {
        lp.onchain_balance() > 0
    })
    .await
    .expect("LP sees its funds through BLVM");
    lp.open_channel(&mint_node, "127.0.0.1:19735", 2_000_000, 500_000_000)
        .expect("open channel");
    lp.wait_for("a funding transaction", Duration::from_secs(30), |lp| {
        lp.channel_summary()
            .iter()
            .any(|line| line.contains("funding=Some"))
    })
    .await
    .expect("funding broadcast");

    server.abort();
    lp.stop();
    app.shutdown().await.expect("shutdown");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Starts the enclosed mint on LDK against BLVM and serves it.
async fn start_ldk_mint(
    dir: &Path,
    rpc: &RpcChain,
) -> (
    Arc<quay_mintd::EnclosedMint>,
    String,
    String,
    tokio::task::JoinHandle<Result<(), quay_mintd::MintdError>>,
) {
    let mut entropy = [0u8; 16];
    for name in ["mint", "ldk"] {
        rand::thread_rng().fill_bytes(&mut entropy);
        std::fs::write(
            dir.join(format!("{name}.mnemonic")),
            bip39::Mnemonic::from_entropy(&entropy)
                .expect("mnemonic")
                .to_string(),
        )
        .expect("write");
    }
    lab_ledger(dir);
    let cashu = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let admin = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let cashu_url = format!("http://{}", cashu.local_addr().expect("addr"));
    let config = MintdConfig::from_toml_str(&format!(
        r#"
network = "regtest"

[node]
rpc_url = "{url}"
auth = {{ kind = "cookie", path = "{cookie}" }}

[quay]
ledger = "{ledger}"
service_id = "quay-mintd"

[enclosure]
listen = "{cashu_addr}"
admin_listen = "{admin_addr}"
admin_token_sha256 = "{admin_hash}"
auditor_token_sha256 = "{auditor_hash}"

[[desks]]
name = "treasury"
token_sha256 = "{treasury_hash}"
treasury = true

[[desks]]
name = "lightning-ops"
token_sha256 = "{desk_hash}"

[mint]
data_dir = "{data}"
units = ["sat"]
sync_interval_secs = 3600

[signatory]
mode = "embedded"
mnemonic_file = "{mint_mnemonic}"

[lightning]
backend = "ldk"
storage_dir = "{ldk_dir}"
listen = ["127.0.0.1:19735"]
mnemonic_file = "{ldk_mnemonic}"
"#,
        url = rpc_url(),
        cookie = cookie().display(),
        ledger = dir.join("ledger.json").display(),
        cashu_addr = cashu.local_addr().expect("addr"),
        admin_addr = admin.local_addr().expect("addr"),
        admin_hash = hash_token("regtest-admin"),
        auditor_hash = hash_token("regtest-auditor"),
        treasury_hash = hash_token("regtest-treasury"),
        desk_hash = hash_token(DESK_TOKEN),
        data = dir.join("data").display(),
        mint_mnemonic = dir.join("mint.mnemonic").display(),
        ldk_dir = dir.join("ldk").display(),
        ldk_mnemonic = dir.join("ldk.mnemonic").display(),
    ))
    .expect("config");
    let app = quay_mintd::EnclosedMint::start(config, Arc::new(rpc.clone()))
        .await
        .expect("the mint starts with LDK against BLVM");
    let mint_node = app.lightning_node_id().expect("mint node id");
    let serving = app.clone();
    let server = tokio::spawn(async move { quay_mintd::serve(serving, cashu, admin).await });
    (app, mint_node, cashu_url, server)
}

const DESK_TOKEN: &str = "regtest-desk-token";

/// The full Lightning path: a lab LP opens a channel to the mint, a member
/// receives from the LP, and a member pays the LP, all through the
/// enclosure. BLVM's block template currently leaves out LDK's channel
/// funding transaction, which pays LDK's fallback fee rate because
/// `estimatesmartfee` has no data on a fresh regtest chain, so the channel
/// never confirms. See docs/SPIKES.md.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "BLVM does not mine LDK's fallback-fee channel funding yet; see docs/SPIKES.md"]
async fn lightning_receive_and_pay_through_a_lab_lp_on_blvm() {
    let rpc = chain();
    NET.check_node_chain(&rpc.chain_name().await.expect("chain"))
        .expect("regtest node");
    let burn = tr_address(seed32()).to_string();
    let dir = scratch("lightning");
    let (app, mint_node, cashu_url, server) = start_ldk_mint(&dir, &rpc).await;

    let (host, port, user, password) = rpc_parts();
    let lp = LabLp::start(
        &dir.join("lp"),
        (&host, port, &user, &password),
        "127.0.0.1:19736",
    )
    .expect("lab LP");
    rpc.generate_to_address(1, &lp.new_address().expect("address"))
        .await
        .expect("fund the LP");
    rpc.generate_to_address(101, &burn).await.expect("mature");
    lp.wait_for("LP funds", Duration::from_secs(90), |lp| {
        lp.onchain_balance() > 0
    })
    .await
    .expect("LP sees its funds");
    lp.open_channel(&mint_node, "127.0.0.1:19735", 2_000_000, 500_000_000)
        .expect("open channel");
    for _ in 0..10 {
        tokio::time::sleep(Duration::from_secs(2)).await;
        rpc.generate_to_address(1, &burn).await.expect("confirm");
    }
    if let Err(err) = lp
        .wait_for("a usable channel", Duration::from_secs(60), |lp| {
            lp.usable_channels() > 0
        })
        .await
    {
        panic!("{err}: {:?}", lp.channel_summary());
    }

    let core = CoreBank::new();
    core.open_member("m-0001", 0).expect("member");
    let desk = Desk::connect(&cashu_url, "lightning-ops", DESK_TOKEN, seed64())
        .await
        .expect("desk");

    let receive = core.begin_receive("m-0001", 20_000).expect("receive op");
    let (quote, invoice) = desk
        .receive_lightning(&receive, 20_000)
        .await
        .expect("quote");
    lp.pay(&invoice).expect("LP pays the member's invoice");
    desk.wait_paid(&quote, Duration::from_secs(60))
        .await
        .expect("paid");
    assert_eq!(desk.issue(&quote).await.expect("issue"), 20_000);
    core.credit(&receive).expect("credit");

    let pay = core.begin_pay("m-0001", 5_000).expect("pay op");
    let invoice = lp.invoice(5_000).expect("LP invoice");
    let result = desk.pay_lightning(&pay, &invoice).await.expect("melt");
    assert!(result.paid, "{result:?}");
    core.settle(&pay).expect("settle");
    assert_eq!(core.balance("m-0001").expect("balance"), 15_000);

    server.abort();
    lp.stop();
    app.shutdown().await.expect("shutdown");
    let _ = std::fs::remove_dir_all(&dir);
}

/// BLVM validates the gate's B-SSL script-path spend, and the user fallback
/// path with no co-signer once its timelock passes.
#[tokio::test]
async fn blvm_accepts_a_gated_bitvault_spend_and_the_user_fallback() {
    let rpc = chain();
    let chain: Arc<dyn ChainSource> = Arc::new(rpc.clone());
    NET.check_node_chain(&chain.chain_name().await.expect("chain"))
        .expect("regtest node");
    let burn = tr_address(seed32()).to_string();
    let tip = chain.tip_height().await.expect("tip");

    let a = lab_key(&seed32(), NET).expect("a");
    let b = lab_key(&seed32(), NET).expect("b");
    let c = lab_key(&seed32(), NET).expect("c");
    let fallback = tip + 140;
    let policy = VaultPolicy::Bitvault(BsslTemplate {
        key_a: a.expression.clone(),
        key_b: b.expression.clone(),
        key_c: c.expression.clone(),
        delay_blocks: 3,
        fallback_height: fallback,
        recovery_height: tip + 400,
    });
    let vault = Arc::new(
        WatchedVault::new(
            "vault-reserve".parse().expect("name"),
            policy,
            NET,
            5,
            tip + 1,
            chain.clone(),
        )
        .expect("vault"),
    );
    rpc.generate_to_address(1, &vault.address(0).expect("address").to_string())
        .await
        .expect("fund the vault with a coinbase");
    rpc.generate_to_address(101, &burn)
        .await
        .expect("mature it");
    let funded = vault.watch_balance().await.expect("balance");
    assert!(funded > 0, "the vault watcher sees the coinbase");

    let dir = scratch("vault");
    let store = lab_ledger(&dir);
    let amount = 1_000_000;
    let intent = store
        .update_as(|ledger| {
            let id = ledger.create_governed_intent(
                &actor("maker-1", Role::Maker),
                GovernedRequest::movement(
                    ActionKind::VaultRebalance,
                    "bitvault-vault",
                    "till-onchain",
                    "sat",
                    amount,
                    "regtest",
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
        .expect("intent");
    let till = tr_address(seed32());
    let gate = VaultGate::new(
        NET,
        store.clone(),
        vec![vault.clone()],
        Arc::new(LabCoSigner::new(c.master, NET).expect("cosigner")),
        Arc::new(FixedTill(till.clone())),
        10_000,
        dir.join("pending.json"),
    )
    .expect("gate");

    let mut psbt = vault
        .propose_spend(amount, &till.script_pubkey(), 2_000)
        .await
        .expect("proposal");
    sign_psbt(&mut psbt, &a.master).expect("sign a");
    let spend = gate.cosign(&intent, psbt).await.expect("cosign");
    assert!(gate.release_due().await.expect("early").is_empty());
    rpc.generate_to_address(3, &burn)
        .await
        .expect("wait out the delay");
    let released = gate.release_due().await.expect("release");
    assert_eq!(
        released,
        vec![spend.txid],
        "BLVM accepted the B-SSL script-path spend"
    );
    rpc.generate_to_address(1, &burn).await.expect("confirm");
    assert_eq!(
        vault.watch_balance().await.expect("balance"),
        funded - amount - 2_000
    );
    assert_eq!(
        store
            .read()
            .expect("ledger")
            .intent(&intent)
            .expect("intent")
            .status,
        Status::Executed
    );

    let height = chain.tip_height().await.expect("tip");
    if height < fallback {
        rpc.generate_to_address(fallback - height, &burn)
            .await
            .expect("reach the fallback height");
    }
    let mut exit = vault
        .propose_spend(500_000, &tr_address(seed32()).script_pubkey(), 2_000)
        .await
        .expect("proposal");
    exit.unsigned_tx.lock_time =
        bitcoin::absolute::LockTime::from_height(fallback).expect("height");
    sign_psbt(&mut exit, &a.master).expect("sign a");
    sign_psbt(&mut exit, &b.master).expect("sign b");
    let tx = finalize(exit).expect("A and B finalize without the co-signer");
    chain
        .broadcast(&tx)
        .await
        .expect("BLVM accepts the user fallback");
    rpc.generate_to_address(1, &burn).await.expect("confirm");
    let _ = std::fs::remove_dir_all(&dir);
}
