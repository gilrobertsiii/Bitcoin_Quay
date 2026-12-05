use quay::{
    ActionKind, BYO_WALLETS, Decision, EXPLORERS, FUTURE_CONNECTORS, IntentRequest, Ledger,
    MEMPOOL_SPACE, Profile, QuayError, Role, ZEUS_LN, actor, is_byo_wallet_connector,
    is_explorer_connector, is_future_connector,
};

fn profile_path(name: &str) -> String {
    format!("{}/profiles/{name}.toml", env!("CARGO_MANIFEST_DIR"))
}

fn load(name: &str) -> Profile {
    Profile::load(profile_path(name)).unwrap_or_else(|err| panic!("{name}: {err}"))
}

#[test]
fn shipped_profiles_do_not_list_future_connectors() {
    // Catalog: ZEUS first among wallets; mempool-space first among explorers.
    // Altcoin wallets are a later lane and are not on this list.
    assert_eq!(BYO_WALLETS[0], ZEUS_LN);
    assert_eq!(BYO_WALLETS, &[ZEUS_LN]);
    assert_eq!(EXPLORERS, &[MEMPOOL_SPACE]);
    assert_eq!(FUTURE_CONNECTORS, &[ZEUS_LN, MEMPOOL_SPACE]);
    assert!(is_byo_wallet_connector(ZEUS_LN));
    assert!(is_explorer_connector(MEMPOOL_SPACE));
    assert!(is_future_connector(ZEUS_LN));
    assert!(is_future_connector(MEMPOOL_SPACE));
    assert!(!is_byo_wallet_connector("ldk-lightning"));
    assert!(!is_byo_wallet_connector("cdk-mint"));
    assert!(!is_byo_wallet_connector(MEMPOOL_SPACE));
    assert!(!is_explorer_connector(ZEUS_LN));
    assert!(!is_explorer_connector("bdk-onchain"));

    for name in ["credit-union", "credit-union-mint", "soc-crosswalk"] {
        let profile = load(name);
        for connector in FUTURE_CONNECTORS {
            assert!(
                !profile.connectors.iter().any(|listed| listed == connector),
                "{name} must not ship `{connector}` until a sidecar exists"
            );
        }
    }
}

#[test]
fn mint_profile_refuses_zeus_ln_until_allowlisted() {
    let mut ledger = Ledger::from_profile(load("credit-union-mint"));
    let err = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration(ZEUS_LN, "vd-zeus-1"),
            "2026-12-02T12:00:00Z",
        )
        .expect_err("future connector");
    assert!(matches!(err, QuayError::UnknownConnector(name) if name == ZEUS_LN));
    assert!(ledger.intents().is_empty());
}

#[test]
fn mint_profile_refuses_mempool_space_until_allowlisted() {
    let mut ledger = Ledger::from_profile(load("credit-union-mint"));
    let err = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration(MEMPOOL_SPACE, "vd-mempool-1"),
            "2026-12-05T12:00:00Z",
        )
        .expect_err("future connector");
    assert!(matches!(err, QuayError::UnknownConnector(name) if name == MEMPOOL_SPACE));
    assert!(ledger.intents().is_empty());
}

#[test]
fn a_profile_that_lists_zeus_ln_can_enroll_it_as_an_integration() {
    let profile = Profile::from_toml_str(
        r#"
name = "lab-zeus"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["integration"]
connectors = ["zeus-ln"]
"#,
    )
    .expect("profile");
    assert!(profile.connectors.iter().any(|name| name == ZEUS_LN));

    let mut ledger = Ledger::from_profile(profile);
    let id = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration(ZEUS_LN, "vd-zeus-2"),
            "2026-12-02T12:00:00Z",
        )
        .expect("create");
    ledger
        .decide(
            &actor("checker-1", Role::Checker),
            &id,
            Decision::Approve,
            "2026-12-02T12:05:00Z",
        )
        .expect("approve");
    assert_eq!(ledger.intents()[0].kind, ActionKind::Integration);
    assert_eq!(ledger.intents()[0].connector.as_deref(), Some(ZEUS_LN));
}

#[test]
fn a_profile_that_lists_mempool_space_can_enroll_it_as_an_integration() {
    let profile = Profile::from_toml_str(
        r#"
name = "lab-mempool"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["integration"]
connectors = ["mempool-space"]
"#,
    )
    .expect("profile");
    assert!(profile.connectors.iter().any(|name| name == MEMPOOL_SPACE));

    let mut ledger = Ledger::from_profile(profile);
    let id = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration(MEMPOOL_SPACE, "vd-mempool-2"),
            "2026-12-05T12:00:00Z",
        )
        .expect("create");
    ledger
        .decide(
            &actor("checker-1", Role::Checker),
            &id,
            Decision::Approve,
            "2026-12-05T12:05:00Z",
        )
        .expect("approve");
    assert_eq!(ledger.intents()[0].kind, ActionKind::Integration);
    assert_eq!(
        ledger.intents()[0].connector.as_deref(),
        Some(MEMPOOL_SPACE)
    );
}
