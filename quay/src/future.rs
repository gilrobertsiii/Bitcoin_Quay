//! Future connector names: bring-your-own wallets and the mempool overlay.
//!
//! Members keep the Lightning wallet they already have. The credit union's
//! existing member app (the core-banking vendor app, not Bitcoin Quay) shows
//! only the rail balance the core records. It does not surface wallet
//! capabilities. ZEUS is the first reserved wallet name; more Lightning
//! wallets append to [`BYO_WALLETS`] the same way. Altcoin wallets are a
//! later lane and are not named here.
//!
//! The mempool overlay lives in [`crate::mempool`]: a shared intelligence
//! instance (`mempool-space`) that tasks such as Anti-Fraud Circle can
//! attach to, and a separate mint-desk explorer that is not general
//! employee access.

use crate::mempool::{
    ANTI_FRAUD_CIRCLE, MEMPOOL_SPACE, MINT_EXPLORER, is_mempool_overlay_connector,
};

/// First reserved bring-your-own member wallet: [ZEUS Wallet](https://zeusln.com/).
///
/// Members who already have ZEUS settle Lightning against the enclosed mint's
/// Lightning door (`ldk-lightning`) over BOLT11. They never receive a Cashu
/// service token or mint notes. The credit union member app shows the core
/// rail balance, not ZEUS. Shipped profiles do not list this name.
pub const ZEUS_LN: &str = "zeus-ln";

/// Named Lightning wallets members may already hold. Each attaches only at
/// the mint Lightning door over BOLT11. The member app still shows one core
/// rail balance, whichever wallet paid or was paid. Outside builders add
/// another kebab-case name the same way. This list is Bitcoin Lightning
/// only; altcoin wallets wait for a later lane.
pub const BYO_WALLETS: &[&str] = &[ZEUS_LN];

/// Connector names reserved for a later sidecar. Not on shipped profiles.
pub const FUTURE_CONNECTORS: &[&str] = &[ZEUS_LN, MEMPOOL_SPACE, ANTI_FRAUD_CIRCLE, MINT_EXPLORER];

pub fn is_byo_wallet_connector(connector: &str) -> bool {
    BYO_WALLETS.contains(&connector)
}

pub fn is_future_connector(connector: &str) -> bool {
    is_byo_wallet_connector(connector) || is_mempool_overlay_connector(connector)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeus_ln_is_the_first_byo_wallet_not_a_mint_door() {
        assert_eq!(ZEUS_LN, "zeus-ln");
        assert_eq!(BYO_WALLETS[0], ZEUS_LN);
        assert_eq!(BYO_WALLETS, &[ZEUS_LN]);
        assert!(is_byo_wallet_connector(ZEUS_LN));
        assert!(is_future_connector(ZEUS_LN));
        assert!(!is_byo_wallet_connector("ldk-lightning"));
        assert!(!is_byo_wallet_connector("cdk-mint"));
        // Additional Lightning wallets append to BYO_WALLETS. Altcoin names
        // do not belong on this list.
        assert!(!is_byo_wallet_connector("core-query"));
        assert!(!is_byo_wallet_connector(MEMPOOL_SPACE));
        assert!(!is_byo_wallet_connector(ANTI_FRAUD_CIRCLE));
        assert!(!is_byo_wallet_connector(MINT_EXPLORER));
    }

    #[test]
    fn future_connectors_keep_wallets_and_mempool_lanes_apart() {
        assert_eq!(
            FUTURE_CONNECTORS,
            &[ZEUS_LN, MEMPOOL_SPACE, ANTI_FRAUD_CIRCLE, MINT_EXPLORER]
        );
        assert!(is_future_connector(MEMPOOL_SPACE));
        assert!(is_future_connector(ANTI_FRAUD_CIRCLE));
        assert!(is_future_connector(MINT_EXPLORER));
        assert!(!is_future_connector("cdk-mint"));
        assert!(!is_future_connector("core-query"));
    }
}
