use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use quay::{
    ActionKind, Decision, GovernedRequest, IntentRequest, Ledger, Outcome, Profile, QuayError,
    Role, Status, actor, approvals_command, run_command, verify_command,
};

const T0: &str = "2026-12-01T09:00:00Z";
const T1: &str = "2026-12-01T09:05:00Z";
const T2: &str = "2026-12-01T09:10:00Z";

fn profile_path(name: &str) -> String {
    format!("{}/profiles/{name}.toml", env!("CARGO_MANIFEST_DIR"))
}

fn mint_ledger() -> Ledger {
    Ledger::from_profile(Profile::load(profile_path("credit-union-mint")).expect("mint profile"))
}

fn rebalance(amount: u64) -> GovernedRequest {
    GovernedRequest::movement(
        ActionKind::VaultRebalance,
        "bitvault-vault",
        "till-onchain",
        "sat",
        amount,
        "ticket-1",
    )
}

fn temp_path(tag: &str) -> std::path::PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    std::env::temp_dir().join(format!("quay-{tag}-{stamp}.json"))
}

fn approved_rebalance(ledger: &mut Ledger) -> String {
    let id = ledger
        .create_governed_intent(&actor("maker-1", Role::Maker), rebalance(250_000), T0)
        .expect("create");
    ledger
        .decide(
            &actor("checker-1", Role::Checker),
            &id,
            Decision::Approve,
            T1,
        )
        .expect("approve");
    id
}

#[test]
fn mint_profile_names_destinations_units_and_thresholds() {
    let profile = Profile::load(profile_path("credit-union-mint")).expect("profile");
    assert_eq!(profile.destinations, ["till-onchain", "vault-reserve"]);
    assert_eq!(profile.units, ["sat"]);
    assert!(profile.alpha_features.is_empty());
    assert_eq!(profile.threshold_for("sat"), Some(5_000_000));
    assert!(!profile.alpha_enabled("stable-channels"));
    assert!(!profile.alpha_enabled("pqsb"));
    assert!(!profile.connectors.iter().any(|name| name == "pqsb-vault"));
    assert!(!profile.destinations.iter().any(|name| name == "vault-pqsb"));
}

#[test]
fn vault_rebalance_runs_maker_checker_service() {
    let mut ledger = mint_ledger();
    let id = approved_rebalance(&mut ledger);
    assert_eq!(ledger.approvals().len(), 1);

    ledger
        .record_outcome(
            &actor("vault-gate", Role::Service),
            &id,
            Outcome::Executed,
            Some("txid-abc"),
            T2,
        )
        .expect("record");

    let intent = ledger.intent(&id).expect("intent");
    assert_eq!(intent.status, Status::Executed);
    assert_eq!(intent.outcome_ref.as_deref(), Some("txid-abc"));
    assert!(ledger.approvals().is_empty());

    let kinds: Vec<&str> = ledger.evidence().iter().map(|e| e.kind.as_str()).collect();
    assert_eq!(
        kinds,
        ["intent.created", "intent.approved", "intent.executed"]
    );
    let created = &ledger.evidence()[0];
    assert_eq!(created.destination.as_deref(), Some("till-onchain"));
    assert_eq!(created.amount_minor, Some(250_000));
    assert_eq!(created.action, Some(ActionKind::VaultRebalance));
    assert_eq!(
        ledger.evidence()[2].vendor_decision_id.as_deref(),
        Some("txid-abc")
    );

    let report = ledger.verify().expect("verify");
    assert_eq!(report.events, 3);
    assert_eq!(report.head_hash, ledger.evidence()[2].hash);
}

#[test]
fn raw_addresses_and_unknown_names_are_not_destinations() {
    let mut ledger = mint_ledger();
    let maker = actor("maker-1", Role::Maker);
    for raw in [
        "bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080",
        "lnbcrt10u1pjexample",
        "vault-elsewhere",
    ] {
        let mut request = rebalance(1_000);
        request.destination = Some(raw.to_string());
        let err = ledger
            .create_governed_intent(&maker, request, T0)
            .expect_err("destination");
        assert!(matches!(err, QuayError::UnknownDestination(_)), "{raw}");
    }
    assert!(ledger.evidence().is_empty());
}

#[test]
fn intent_shapes_are_enforced() {
    let mut ledger = mint_ledger();
    let maker = actor("maker-1", Role::Maker);

    let mut missing = rebalance(1_000);
    missing.destination = None;
    assert!(matches!(
        ledger.create_governed_intent(&maker, missing, T0),
        Err(QuayError::MissingField {
            field: "destination",
            ..
        })
    ));

    let halt_with_amount =
        GovernedRequest::unit_control(ActionKind::IssuanceHalt, "cdk-mint", "sat", "t-2")
            .with_amount(5);
    assert!(matches!(
        ledger.create_governed_intent(&maker, halt_with_amount, T0),
        Err(QuayError::UnexpectedField {
            field: "amount_minor",
            ..
        })
    ));

    let integration_with_destination =
        GovernedRequest::new(ActionKind::Integration, "core-query", "vd-1")
            .with_destination("till-onchain");
    assert!(matches!(
        ledger.create_governed_intent(&maker, integration_with_destination, T0),
        Err(QuayError::UnexpectedField {
            field: "destination",
            ..
        })
    ));

    let mut wrong_unit = rebalance(1_000);
    wrong_unit.unit = Some("usd".to_string());
    assert!(matches!(
        ledger.create_governed_intent(&maker, wrong_unit, T0),
        Err(QuayError::UnknownUnit(_))
    ));

    assert!(matches!(
        ledger.create_governed_intent(&maker, rebalance(0), T0),
        Err(QuayError::InvalidAmount)
    ));

    let mut bad_connector = rebalance(1_000);
    bad_connector.connector = Some("some-exchange".to_string());
    assert!(matches!(
        ledger.create_governed_intent(&maker, bad_connector, T0),
        Err(QuayError::UnknownConnector(_))
    ));

    let bad_subject =
        GovernedRequest::threshold_release("cdk-mint", "sat", 9_000_000, "op 1; drop", "t-3");
    assert!(matches!(
        ledger.create_governed_intent(&maker, bad_subject, T0),
        Err(QuayError::InvalidSubject(_))
    ));

    for kind in [
        ActionKind::IssuanceHalt,
        ActionKind::IssuanceResume,
        ActionKind::KeysetRotation,
    ] {
        ledger
            .create_governed_intent(
                &maker,
                GovernedRequest::unit_control(kind, "cdk-mint", "sat", "t-4"),
                T0,
            )
            .expect("unit control");
    }
    ledger.verify().expect("verify");
}

#[test]
fn only_compliance_decides_a_threshold_release() {
    let mut ledger = mint_ledger();
    let id = ledger
        .create_governed_intent(
            &actor("maker-1", Role::Maker),
            GovernedRequest::threshold_release("cdk-mint", "sat", 9_000_000, "op-77", "case-1"),
            T0,
        )
        .expect("create");

    let err = ledger
        .decide(
            &actor("checker-1", Role::Checker),
            &id,
            Decision::Approve,
            T1,
        )
        .expect_err("checker");
    assert!(matches!(
        err,
        QuayError::ComplianceDecides(ActionKind::ThresholdRelease)
    ));
    assert_eq!(ledger.intent(&id).expect("intent").status, Status::Pending);

    ledger
        .decide(
            &actor("compliance-1", Role::Compliance),
            &id,
            Decision::Approve,
            T1,
        )
        .expect("compliance");
    let intent = ledger.intent(&id).expect("intent");
    assert_eq!(intent.status, Status::Approved);
    assert_eq!(intent.subject.as_deref(), Some("op-77"));
    ledger.verify().expect("verify");
}

#[test]
fn service_records_but_never_creates_or_decides() {
    let mut ledger = mint_ledger();
    let service = actor("auditor", Role::Service);
    assert!(matches!(
        ledger.create_governed_intent(&service, rebalance(1_000), T0),
        Err(QuayError::RoleCannotCreate(Role::Service))
    ));

    let id = ledger
        .create_governed_intent(&actor("maker-1", Role::Maker), rebalance(1_000), T0)
        .expect("create");
    assert!(matches!(
        ledger.decide(&service, &id, Decision::Approve, T1),
        Err(QuayError::RoleCannotDecide(Role::Service))
    ));
    assert!(matches!(
        ledger.record_outcome(&service, &id, Outcome::Executed, Some("tx"), T1),
        Err(QuayError::NotApproved { .. })
    ));
    assert!(matches!(
        ledger.record_outcome(
            &actor("maker-1", Role::Maker),
            &id,
            Outcome::Executed,
            Some("tx"),
            T1
        ),
        Err(QuayError::RoleCannotRecord(Role::Maker))
    ));

    ledger
        .decide(
            &actor("checker-1", Role::Checker),
            &id,
            Decision::Approve,
            T1,
        )
        .expect("approve");
    assert!(matches!(
        ledger.record_outcome(&service, &id, Outcome::Executed, Some("  "), T2),
        Err(QuayError::MissingOutcomeRef)
    ));
    ledger
        .record_outcome(&service, &id, Outcome::Failed, None, T2)
        .expect("failed outcome");
    assert_eq!(ledger.intent(&id).expect("intent").status, Status::Failed);
    assert!(matches!(
        ledger.record_outcome(&service, &id, Outcome::Executed, Some("tx"), T2),
        Err(QuayError::NotApproved { .. })
    ));
    ledger.verify().expect("verify");
}

#[test]
fn observations_need_the_service_role_and_a_known_prefix() {
    let mut ledger = mint_ledger();
    let auditor = actor("auditor", Role::Service);
    ledger
        .record_observation(
            &auditor,
            "audit.notes_exceed_backing",
            "sat: notes 10 > backing 9",
            Some("run-1"),
            T0,
        )
        .expect("observation");
    ledger
        .record_observation(&auditor, "mint.auto_halt", "sat halted", None, T0)
        .expect("halt observation");
    for bad in [
        "audit.",
        "Audit.finding",
        "random.finding",
        "audit.has space",
    ] {
        assert!(matches!(
            ledger.record_observation(&auditor, bad, "x", None, T0),
            Err(QuayError::InvalidObservation(_))
        ));
    }
    assert!(matches!(
        ledger.record_observation(
            &actor("maker-1", Role::Maker),
            "audit.finding",
            "x",
            None,
            T0
        ),
        Err(QuayError::RoleCannotRecord(Role::Maker))
    ));
    assert_eq!(ledger.evidence().len(), 2);
    assert_eq!(ledger.evidence()[0].intent_id, "");
    ledger.verify().expect("verify");
}

#[test]
fn stable_channel_intents_stay_behind_the_alpha_feature() {
    let listed_but_off = Profile::from_toml_str(
        r#"
name = "alpha-off"
mask_member_data = true
require_vendor_decision_id = false
allowed_kinds = ["stable_channel"]
connectors = ["stable-channels-lsp"]
units = ["sat"]
"#,
    )
    .expect("profile");
    let mut ledger = Ledger::from_profile(listed_but_off);
    let err = ledger
        .create_governed_intent(
            &actor("maker-1", Role::Maker),
            GovernedRequest::stable_target("stable-channels-lsp", "sat", 100_000, "t-1"),
            T0,
        )
        .expect_err("alpha");
    assert!(matches!(
        err,
        QuayError::AlphaFeatureDisabled("stable-channels")
    ));

    let alpha_on = Profile::from_toml_str(
        r#"
name = "alpha-on"
mask_member_data = true
require_vendor_decision_id = false
allowed_kinds = ["stable_channel"]
connectors = ["stable-channels-lsp"]
units = ["sat", "usd"]
alpha_features = ["stable-channels"]
"#,
    )
    .expect("alpha profile");
    let mut ledger = Ledger::from_profile(alpha_on);
    ledger
        .create_governed_intent(
            &actor("maker-1", Role::Maker),
            GovernedRequest::stable_target("stable-channels-lsp", "usd", 10_000, "t-2"),
            T0,
        )
        .expect("alpha intent");
}

#[test]
fn profile_loader_rejects_bad_mint_fields() {
    let base = |extra: &str| {
        format!(
            r#"
name = "p"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["vault_rebalance"]
connectors = ["bitvault-vault"]
{extra}
"#
        )
    };
    for (extra, why) in [
        ("units = [\"usd\"]", "usd without alpha"),
        ("alpha_features = [\"time-travel\"]", "unknown alpha"),
        (
            "destinations = [\"bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080\"]",
            "address as destination",
        ),
        (
            "destinations = [\"till-onchain\", \"till-onchain\"]",
            "duplicate",
        ),
        ("units = [\"SAT\"]", "unit case"),
        (
            "units = [\"sat\"]\n[[thresholds]]\nunit = \"btc\"\namount_minor = 5",
            "threshold unit",
        ),
        (
            "units = [\"sat\"]\n[[thresholds]]\nunit = \"sat\"\namount_minor = 0",
            "zero threshold",
        ),
    ] {
        let err = Profile::from_toml_str(&base(extra)).expect_err(why);
        assert!(matches!(err, QuayError::Profile(_)), "{why}: {err}");
    }
}

#[test]
fn verify_detects_tampering() {
    let mut ledger = mint_ledger();
    approved_rebalance(&mut ledger);
    let clean = ledger.to_json().expect("json");
    Ledger::from_json(&clean)
        .expect("load")
        .verify()
        .expect("clean");

    let mut doc: serde_json::Value = serde_json::from_str(&clean).expect("value");
    doc["evidence"][0]["amount_minor"] = serde_json::json!(9_999_999);
    let err = Ledger::from_json(&doc.to_string())
        .expect("load")
        .verify()
        .expect_err("event edit");
    assert!(matches!(err, QuayError::Tampered(_)));

    let mut doc: serde_json::Value = serde_json::from_str(&clean).expect("value");
    doc["intents"][0]["amount_minor"] = serde_json::json!(9_999_999);
    let err = Ledger::from_json(&doc.to_string())
        .expect("load")
        .verify()
        .expect_err("intent edit");
    assert!(matches!(err, QuayError::Tampered(_)));

    let mut doc: serde_json::Value = serde_json::from_str(&clean).expect("value");
    doc["destinations"] = serde_json::json!(["till-onchain", "vault-reserve", "my-wallet"]);
    let err = Ledger::from_json(&doc.to_string())
        .expect("load")
        .verify()
        .expect_err("allowlist edit");
    assert!(matches!(err, QuayError::Tampered(_)));

    let mut doc: serde_json::Value = serde_json::from_str(&clean).expect("value");
    doc["evidence"].as_array_mut().expect("array").pop();
    let err = Ledger::from_json(&doc.to_string())
        .expect("load")
        .verify()
        .expect_err("dropped event");
    assert!(matches!(err, QuayError::Tampered(_)));

    let mut doc: serde_json::Value = serde_json::from_str(&clean).expect("value");
    doc["intents"][0]["status"] = serde_json::json!("approved");
    doc["evidence"].as_array_mut().expect("array").truncate(1);
    let err = Ledger::from_json(&doc.to_string())
        .expect("load")
        .verify()
        .expect_err("forged approval");
    assert!(matches!(err, QuayError::Tampered(_)));
}

#[test]
fn approvals_and_verify_commands_read_a_saved_ledger() {
    let mut ledger = mint_ledger();
    let id = approved_rebalance(&mut ledger);
    ledger
        .create_governed_intent(&actor("maker-1", Role::Maker), rebalance(5_000), T2)
        .expect("pending");
    let path = temp_path("approvals");
    ledger.save(&path).expect("save");
    let path_str = path.to_str().expect("utf8").to_string();

    let body = approvals_command(["approvals", "--ledger", &path_str]).expect("approvals");
    let approvals: Vec<serde_json::Value> = serde_json::from_str(&body).expect("json");
    assert_eq!(approvals.len(), 1);
    assert_eq!(approvals[0]["id"], id.as_str());
    assert_eq!(approvals[0]["destination"], "till-onchain");

    let report: serde_json::Value =
        serde_json::from_str(&verify_command(["verify", "--ledger", &path_str]).expect("verify"))
            .expect("json");
    assert_eq!(report["events"], 3);
    assert_eq!(report["profile"], "credit-union-mint");

    let dispatched = run_command(["approvals", &format!("--ledger={path_str}")]).expect("run");
    assert_eq!(dispatched, body);
    assert!(run_command(["delete", "--ledger", &path_str]).is_err());

    let mut doc: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("value");
    doc["intents"][1]["status"] = serde_json::json!("approved");
    fs::write(&path, doc.to_string()).expect("write");
    assert!(matches!(
        approvals_command(["approvals", "--ledger", &path_str]),
        Err(QuayError::Tampered(_))
    ));
    let _ = fs::remove_file(&path);
}

#[test]
fn planted_custody_intent_cannot_be_decided_after_load() {
    let mut ledger = mint_ledger();
    let id = ledger
        .create_governed_intent(&actor("maker-1", Role::Maker), rebalance(1_000), T0)
        .expect("create");
    let mut doc: serde_json::Value =
        serde_json::from_str(&ledger.to_json().expect("json")).expect("value");
    doc["intents"][0]["kind"] = serde_json::json!("custody");
    let mut loaded = Ledger::from_json(&doc.to_string()).expect("load");
    let err = loaded
        .decide(
            &actor("checker-1", Role::Checker),
            &id,
            Decision::Approve,
            T1,
        )
        .expect_err("custody approve");
    assert!(matches!(
        err,
        QuayError::ForbiddenAction(ActionKind::Custody)
    ));
    assert!(matches!(loaded.verify(), Err(QuayError::Tampered(_))));
}

#[test]
fn export_command_verifies_before_dumping_evidence() {
    let mut ledger = mint_ledger();
    approved_rebalance(&mut ledger);
    let path = temp_path("export");
    ledger.save(&path).expect("save");
    let path_str = path.to_str().expect("utf8").to_string();
    run_command(["export", "--ledger", &path_str]).expect("export");
    let mut doc: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("value");
    doc["evidence"][0]["amount_minor"] = serde_json::json!(1);
    fs::write(&path, doc.to_string()).expect("write");
    assert!(matches!(
        run_command(["export", "--ledger", &path_str]),
        Err(QuayError::Tampered(_))
    ));
    let _ = fs::remove_file(&path);
}

#[test]
fn integration_requests_still_refuse_member_data() {
    let mut ledger = mint_ledger();
    let err = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest {
                kind: ActionKind::Integration,
                connector: Some("core-query".to_string()),
                vendor_decision_id: Some("vd-1".to_string()),
                member_data: Some("member 42".to_string()),
                network: None,
                device_class: None,
                sink_class: None,
                script_pointer: None,
            },
            T0,
        )
        .expect_err("member data");
    assert!(matches!(err, QuayError::MemberDataRefused));
    assert!(matches!(
        ledger.create_governed_intent(
            &actor("maker-1", Role::Maker),
            GovernedRequest::new(ActionKind::Custody, "bitvault-vault", "t"),
            T0
        ),
        Err(QuayError::ForbiddenAction(ActionKind::Custody))
    ));
}
