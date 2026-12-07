use quay::{
    ANTI_FRAUD_CIRCLE, ActionKind, BYO_WALLETS, Decision, EXPLORERS, FUTURE_CONNECTORS,
    FUTURE_VAULTS, IntentRequest, Ledger, MEMPOOL_SPACE, MINT_EXPLORER, PQSB_VAULT, Profile,
    QuayError, Role, VAULT_PQSB, ZEUS_LN, actor, is_byo_wallet_connector, is_explorer_connector,
    is_future_connector, is_future_vault_connector, is_intelligence_connector,
    is_mint_explorer_connector,
};

fn profile_path(name: &str) -> String {
    format!("{}/profiles/{name}.toml", env!("CARGO_MANIFEST_DIR"))
}

fn load(name: &str) -> Profile {
    Profile::load(profile_path(name)).unwrap_or_else(|err| panic!("{name}: {err}"))
}

#[test]
fn shipped_profiles_do_not_list_future_connectors() {
    // Catalog: ZEUS first among wallets; mempool overlay is intelligence plus
    // a separate mint-desk explorer. Altcoin wallets are a later lane.
    assert_eq!(BYO_WALLETS[0], ZEUS_LN);
    assert_eq!(BYO_WALLETS, &[ZEUS_LN]);
    assert_eq!(FUTURE_VAULTS, &[PQSB_VAULT]);
    assert_eq!(EXPLORERS, &[MEMPOOL_SPACE, MINT_EXPLORER]);
    assert_eq!(
        FUTURE_CONNECTORS,
        &[
            ZEUS_LN,
            MEMPOOL_SPACE,
            ANTI_FRAUD_CIRCLE,
            MINT_EXPLORER,
            PQSB_VAULT
        ]
    );
    assert!(is_byo_wallet_connector(ZEUS_LN));
    assert!(is_explorer_connector(MEMPOOL_SPACE));
    assert!(is_explorer_connector(MINT_EXPLORER));
    assert!(is_intelligence_connector(MEMPOOL_SPACE));
    assert!(is_intelligence_connector(ANTI_FRAUD_CIRCLE));
    assert!(is_mint_explorer_connector(MINT_EXPLORER));
    assert!(is_future_connector(ZEUS_LN));
    assert!(is_future_vault_connector(PQSB_VAULT));
    assert!(is_future_connector(PQSB_VAULT));
    assert!(!is_byo_wallet_connector(PQSB_VAULT));
    assert!(!is_future_vault_connector(ZEUS_LN));
    assert!(is_future_connector(MEMPOOL_SPACE));
    assert!(is_future_connector(ANTI_FRAUD_CIRCLE));
    assert!(is_future_connector(MINT_EXPLORER));
    assert!(!is_byo_wallet_connector("ldk-lightning"));
    assert!(!is_byo_wallet_connector("cdk-mint"));
    assert!(!is_byo_wallet_connector(MEMPOOL_SPACE));
    assert!(!is_explorer_connector(ZEUS_LN));
    assert!(!is_explorer_connector("bdk-onchain"));
    assert!(!is_mint_explorer_connector(MEMPOOL_SPACE));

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
fn mint_profile_refuses_mempool_overlay_until_allowlisted() {
    let mut ledger = Ledger::from_profile(load("credit-union-mint"));
    for connector in [MEMPOOL_SPACE, ANTI_FRAUD_CIRCLE, MINT_EXPLORER] {
        let err = ledger
            .create_intent(
                &actor("maker-1", Role::Maker),
                IntentRequest::integration(connector, "vd-mempool-1"),
                "2026-12-07T12:00:00Z",
            )
            .expect_err("future connector");
        assert!(matches!(err, QuayError::UnknownConnector(name) if name == connector));
    }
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
fn mint_profile_refuses_pqsb_vault_until_allowlisted() {
    let mut ledger = Ledger::from_profile(load("credit-union-mint"));
    let err = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration(PQSB_VAULT, "vd-pqsb-1"),
            "2026-12-07T12:00:00Z",
        )
        .expect_err("future connector");
    assert!(matches!(err, QuayError::UnknownConnector(name) if name == PQSB_VAULT));
    assert!(ledger.intents().is_empty());
}

#[test]
fn pqsb_legacy_is_an_unknown_connector() {
    let mut ledger = Ledger::from_profile(load("credit-union-mint"));
    let err = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration("pqsb-legacy", "vd-legacy-1"),
            "2026-12-07T12:00:00Z",
        )
        .expect_err("legacy");
    assert!(matches!(err, QuayError::UnknownConnector(name) if name == "pqsb-legacy"));
}

#[test]
fn a_profile_that_lists_pqsb_vault_without_alpha_is_refused() {
    let profile = Profile::from_toml_str(
        r#"
name = "lab-pqsb-off"
mask_member_data = true
require_vendor_decision_id = false
allowed_kinds = ["integration", "vault_rebalance", "till_sweep"]
connectors = ["pqsb-vault", "bdk-onchain"]
destinations = ["till-onchain", "vault-pqsb"]
units = ["sat"]
"#,
    )
    .expect("profile");
    let mut ledger = Ledger::from_profile(profile);
    let maker = actor("maker-1", Role::Maker);
    let err = ledger
        .create_intent(
            &maker,
            IntentRequest::integration(PQSB_VAULT, "vd-pqsb-off"),
            "2026-12-07T12:00:00Z",
        )
        .expect_err("alpha");
    assert!(matches!(err, QuayError::AlphaFeatureDisabled("pqsb")));

    let err = ledger
        .create_governed_intent(
            &maker,
            quay::GovernedRequest::movement(
                ActionKind::VaultRebalance,
                PQSB_VAULT,
                "till-onchain",
                "sat",
                1_000,
                "t-pqsb-1",
            ),
            "2026-12-07T12:00:00Z",
        )
        .expect_err("alpha rebalance");
    assert!(matches!(err, QuayError::AlphaFeatureDisabled("pqsb")));

    let err = ledger
        .create_governed_intent(
            &maker,
            quay::GovernedRequest::movement(
                ActionKind::TillSweep,
                "bdk-onchain",
                VAULT_PQSB,
                "sat",
                500,
                "t-sweep-off",
            ),
            "2026-12-07T12:00:00Z",
        )
        .expect_err("alpha sweep");
    assert!(matches!(err, QuayError::AlphaFeatureDisabled("pqsb")));
    assert!(ledger.intents().is_empty());
}

#[test]
fn a_profile_with_pqsb_alpha_can_create_intents_against_the_lane() {
    let profile = Profile::from_toml_str(
        r#"
name = "lab-pqsb-on"
mask_member_data = true
require_vendor_decision_id = false
allowed_kinds = ["integration", "vault_rebalance", "till_sweep"]
connectors = ["pqsb-vault", "bdk-onchain"]
destinations = ["till-onchain", "vault-pqsb"]
units = ["sat"]
alpha_features = ["pqsb"]
"#,
    )
    .expect("profile");
    let mut ledger = Ledger::from_profile(profile);
    let maker = actor("maker-1", Role::Maker);
    let at = "2026-12-07T12:00:00Z";

    ledger
        .create_intent(
            &maker,
            IntentRequest::integration(PQSB_VAULT, "vd-pqsb-on"),
            at,
        )
        .expect("integration");
    ledger
        .create_governed_intent(
            &maker,
            quay::GovernedRequest::movement(
                ActionKind::VaultRebalance,
                PQSB_VAULT,
                "till-onchain",
                "sat",
                1_000,
                "t-rebalance",
            ),
            at,
        )
        .expect("rebalance");
    ledger
        .create_governed_intent(
            &maker,
            quay::GovernedRequest::movement(
                ActionKind::TillSweep,
                "bdk-onchain",
                VAULT_PQSB,
                "sat",
                500,
                "t-sweep",
            ),
            at,
        )
        .expect("sweep");
    assert_eq!(ledger.intents().len(), 3);
}
