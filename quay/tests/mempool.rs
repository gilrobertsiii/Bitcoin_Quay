use quay::{
    ANTI_FRAUD_CIRCLE, Decision, EXPLORERS, FUTURE_CONNECTORS, INTELLIGENCE_CONNECTORS,
    INTELLIGENCE_TASKS, IntentRequest, Ledger, MEMPOOL_SPACE, MINT_EXPLORER, MiningNetwork,
    Profile, QuayError, Role, SinkClass, ZEUS_LN, actor, is_explorer_connector,
    is_intelligence_connector, is_intelligence_task, is_mint_explorer_connector,
};

fn profile_path(name: &str) -> String {
    format!("{}/profiles/{name}.toml", env!("CARGO_MANIFEST_DIR"))
}

fn load(name: &str) -> Profile {
    Profile::load(profile_path(name)).unwrap_or_else(|err| panic!("{name}: {err}"))
}

fn mint_doors_toml(extra: &str) -> String {
    format!(
        r#"
name = "lab-mint-desk"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["integration"]
connectors = ["cdk-mint", "bdk-onchain"{extra}]
"#
    )
}

#[test]
fn overlay_splits_intelligence_from_the_mint_desk() {
    assert_eq!(INTELLIGENCE_CONNECTORS, &[MEMPOOL_SPACE, ANTI_FRAUD_CIRCLE]);
    assert_eq!(INTELLIGENCE_TASKS, &[ANTI_FRAUD_CIRCLE]);
    assert_eq!(EXPLORERS, &[MEMPOOL_SPACE, MINT_EXPLORER]);
    assert!(FUTURE_CONNECTORS.contains(&ZEUS_LN));
    assert!(FUTURE_CONNECTORS.contains(&MEMPOOL_SPACE));
    assert!(FUTURE_CONNECTORS.contains(&ANTI_FRAUD_CIRCLE));
    assert!(FUTURE_CONNECTORS.contains(&MINT_EXPLORER));
    assert!(FUTURE_CONNECTORS.contains(&quay::PQSB_VAULT));
    assert!(FUTURE_CONNECTORS.contains(&quay::SETTLEMENT_MINT));
    assert!(is_intelligence_connector(MEMPOOL_SPACE));
    assert!(is_intelligence_connector(ANTI_FRAUD_CIRCLE));
    assert!(is_intelligence_task(ANTI_FRAUD_CIRCLE));
    assert!(!is_intelligence_task(MEMPOOL_SPACE));
    assert!(!is_intelligence_connector(MINT_EXPLORER));
    assert!(is_explorer_connector(MEMPOOL_SPACE));
    assert!(is_explorer_connector(MINT_EXPLORER));
    assert!(!is_explorer_connector(ANTI_FRAUD_CIRCLE));
    assert!(is_mint_explorer_connector(MINT_EXPLORER));
    assert!(!is_mint_explorer_connector(MEMPOOL_SPACE));
}

#[test]
fn shipped_profiles_do_not_list_mempool_overlay_connectors() {
    for name in ["credit-union", "credit-union-mint", "soc-crosswalk"] {
        let profile = load(name);
        for connector in [MEMPOOL_SPACE, ANTI_FRAUD_CIRCLE, MINT_EXPLORER] {
            assert!(
                !profile.connectors.iter().any(|listed| listed == connector),
                "{name} must not ship `{connector}` until a sidecar exists"
            );
        }
    }
}

#[test]
fn general_profiles_refuse_mint_explorer_at_load() {
    let err = Profile::from_toml_str(
        r#"
name = "credit-union-bleed"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["integration"]
connectors = ["core-query", "mint-explorer"]
"#,
    )
    .expect_err("mint explorer on a general profile");
    assert!(matches!(err, QuayError::MintExplorerWrongProfile));
}

#[test]
fn credit_union_profile_refuses_intelligence_until_allowlisted() {
    let mut ledger = Ledger::from_profile(load("credit-union"));
    for connector in [MEMPOOL_SPACE, ANTI_FRAUD_CIRCLE] {
        let err = ledger
            .create_intent(
                &actor("maker-1", Role::Maker),
                IntentRequest::integration(connector, "vd-intel-1"),
                "2026-12-07T12:00:00Z",
            )
            .expect_err("future connector");
        assert!(matches!(err, QuayError::UnknownConnector(name) if name == connector));
    }
    assert!(ledger.intents().is_empty());
}

#[test]
fn a_profile_can_enroll_intelligence_without_mint_doors() {
    let profile = Profile::from_toml_str(
        r#"
name = "lab-intel"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["integration"]
connectors = ["mempool-space", "anti-fraud-circle"]
"#,
    )
    .expect("profile");
    let mut ledger = Ledger::from_profile(profile);
    let mempool_id = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration(MEMPOOL_SPACE, "vd-mempool-2"),
            "2026-12-07T12:00:00Z",
        )
        .expect("create mempool");
    ledger
        .decide(
            &actor("checker-1", Role::Checker),
            &mempool_id,
            Decision::Approve,
            "2026-12-07T12:05:00Z",
        )
        .expect("checker may approve intelligence");
    let circle_id = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration(ANTI_FRAUD_CIRCLE, "vd-afc-1"),
            "2026-12-07T12:10:00Z",
        )
        .expect("create anti-fraud");
    ledger
        .decide(
            &actor("checker-1", Role::Checker),
            &circle_id,
            Decision::Approve,
            "2026-12-07T12:15:00Z",
        )
        .expect("approve anti-fraud");
    assert_eq!(
        ledger.intents()[0].connector.as_deref(),
        Some(MEMPOOL_SPACE)
    );
    assert_eq!(
        ledger.intents()[1].connector.as_deref(),
        Some(ANTI_FRAUD_CIRCLE)
    );
    assert_eq!(
        ledger.evidence()[0].detail,
        "connector=mempool-space lane=intelligence"
    );
    assert_eq!(
        ledger.evidence()[2].detail,
        "connector=anti-fraud-circle lane=intelligence"
    );
}

#[test]
fn intelligence_refuses_mint_and_mining_scripts() {
    let profile = Profile::from_toml_str(
        r#"
name = "lab-intel-bleed"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["integration"]
connectors = ["mempool-space", "anti-fraud-circle"]
"#,
    )
    .expect("profile");
    let mut ledger = Ledger::from_profile(profile);
    for connector in [MEMPOOL_SPACE, ANTI_FRAUD_CIRCLE] {
        let err = ledger
            .create_intent(
                &actor("maker-1", Role::Maker),
                IntentRequest::mining_integration(
                    connector,
                    "vd-bleed-1",
                    MiningNetwork::Signet,
                    None,
                    SinkClass::Till,
                    "bcrt1qexample",
                ),
                "2026-12-07T12:00:00Z",
            )
            .expect_err("intelligence must not take till scripts");
        assert!(matches!(err, QuayError::IntelligenceMintBleed(name) if name == connector));
    }
}

#[test]
fn mint_explorer_loads_only_beside_mint_doors() {
    let profile = Profile::from_toml_str(&mint_doors_toml(", \"mint-explorer\"")).expect("profile");
    assert!(profile.connectors.iter().any(|name| name == MINT_EXPLORER));

    let mut ledger = Ledger::from_profile(profile);
    let id = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration(MINT_EXPLORER, "vd-mint-ex-1"),
            "2026-12-07T12:00:00Z",
        )
        .expect("create");
    let checker_err = ledger
        .decide(
            &actor("checker-1", Role::Checker),
            &id,
            Decision::Approve,
            "2026-12-07T12:05:00Z",
        )
        .expect_err("checker is general employee access");
    assert!(matches!(checker_err, QuayError::MintExplorerRestricted));
    ledger
        .decide(
            &actor("compliance-1", Role::Compliance),
            &id,
            Decision::Approve,
            "2026-12-07T12:06:00Z",
        )
        .expect("compliance decides mint explorer");
    assert_eq!(
        ledger.intents()[0].connector.as_deref(),
        Some(MINT_EXPLORER)
    );
    assert_eq!(
        ledger.evidence()[0].detail,
        "connector=mint-explorer lane=mint-desk"
    );
}

#[test]
fn mint_desk_and_intelligence_are_staffed_apart() {
    let profile = Profile::from_toml_str(&mint_doors_toml(
        ", \"mint-explorer\", \"mempool-space\", \"anti-fraud-circle\"",
    ))
    .expect("profile");
    let mut ledger = Ledger::from_profile(profile);

    let intel_id = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration(ANTI_FRAUD_CIRCLE, "vd-afc-desk-1"),
            "2026-12-07T12:00:00Z",
        )
        .expect("create anti-fraud");
    ledger
        .decide(
            &actor("checker-1", Role::Checker),
            &intel_id,
            Decision::Approve,
            "2026-12-07T12:05:00Z",
        )
        .expect("checker may approve intelligence on a mint profile");

    let explorer_id = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration(MINT_EXPLORER, "vd-mint-ex-3"),
            "2026-12-07T12:10:00Z",
        )
        .expect("create mint explorer");
    let checker_err = ledger
        .decide(
            &actor("checker-1", Role::Checker),
            &explorer_id,
            Decision::Approve,
            "2026-12-07T12:15:00Z",
        )
        .expect_err("mint explorer is not general employee access");
    assert!(matches!(checker_err, QuayError::MintExplorerRestricted));
    ledger
        .decide(
            &actor("compliance-1", Role::Compliance),
            &explorer_id,
            Decision::Approve,
            "2026-12-07T12:16:00Z",
        )
        .expect("compliance decides mint explorer");
}

#[test]
fn mint_explorer_does_not_take_script_pointers() {
    let profile = Profile::from_toml_str(&mint_doors_toml(", \"mint-explorer\"")).expect("profile");
    let mut ledger = Ledger::from_profile(profile);
    let err = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::mining_integration(
                MINT_EXPLORER,
                "vd-mint-ex-2",
                MiningNetwork::Regtest,
                None,
                SinkClass::Vault,
                "bcrt1qvault",
            ),
            "2026-12-07T12:00:00Z",
        )
        .expect_err("watch-only");
    assert!(matches!(err, QuayError::MintExplorerNoScripts));
}
