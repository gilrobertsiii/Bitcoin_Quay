/// First reserved bring-your-own member wallet: [ZEUS Wallet](https://zeusln.com/).
///
/// Members who already have ZEUS settle Lightning against the enclosed mint's
/// Lightning door (`ldk-lightning`) over BOLT11. They never receive a Cashu
/// service token or mint notes. Shipped profiles do not list this name.
pub const ZEUS_LN: &str = "zeus-ln";

/// Named wallets members may already hold. Each attaches only at the mint
/// Lightning door. Outside builders add another name the same way.
pub const BYO_WALLETS: &[&str] = &[ZEUS_LN];

/// Connector names reserved for a later sidecar. Not on shipped profiles.
pub const FUTURE_CONNECTORS: &[&str] = BYO_WALLETS;

pub fn is_byo_wallet_connector(connector: &str) -> bool {
    BYO_WALLETS.contains(&connector)
}

pub fn is_future_connector(connector: &str) -> bool {
    is_byo_wallet_connector(connector)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeus_ln_is_a_byo_wallet_not_a_mint_door() {
        assert_eq!(ZEUS_LN, "zeus-ln");
        assert_eq!(BYO_WALLETS, &[ZEUS_LN]);
        assert_eq!(FUTURE_CONNECTORS, BYO_WALLETS);
        assert!(is_byo_wallet_connector(ZEUS_LN));
        assert!(is_future_connector(ZEUS_LN));
        assert!(!is_byo_wallet_connector("ldk-lightning"));
        assert!(!is_byo_wallet_connector("cdk-mint"));
    }
}
