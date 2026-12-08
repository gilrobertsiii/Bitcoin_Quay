//! Future connector names: bring-your-own wallets, inbound settlement plugins,
//! protocol glue, beachheads, the mempool overlay, and vault lanes that are
//! not on shipped profiles.
//!
//! Members keep the Lightning wallet they already have. The credit union's
//! existing member app (the core-banking vendor app, not Bitcoin Quay) shows
//! only the rail balance the core records. It does not surface wallet
//! capabilities. ZEUS is the first reserved wallet name; more Lightning
//! wallets append to [`BYO_WALLETS`] the same way. Altcoin wallets are a
//! later lane and are not named here.
//!
//! Full inbound catalog: [`docs/plans/byow-inbound-integration.md`](../../docs/plans/byow-inbound-integration.md).

use crate::error::QuayError;
use crate::mempool::{
    ANTI_FRAUD_CIRCLE, MEMPOOL_SPACE, MINT_EXPLORER, is_mempool_overlay_connector,
};

/// First reserved bring-your-own member wallet: [ZEUS Wallet](https://zeusln.com/).
pub const ZEUS_LN: &str = "zeus-ln";
pub const BLIXT_LN: &str = "blixt-ln";
pub const ALBY: &str = "alby";
pub const ECLAIR_MOBILE: &str = "eclair-mobile";
pub const PHOENIX: &str = "phoenix";
pub const BREEZ_SDK: &str = "breez-sdk";
pub const NWC_LIGHTNING: &str = "nwc-lightning";
pub const SEEDSIGNER: &str = "seedsigner";
pub const ADDRESS_WATCH: &str = "address-watch";

/// Optional LNURL-pay / Lightning Address in front of the same BOLT11.
pub const LNURL_GATEWAY: &str = "lnurl-gateway";

/// Who issues the receive target. `settlement-mint` names the role of
/// `ldk-lightning` / `cdk-mint`, not a separate mint binary.
pub const SETTLEMENT_MINT: &str = "settlement-mint";
pub const SETTLEMENT_GALOY: &str = "settlement-galoy";
pub const SETTLEMENT_BTCPAY: &str = "settlement-btcpay";
pub const SETTLEMENT_LND: &str = "settlement-lnd";
pub const SETTLEMENT_CLN: &str = "settlement-cln";

/// Member Lightning and on-chain source wallets. Each enrolls on the profile
/// allowlist; settlement still goes through a separate plugin.
pub const BYO_WALLETS: &[&str] = &[
    ZEUS_LN,
    BLIXT_LN,
    ALBY,
    ECLAIR_MOBILE,
    PHOENIX,
    BREEZ_SDK,
    NWC_LIGHTNING,
    SEEDSIGNER,
    ADDRESS_WATCH,
];

pub const PROTOCOL_GLUE: &[&str] = &[LNURL_GATEWAY];

pub const SETTLEMENT_PLUGINS: &[&str] = &[
    SETTLEMENT_MINT,
    SETTLEMENT_GALOY,
    SETTLEMENT_BTCPAY,
    SETTLEMENT_LND,
    SETTLEMENT_CLN,
];

/// Read-only mint doors. Not mixable into `sat`.
pub const LIQUID_BEACHHEAD: &str = "liquid-beachhead";
pub const ARK_BEACHHEAD: &str = "ark-beachhead";

pub const BEACHHEAD_CONNECTORS: &[&str] = &[LIQUID_BEACHHEAD, ARK_BEACHHEAD];

/// Reserved vault connector for Espresso PQSB (Practical Quantum Safe
/// Bitcoin). This is a reserve lock, not a member wallet. Shipped profiles
/// do not list it. Intents against it need `alpha_features = ["pqsb"]`.
pub const PQSB_VAULT: &str = "pqsb-vault";

/// Sparrow / Specter treasury PSBT coordinators — not BYOW.
pub const PSBT_MULTISIG: &str = "psbt-multisig";

/// Named destination for the PQSB lock inventory. Treasury moves name this,
/// never a raw address. Shipped profiles do not list it.
pub const VAULT_PQSB: &str = "vault-pqsb";

/// Future vault connectors. Separate from [`BYO_WALLETS`]: those are member
/// wallets; these are institutional reserve locks and treasury coordinators.
pub const FUTURE_VAULTS: &[&str] = &[PQSB_VAULT, PSBT_MULTISIG];

/// Submarine swap tools stay off the catalog until explicitly named.
pub const LOOP_SWAP: &str = "loop-swap";
pub const BOLTZ_SWAP: &str = "boltz-swap";

/// Connector names reserved for a later sidecar or vault lane. Not on
/// shipped profiles.
pub const FUTURE_CONNECTORS: &[&str] = &[
    ZEUS_LN,
    BLIXT_LN,
    ALBY,
    ECLAIR_MOBILE,
    PHOENIX,
    BREEZ_SDK,
    NWC_LIGHTNING,
    SEEDSIGNER,
    ADDRESS_WATCH,
    LNURL_GATEWAY,
    SETTLEMENT_MINT,
    SETTLEMENT_GALOY,
    SETTLEMENT_BTCPAY,
    SETTLEMENT_LND,
    SETTLEMENT_CLN,
    LIQUID_BEACHHEAD,
    ARK_BEACHHEAD,
    MEMPOOL_SPACE,
    ANTI_FRAUD_CIRCLE,
    MINT_EXPLORER,
    PQSB_VAULT,
    PSBT_MULTISIG,
];

pub fn is_byo_wallet_connector(connector: &str) -> bool {
    BYO_WALLETS.contains(&connector)
}

pub fn is_protocol_glue_connector(connector: &str) -> bool {
    PROTOCOL_GLUE.contains(&connector)
}

pub fn is_settlement_plugin_connector(connector: &str) -> bool {
    SETTLEMENT_PLUGINS.contains(&connector)
}

pub fn is_beachhead_connector(connector: &str) -> bool {
    BEACHHEAD_CONNECTORS.contains(&connector)
}

pub fn is_future_vault_connector(connector: &str) -> bool {
    FUTURE_VAULTS.contains(&connector)
}

pub fn is_refused_swap_connector(connector: &str) -> bool {
    matches!(connector, LOOP_SWAP | BOLTZ_SWAP)
}

pub fn is_future_connector(connector: &str) -> bool {
    is_byo_wallet_connector(connector)
        || is_protocol_glue_connector(connector)
        || is_settlement_plugin_connector(connector)
        || is_beachhead_connector(connector)
        || is_mempool_overlay_connector(connector)
        || is_future_vault_connector(connector)
}

/// NWC connection strings are spend capabilities. They must not live on the
/// Quay ledger as vendor ids or member payloads.
pub fn validate_byow_integration_request(
    connector: &str,
    vendor_decision_id: Option<&str>,
) -> Result<(), QuayError> {
    if connector != NWC_LIGHTNING {
        return Ok(());
    }
    if let Some(id) = vendor_decision_id {
        let lower = id.to_ascii_lowercase();
        if lower.contains("nostr+walletconnect") || lower.contains("secret=") {
            return Err(QuayError::MemberDataRefused);
        }
    }
    Ok(())
}

/// The alpha feature a profile must enable before this connector can be used.
pub fn connector_alpha_feature(connector: &str) -> Option<&'static str> {
    match connector {
        PQSB_VAULT => Some(crate::profile::ALPHA_PQSB),
        LIQUID_BEACHHEAD => Some(crate::profile::ALPHA_LIQUID),
        ARK_BEACHHEAD => Some(crate::profile::ALPHA_ARK),
        _ => None,
    }
}

/// The alpha feature a profile must enable before this destination can be used.
pub fn destination_alpha_feature(destination: &str) -> Option<&'static str> {
    match destination {
        VAULT_PQSB => Some(crate::profile::ALPHA_PQSB),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byo_wallets_stay_separate_from_settlement_and_beachheads() {
        assert_eq!(BYO_WALLETS[0], ZEUS_LN);
        assert!(is_byo_wallet_connector(ZEUS_LN));
        assert!(is_byo_wallet_connector(ADDRESS_WATCH));
        assert!(!is_byo_wallet_connector(SETTLEMENT_MINT));
        assert!(!is_byo_wallet_connector(LNURL_GATEWAY));
        assert!(!is_byo_wallet_connector(LIQUID_BEACHHEAD));
        assert!(!is_byo_wallet_connector(PSBT_MULTISIG));
        assert!(!is_byo_wallet_connector("ldk-lightning"));
    }

    #[test]
    fn swap_connectors_are_not_catalogued() {
        assert!(!is_future_connector(LOOP_SWAP));
        assert!(!is_future_connector(BOLTZ_SWAP));
        assert!(is_refused_swap_connector(LOOP_SWAP));
    }

    #[test]
    fn nwc_vendor_id_must_not_carry_connection_secrets() {
        assert!(
            validate_byow_integration_request(
                NWC_LIGHTNING,
                Some("nostr+walletconnect://relay?secret=abc")
            )
            .is_err()
        );
        assert!(validate_byow_integration_request(NWC_LIGHTNING, Some("vd-ok")).is_ok());
        assert!(
            validate_byow_integration_request(ZEUS_LN, Some("nostr+walletconnect://x")).is_ok()
        );
    }

    #[test]
    fn beachheads_need_alpha_features() {
        assert_eq!(
            connector_alpha_feature(LIQUID_BEACHHEAD),
            Some(crate::profile::ALPHA_LIQUID)
        );
        assert_eq!(
            connector_alpha_feature(ARK_BEACHHEAD),
            Some(crate::profile::ALPHA_ARK)
        );
    }
}
