use mint_lab::lab::{TREASURY, VAULT};
use mint_lab::{Lab, LabOptions};
use mint_vault::Vault;
use quay::{ActionKind, GovernedRequest, Status};
use quay_mintd::store::BindingState;

/// CDK's fake on-chain backend reports every deposit as 1000 sat, so the
/// lab refills in that amount.
const REFILL: u64 = 1_000;

fn onchain() -> LabOptions {
    LabOptions {
        onchain: true,
        ..LabOptions::default()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn vault_refill_runs_through_the_gate_and_the_delay() {
    let lab = Lab::start("refill", onchain()).await.expect("lab");
    let vault = &lab.vault.as_ref().expect("vault").vault;
    let funded = vault.watch_balance().await.expect("balance");

    let (intent, txid) = lab.refill_from_vault(REFILL).await.expect("refill");
    assert_eq!(lab.treasury.balance().await.expect("desk"), REFILL);
    assert_eq!(
        vault.watch_balance().await.expect("balance"),
        funded - REFILL - 1_000
    );

    let ledger = lab.read_ledger().expect("ledger");
    let recorded = ledger.intent(&intent).expect("intent");
    assert_eq!(recorded.status, Status::Executed);
    assert_eq!(
        recorded.outcome_ref.as_deref(),
        Some(txid.to_string().as_str())
    );
    for kind in ["vault.cosigned", "mint.refill_issued"] {
        assert!(
            ledger.evidence().iter().any(|event| event.kind == kind),
            "missing {kind}"
        );
    }
    let binding = lab
        .mint
        .store
        .binding_by_operation(&intent)
        .expect("query")
        .expect("binding");
    assert_eq!(binding.desk, TREASURY);
    assert_eq!(binding.state, BindingState::Issued);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn on_chain_quotes_need_an_approved_intent_from_the_treasury() {
    let lab = Lab::start("treasury-refusals", onchain())
        .await
        .expect("lab");
    let unapproved: mint_core::OperationId = "int-404".parse().expect("op");
    let refused = lab
        .treasury
        .receive_onchain(&unapproved)
        .await
        .expect_err("no intent");
    assert!(refused.contains("no_approved_movement"), "{refused}");

    let intent = lab
        .approve(GovernedRequest::movement(
            ActionKind::VaultRebalance,
            "bitvault-vault",
            "till-onchain",
            "sat",
            REFILL,
            "t",
        ))
        .expect("intent");
    let by_ops = lab
        .lightning
        .receive_onchain(&intent.parse().expect("op"))
        .await
        .expect_err("not treasury");
    assert!(by_ops.contains("not_treasury"), "{by_ops}");

    let sweep_without_slot = lab
        .treasury
        .send_onchain(
            &"int-405".parse().expect("op"),
            &lab.vault
                .as_ref()
                .expect("vault")
                .vault
                .address(1)
                .expect("address")
                .to_string(),
            500,
        )
        .await
        .expect_err("no sweep intent");
    assert!(
        sweep_without_slot.contains("no_approved_movement"),
        "{sweep_without_slot}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn till_sweep_pays_only_a_named_vault() {
    let lab = Lab::start("sweep", onchain()).await.expect("lab");
    lab.refill_from_vault(REFILL).await.expect("refill");
    let vault = &lab.vault.as_ref().expect("vault").vault;

    let intent = lab
        .approve(GovernedRequest::movement(
            ActionKind::TillSweep,
            "bdk-onchain",
            VAULT,
            "sat",
            500,
            "sweep-ticket",
        ))
        .expect("intent");
    let done = lab.mint.sync_controls().await.expect("sync");
    assert!(
        done.iter().any(|line| line.contains("opened slot")),
        "{done:?}"
    );

    let stranger = mint_vault::lab::lab_key(&[77u8; 32], mint_lab::lab::NET).expect("key");
    let elsewhere = mint_core::WatchedDescriptor::parse(
        &format!("tr({})", stranger.expression.replace("/0/*", "/0/0")),
        mint_lab::lab::NET,
    )
    .expect("descriptor")
    .address(0)
    .expect("address");
    let refused = lab
        .treasury
        .send_onchain(&intent.parse().expect("op"), &elsewhere.to_string(), 500)
        .await
        .expect_err("not a vault address");
    assert!(refused.contains("wrong_destination"), "{refused}");

    let result = lab
        .treasury
        .send_onchain(
            &intent.parse().expect("op"),
            &vault.address(1).expect("address").to_string(),
            500,
        )
        .await
        .expect("sweep");
    assert!(result.paid, "{result:?}");

    let ledger = lab.read_ledger().expect("ledger");
    assert_eq!(
        ledger.intent(&intent).expect("intent").status,
        Status::Executed
    );
    let slot = lab.mint.store.slot(&intent).expect("query").expect("slot");
    assert_eq!(slot.state, "paid");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn auditor_reconciles_and_halts_when_notes_exceed_backing() {
    let lab = Lab::start("auditor", LabOptions::default())
        .await
        .expect("lab");
    lab.core.open_member("m-0100", 0).expect("member");
    lab.member_receive("m-0100", 9_000).await.expect("receive");
    lab.member_pay("m-0100", 2_000, &Lab::invoice(2_000))
        .await
        .expect("pay");

    let clean = lab.audit(true).await.expect("audit");
    assert!(clean.is_clean(), "{:?}", clean.findings);
    assert_eq!(clean.notes_outstanding, clean.till_backing);

    lab.mint
        .store
        .journal(
            "ldk-lightning",
            "sat",
            "out",
            "unexplained",
            5_000,
            0,
            None,
            None,
            1,
        )
        .expect("inject a loss");
    let report = lab.audit(true).await.expect("audit");
    assert!(report.halted, "{report:?}");
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.category() == "notes_exceed_backing")
    );
    let refused = lab
        .member_receive("m-0100", 1_000)
        .await
        .expect_err("halted");
    assert!(refused.contains("issuance_halted"), "{refused}");

    let ledger = lab.read_ledger().expect("ledger");
    for kind in [
        "audit.clean",
        "audit.notes_exceed_backing",
        "mint.auto_halt",
    ] {
        assert!(
            ledger.evidence().iter().any(|event| event.kind == kind),
            "missing {kind}"
        );
    }

    lab.approve(GovernedRequest::unit_control(
        ActionKind::IssuanceResume,
        "cdk-mint",
        "sat",
        "incident-3",
    ))
    .expect("resume");
    lab.mint.sync_controls().await.expect("sync");
    assert!(!lab.mint.store.is_halted("sat").expect("halted"));

    let export = lab.dir.join("examiner-export.json");
    mint_auditor::write_export(&export, &[report], None).expect("export");
    let text = std::fs::read_to_string(&export).expect("read");
    assert!(text.contains("Control design only"));
    assert!(!text.contains("m-0100"), "the export carries no member ids");
}

#[test]
fn till_sweep_to_pqsb_must_pay_the_next_unused_lock() {
    use mint_core::tokens::hash_token;
    use mint_core::{
        DEFAULT_LEVEL, LabNetwork, LedgerStore, MintdConfig, lock_from_hash, pays_pqsb,
    };
    use quay::{ActionKind, Decision, GovernedRequest, Ledger, Profile, Role, VAULT_PQSB, actor};
    use quay_mintd::gatekeeper::METHOD_ONCHAIN;
    use quay_mintd::store::{
        Binding, BindingDirection, BindingState, EnclosureStore, OutgoingSlot,
    };
    use quay_mintd::{Gatekeeper, Refusal};
    use std::collections::HashSet;
    use std::sync::Arc;

    let net = LabNetwork::Regtest;
    let first = lock_from_hash([0x11; 32], DEFAULT_LEVEL, net).expect("first");
    let second = lock_from_hash([0x22; 32], DEFAULT_LEVEL, net).expect("second");
    let index = mint_core::PqsbLockIndex {
        layout: mint_core::PqsbLayout::SegwitP2wshPins,
        level: DEFAULT_LEVEL,
        locks: vec![first.clone(), second.clone()],
    };
    index.validate(net).expect("index");

    let mut spent = HashSet::new();
    assert!(pays_pqsb(&index, &spent, &first.address, net));
    assert!(!pays_pqsb(&index, &spent, &second.address, net));
    assert!(!pays_pqsb(
        &index,
        &spent,
        "bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080",
        net
    ));

    spent.insert(first.script().expect("script"));
    assert!(!pays_pqsb(&index, &spent, &first.address, net));
    assert!(pays_pqsb(&index, &spent, &second.address, net));

    let dir = std::env::temp_dir().join(format!(
        "quay-pqsb-sweep-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("dir");
    let locks_path = dir.join("locks.json");
    std::fs::write(&locks_path, serde_json::to_string(&index).expect("json")).expect("write index");

    let desk_hash = hash_token("treasury");
    let config = MintdConfig::from_toml_str(&format!(
        r#"
network = "regtest"

[node]
rpc_url = "http://127.0.0.1:18443"
auth = {{ kind = "cookie", path = "unused" }}

[quay]
ledger = "{ledger}"
service_id = "quay-mintd"

[enclosure]
listen = "127.0.0.1:8085"
admin_listen = "127.0.0.1:8086"
admin_token_sha256 = "{admin}"
auditor_token_sha256 = "{auditor}"

[[desks]]
name = "treasury"
token_sha256 = "{desk}"
treasury = true

[mint]
data_dir = "{data}"
units = ["sat"]

[signatory]
mode = "embedded"
mnemonic_file = "secrets/mint.mnemonic"

[lightning]
backend = "fake"

[onchain]
backend = "fake"

[alpha]
pqsb = true

[destinations.till-onchain]
role = "till"

[destinations.vault-pqsb]
role = "vault"
kind = "pqsb"
lock_index = "{locks}"
"#,
        ledger = dir.join("ledger.json").display(),
        admin = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        auditor = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        desk = desk_hash,
        data = dir.join("mint").display(),
        locks = locks_path.display(),
    ))
    .expect("config");

    let profile = Profile::from_toml_str(
        r#"
name = "lab-pqsb-sweep"
mask_member_data = true
require_vendor_decision_id = false
allowed_kinds = ["till_sweep"]
connectors = ["bdk-onchain", "pqsb-vault"]
destinations = ["till-onchain", "vault-pqsb"]
units = ["sat"]
alpha_features = ["pqsb"]
"#,
    )
    .expect("profile");
    let store = LedgerStore::open(dir.join("ledger.json"), "test");
    store
        .create_if_missing(&Ledger::from_profile(profile))
        .expect("ledger");

    let first_intent = store
        .update_as(|ledger| {
            let id = ledger.create_governed_intent(
                &actor("maker-1", Role::Maker),
                GovernedRequest::movement(
                    ActionKind::TillSweep,
                    "bdk-onchain",
                    VAULT_PQSB,
                    "sat",
                    500,
                    "t-sweep-1",
                ),
                "2026-12-07T12:00:00Z",
            )?;
            ledger.decide(
                &actor("checker-1", Role::Checker),
                &id,
                Decision::Approve,
                "2026-12-07T12:01:00Z",
            )?;
            Ok(id)
        })
        .expect("approve first");
    let second_intent = store
        .update_as(|ledger| {
            let id = ledger.create_governed_intent(
                &actor("maker-1", Role::Maker),
                GovernedRequest::movement(
                    ActionKind::TillSweep,
                    "bdk-onchain",
                    VAULT_PQSB,
                    "sat",
                    500,
                    "t-sweep-2",
                ),
                "2026-12-07T12:02:00Z",
            )?;
            ledger.decide(
                &actor("checker-1", Role::Checker),
                &id,
                Decision::Approve,
                "2026-12-07T12:03:00Z",
            )?;
            Ok(id)
        })
        .expect("approve second");

    let enclosure = Arc::new(EnclosureStore::in_memory().expect("store"));
    for intent in [&first_intent, &second_intent] {
        enclosure
            .open_slot(&OutgoingSlot {
                intent_id: intent.clone(),
                connector: "bdk-onchain".into(),
                destination: VAULT_PQSB.into(),
                unit: "sat".into(),
                amount: 500,
                state: "open".into(),
                created_at: 1,
            })
            .expect("slot");
    }

    let gate = Gatekeeper::new(Arc::new(config), store, enclosure.clone());
    let desk = mint_core::config::DeskConfig {
        name: "treasury".parse().expect("desk"),
        token_sha256: desk_hash,
        treasury: true,
    };
    let op1: mint_core::OperationId = first_intent.parse().expect("op");
    let op2: mint_core::OperationId = second_intent.parse().expect("op");

    gate.admit_melt_quote(
        &desk,
        &op1,
        METHOD_ONCHAIN,
        "sat",
        &first.address,
        Some(500),
    )
    .expect("next unused lock");
    let skipped = gate
        .admit_melt_quote(
            &desk,
            &op1,
            METHOD_ONCHAIN,
            "sat",
            &second.address,
            Some(500),
        )
        .expect_err("not the next unused");
    assert!(
        matches!(skipped, Refusal::WrongDestination { .. }),
        "{skipped:?}"
    );
    let raw = gate
        .admit_melt_quote(
            &desk,
            &op1,
            METHOD_ONCHAIN,
            "sat",
            "bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080",
            Some(500),
        )
        .expect_err("raw address");
    assert!(matches!(raw, Refusal::WrongDestination { .. }), "{raw:?}");

    enclosure
        .insert_binding(&Binding {
            quote_id: "q-pqsb-1".into(),
            operation_id: first_intent.clone(),
            desk: "treasury".into(),
            unit: "sat".into(),
            direction: BindingDirection::Out,
            method: METHOD_ONCHAIN.into(),
            amount: Some(500),
            request: first.address.clone(),
            release_intent: None,
            movement_intent: Some(first_intent.clone()),
            state: BindingState::Open,
            settled_amount: 0,
            inputs_amount: 0,
            created_at: 1,
            updated_at: 1,
        })
        .expect("bind first lock");

    let reuse = gate
        .admit_melt_quote(
            &desk,
            &op2,
            METHOD_ONCHAIN,
            "sat",
            &first.address,
            Some(500),
        )
        .expect_err("reuse");
    assert!(
        matches!(reuse, Refusal::WrongDestination { .. }),
        "{reuse:?}"
    );
    gate.admit_melt_quote(
        &desk,
        &op2,
        METHOD_ONCHAIN,
        "sat",
        &second.address,
        Some(500),
    )
    .expect("fresh lock");
}
