use quay::{
    ANTI_FRAUD_CIRCLE, ARK_BEACHHEAD, ActionKind, BOLTZ_SWAP, BYO_WALLETS, Decision, EXPLORERS,
    FUTURE_CONNECTORS, FUTURE_VAULTS, IntentRequest, LIQUID_BEACHHEAD, LNURL_GATEWAY, LOOP_SWAP,
    Ledger, MEMPOOL_SPACE, MINT_EXPLORER, NWC_LIGHTNING, PQSB_VAULT, PSBT_MULTISIG, Profile,
    QuayError, Role, SETTLEMENT_BTCPAY, SETTLEMENT_GALOY, SETTLEMENT_LND, SETTLEMENT_MINT,
    VAULT_PQSB, ZEUS_LN, actor, is_beachhead_connector, is_byo_wallet_connector,
    is_future_connector, is_future_vault_connector, is_protocol_glue_connector,
    is_refused_swap_connector, is_settlement_plugin_connector,
};

fn profile_path(name: &str) -> String {
    format!("{}/profiles/{name}.toml", env!("CARGO_MANIFEST_DIR"))
}

fn load(name: &str) -> Profile {
    Profile::load(profile_path(name)).unwrap_or_else(|err| panic!("{name}: {err}"))
}

#[test]
fn inbound_catalog_lists_every_reserved_name() {
    assert_eq!(BYO_WALLETS.len(), 9);
    assert!(is_byo_wallet_connector(ZEUS_LN));
    assert!(is_byo_wallet_connector(NWC_LIGHTNING));
    assert!(is_protocol_glue_connector(LNURL_GATEWAY));
    assert!(is_settlement_plugin_connector(SETTLEMENT_MINT));
    assert!(is_settlement_plugin_connector(SETTLEMENT_LND));
    assert!(is_beachhead_connector(LIQUID_BEACHHEAD));
    assert!(is_future_vault_connector(PSBT_MULTISIG));
    assert_eq!(FUTURE_VAULTS, &[PQSB_VAULT, PSBT_MULTISIG]);
    assert_eq!(EXPLORERS, &[MEMPOOL_SPACE, MINT_EXPLORER]);
    assert!(FUTURE_CONNECTORS.contains(&ZEUS_LN));
    assert!(FUTURE_CONNECTORS.contains(&SETTLEMENT_BTCPAY));
    assert!(FUTURE_CONNECTORS.contains(&ARK_BEACHHEAD));
    assert!(!is_byo_wallet_connector(SETTLEMENT_GALOY));
    assert!(!is_future_connector(LOOP_SWAP));
    assert!(is_refused_swap_connector(BOLTZ_SWAP));
}

#[test]
fn shipped_profiles_do_not_list_future_connectors() {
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
fn swap_connectors_are_unknown_even_on_a_lab_profile() {
    let profile = Profile::from_toml_str(
        r#"
name = "lab-swaps"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["integration"]
connectors = ["loop-swap", "boltz-swap"]
"#,
    )
    .expect("profile");
    let mut ledger = Ledger::from_profile(profile);
    for connector in [LOOP_SWAP, BOLTZ_SWAP] {
        let err = ledger
            .create_intent(
                &actor("maker-1", Role::Maker),
                IntentRequest::integration(connector, "vd-swap"),
                "2026-12-08T12:00:00Z",
            )
            .expect_err("swap");
        assert!(matches!(err, QuayError::UnknownConnector(name) if name == connector));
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
fn each_byo_wallet_can_enroll_on_a_lab_profile() {
    for connector in BYO_WALLETS {
        let profile = Profile::from_toml_str(&format!(
            r#"
name = "lab-{connector}"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["integration"]
connectors = ["{connector}"]
"#
        ))
        .unwrap_or_else(|err| panic!("{connector}: {err}"));
        let mut ledger = Ledger::from_profile(profile);
        let id = ledger
            .create_intent(
                &actor("maker-1", Role::Maker),
                IntentRequest::integration(*connector, &format!("vd-{connector}")),
                "2026-12-08T12:00:00Z",
            )
            .expect("create");
        ledger
            .decide(
                &actor("checker-1", Role::Checker),
                &id,
                Decision::Approve,
                "2026-12-08T12:05:00Z",
            )
            .expect("approve");
        assert_eq!(ledger.intents()[0].connector.as_deref(), Some(*connector));
    }
}

#[test]
fn nwc_lightning_refuses_connection_string_on_vendor_id() {
    let profile = Profile::from_toml_str(
        r#"
name = "lab-nwc"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["integration"]
connectors = ["nwc-lightning"]
"#,
    )
    .expect("profile");
    let mut ledger = Ledger::from_profile(profile);
    let err = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration(
                NWC_LIGHTNING,
                "nostr+walletconnect://relay?secret=deadbeef",
            ),
            "2026-12-08T12:00:00Z",
        )
        .expect_err("secret");
    assert!(matches!(err, QuayError::MemberDataRefused));
}

#[test]
fn nwc_lightning_refuses_member_data_payload() {
    let profile = Profile::from_toml_str(
        r#"
name = "lab-nwc-payload"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["integration"]
connectors = ["nwc-lightning"]
"#,
    )
    .expect("profile");
    let mut ledger = Ledger::from_profile(profile);
    let err = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest {
                kind: ActionKind::Integration,
                connector: Some(NWC_LIGHTNING.to_string()),
                vendor_decision_id: Some("vd-nwc".to_string()),
                member_data: Some("secret=abc".to_string()),
                network: None,
                device_class: None,
                sink_class: None,
                script_pointer: None,
            },
            "2026-12-08T12:00:00Z",
        )
        .expect_err("member data");
    assert!(matches!(err, QuayError::MemberDataRefused));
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
fn liquid_beachhead_needs_alpha_on_profile() {
    let profile = Profile::from_toml_str(
        r#"
name = "lab-liquid-off"
mask_member_data = true
require_vendor_decision_id = false
allowed_kinds = ["integration"]
connectors = ["liquid-beachhead"]
units = ["sat"]
"#,
    )
    .expect("profile");
    let mut ledger = Ledger::from_profile(profile);
    let err = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration(LIQUID_BEACHHEAD, "vd-liq"),
            "2026-12-08T12:00:00Z",
        )
        .expect_err("alpha");
    assert!(matches!(err, QuayError::AlphaFeatureDisabled("liquid")));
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
