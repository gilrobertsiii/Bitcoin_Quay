use quay::{
    Decision, IntentRequest, Ledger, MiningNetwork, Profile, QuayError, Role, SinkClass, Status,
    actor,
};

fn profile_path(name: &str) -> String {
    format!("{}/profiles/{name}.toml", env!("CARGO_MANIFEST_DIR"))
}

fn credit_union() -> Ledger {
    let profile = Profile::load(profile_path("credit-union")).expect("credit-union profile");
    Ledger::from_profile(profile)
}

fn mining_device(
    network: MiningNetwork,
    device_class: &str,
    sink: SinkClass,
    script: &str,
    vendor: &str,
) -> IntentRequest {
    IntentRequest::mining_integration(
        "mining-device",
        vendor,
        network,
        Some(device_class),
        sink,
        script,
    )
}

#[test]
fn credit_union_profile_lists_mining_connectors_and_limits() {
    let profile = Profile::load(profile_path("credit-union")).expect("profile");
    for name in [
        "mining-device",
        "commons-pool",
        "datum",
        "mining-vendor",
    ] {
        assert!(
            profile.connectors.iter().any(|c| c == name),
            "missing connector {name}"
        );
    }
    let limits = profile.mining.expect("mining table");
    assert_eq!(limits.device_class, "bitaxe");
    assert_eq!(limits.max_mainnet_devices, 0);
    assert_eq!(limits.max_signet_devices, 1);
    assert_eq!(limits.commons_pool_networks, vec!["signet".to_string()]);
}

#[test]
fn mining_device_mainnet_refused_at_create() {
    let mut ledger = credit_union();
    let maker = actor("maker-1", Role::Maker);
    let err = ledger
        .create_intent(
            &maker,
            mining_device(
                MiningNetwork::Mainnet,
                "bitaxe",
                SinkClass::Byo,
                "bc1qexample",
                "vd-m1",
            ),
            "2026-12-01T12:00:00Z",
        )
        .expect_err("mainnet cap zero");
    assert!(matches!(
        err,
        QuayError::MiningCapExceeded {
            network,
            max: 0
        } if network == "mainnet"
    ));
}

#[test]
fn signet_bitaxe_cap_one_at_create_and_approve() {
    let mut ledger = credit_union();
    let maker = actor("maker-1", Role::Maker);
    let checker = actor("checker-1", Role::Checker);

    let first = ledger
        .create_intent(
            &maker,
            mining_device(
                MiningNetwork::Signet,
                "bitaxe",
                SinkClass::Vault,
                "tb1qvault",
                "vd-s1",
            ),
            "2026-12-01T12:00:00Z",
        )
        .expect("first create");
    ledger
        .decide(
            &checker,
            &first,
            Decision::Approve,
            "2026-12-01T12:05:00Z",
        )
        .expect("approve first");

    let err = ledger
        .create_intent(
            &maker,
            mining_device(
                MiningNetwork::Signet,
                "bitaxe",
                SinkClass::Byo,
                "tb1qother",
                "vd-s2",
            ),
            "2026-12-01T12:10:00Z",
        )
        .expect_err("second create");
    assert!(matches!(err, QuayError::MiningCapExceeded { .. }));

    let mut ledger2 = credit_union();
    let pending = ledger2
        .create_intent(
            &maker,
            mining_device(
                MiningNetwork::Signet,
                "bitaxe",
                SinkClass::Till,
                "tb1qtill",
                "vd-s3",
            ),
            "2026-12-01T12:00:00Z",
        )
        .expect("pending");
    let second_pending = ledger2
        .create_intent(
            &maker,
            mining_device(
                MiningNetwork::Signet,
                "bitaxe",
                SinkClass::Byo,
                "tb1qsecond",
                "vd-s4",
            ),
            "2026-12-01T12:01:00Z",
        )
        .expect("second pending while none approved");
    ledger2
        .decide(
            &checker,
            &pending,
            Decision::Approve,
            "2026-12-01T12:05:00Z",
        )
        .expect("approve first pending");
    let err = ledger2
        .decide(
            &checker,
            &second_pending,
            Decision::Approve,
            "2026-12-01T12:06:00Z",
        )
        .expect_err("second approve");
    assert!(matches!(err, QuayError::MiningCapExceeded { .. }));
}

#[test]
fn non_bitaxe_device_class_refused() {
    let mut ledger = credit_union();
    let maker = actor("maker-1", Role::Maker);
    let err = ledger
        .create_intent(
            &maker,
            mining_device(
                MiningNetwork::Testnet,
                "s19",
                SinkClass::Byo,
                "tb1qexample",
                "vd-t1",
            ),
            "2026-12-01T12:00:00Z",
        )
        .expect_err("class");
    assert!(matches!(err, QuayError::DeviceClassRefused(_)));
}

#[test]
fn missing_sink_or_script_refused() {
    let mut ledger = credit_union();
    let maker = actor("maker-1", Role::Maker);
    let err = ledger
        .create_intent(
            &maker,
            IntentRequest {
                kind: quay::ActionKind::Integration,
                connector: Some("datum".to_string()),
                vendor_decision_id: Some("vd-d1".to_string()),
                member_data: None,
                network: Some(MiningNetwork::Signet),
                device_class: None,
                sink_class: None,
                script_pointer: Some("tb1qok".to_string()),
            },
            "2026-12-01T12:00:00Z",
        )
        .expect_err("sink");
    assert!(matches!(err, QuayError::MissingSinkClass));

    let err = ledger
        .create_intent(
            &maker,
            IntentRequest {
                kind: quay::ActionKind::Integration,
                connector: Some("mining-vendor".to_string()),
                vendor_decision_id: Some("vd-v1".to_string()),
                member_data: None,
                network: Some(MiningNetwork::Signet),
                device_class: None,
                sink_class: Some(SinkClass::Byo),
                script_pointer: Some("  ".to_string()),
            },
            "2026-12-01T12:00:00Z",
        )
        .expect_err("script");
    assert!(matches!(err, QuayError::MissingScriptPointer));
}

#[test]
fn commons_pool_mainnet_refused_signet_succeeds() {
    let mut ledger = credit_union();
    let maker = actor("maker-1", Role::Maker);
    let checker = actor("checker-1", Role::Checker);

    let err = ledger
        .create_intent(
            &maker,
            IntentRequest::mining_integration(
                "commons-pool",
                "vd-cp1",
                MiningNetwork::Mainnet,
                None,
                SinkClass::Byo,
                "bc1qpool",
            ),
            "2026-12-01T12:00:00Z",
        )
        .expect_err("mainnet commons");
    assert!(matches!(
        err,
        QuayError::CommonsPoolNetworkRefused { network } if network == "mainnet"
    ));

    let id = ledger
        .create_intent(
            &maker,
            IntentRequest::mining_integration(
                "commons-pool",
                "vd-cp2",
                MiningNetwork::Signet,
                None,
                SinkClass::Vault,
                "tb1qcommons",
            ),
            "2026-12-01T12:01:00Z",
        )
        .expect("signet commons");
    ledger
        .decide(
            &checker,
            &id,
            Decision::Approve,
            "2026-12-01T12:05:00Z",
        )
        .expect("approve");
    assert_eq!(
        ledger
            .intents()
            .iter()
            .find(|intent| intent.id == id)
            .expect("intent")
            .status,
        Status::Approved
    );
}

#[test]
fn datum_and_vendor_require_vendor_id_and_sink() {
    let mut ledger = credit_union();
    let maker = actor("maker-1", Role::Maker);
    for connector in ["datum", "mining-vendor"] {
        let id = ledger
            .create_intent(
                &maker,
                IntentRequest::mining_integration(
                    connector,
                    "vd-enroll",
                    MiningNetwork::Testnet,
                    None,
                    SinkClass::Till,
                    "tb1qvendor",
                ),
                "2026-12-01T12:00:00Z",
            )
            .expect("create");
        assert!(ledger.intents().iter().any(|i| i.id == id));
    }
}

#[test]
fn custody_action_still_refused_for_vault_or_till_sink() {
    let mut ledger = credit_union();
    let maker = actor("maker-1", Role::Maker);
    let err = ledger
        .create_intent(
            &maker,
            IntentRequest {
                kind: quay::ActionKind::Custody,
                connector: None,
                vendor_decision_id: None,
                member_data: None,
                network: None,
                device_class: None,
                sink_class: None,
                script_pointer: None,
            },
            "2026-12-01T12:00:00Z",
        )
        .expect_err("custody");
    assert!(matches!(err, QuayError::ForbiddenAction(_)));
}

#[test]
fn mining_profile_required_when_connectors_listed() {
    let err = Profile::from_toml_str(
        r#"
name = "broken"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["integration"]
connectors = ["mining-device"]
"#,
    )
    .expect_err("missing mining table");
    assert!(matches!(err, QuayError::MiningProfileMissing));
}