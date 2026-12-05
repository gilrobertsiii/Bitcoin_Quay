//! Future connector names: bring-your-own wallets and watch-only explorers.
//!
//! Members keep the Lightning wallet they already have. The credit union's
//! existing member app (the core-banking vendor app, not Bitcoin Quay) shows
//! only the rail balance the core records. It does not surface wallet
//! capabilities. ZEUS is the first reserved wallet name; more Lightning
//! wallets append to [`BYO_WALLETS`] the same way. Altcoin wallets are a
//! later lane and are not named here.
//!
//! Desk broadcasts already enter the node mempool. Confirmed watchers do
//! not count that as backing. [`EXPLORERS`] names a self-hosted instance
//! an examiner can use to look up those txids. It is not a wallet.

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

/// First reserved watch-only explorer: a self-hosted
/// [Mempool](https://github.com/mempool/mempool) instance (the software
/// behind mempool.space).
///
/// Examiners look up txids already written to the evidence log after a desk
/// broadcast. The instance stays on a private network. Public mempool.space
/// is not this connector: querying it with till or vault scripts would leak
/// watch-only addresses. Shipped profiles do not list this name.
pub const MEMPOOL_SPACE: &str = "mempool-space";

/// Named explorers a credit union may run beside the node. Each is
/// watch-only. None of them broadcasts, holds keys, or counts unconfirmed
/// value as backing. Outside builders add another kebab-case name the same
/// way.
pub const EXPLORERS: &[&str] = &[MEMPOOL_SPACE];

/// Connector names reserved for a later sidecar. Not on shipped profiles.
pub const FUTURE_CONNECTORS: &[&str] = &[ZEUS_LN, MEMPOOL_SPACE];

pub fn is_byo_wallet_connector(connector: &str) -> bool {
    BYO_WALLETS.contains(&connector)
}

pub fn is_explorer_connector(connector: &str) -> bool {
    EXPLORERS.contains(&connector)
}

pub fn is_future_connector(connector: &str) -> bool {
    is_byo_wallet_connector(connector) || is_explorer_connector(connector)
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
    }

    #[test]
    fn mempool_space_is_the_first_explorer_not_a_wallet() {
        assert_eq!(MEMPOOL_SPACE, "mempool-space");
        assert_eq!(EXPLORERS, &[MEMPOOL_SPACE]);
        assert_eq!(FUTURE_CONNECTORS, &[ZEUS_LN, MEMPOOL_SPACE]);
        assert!(is_explorer_connector(MEMPOOL_SPACE));
        assert!(is_future_connector(MEMPOOL_SPACE));
        assert!(!is_explorer_connector(ZEUS_LN));
        assert!(!is_explorer_connector("bdk-onchain"));
        assert!(!is_explorer_connector("core-query"));
    }
}
