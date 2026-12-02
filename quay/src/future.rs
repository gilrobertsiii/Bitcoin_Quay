/// Reserved Lightning provider selector for [ZEUS Wallet](https://zeusln.com/).
///
/// Shipped profiles do not list this name. An intent that uses it is refused
/// until an operator allowlists it. No sidecar ships in this tree.
pub const ZEUS_LN: &str = "zeus-ln";

/// Connector names reserved for a later sidecar. Not on shipped profiles.
pub const FUTURE_CONNECTORS: &[&str] = &[ZEUS_LN];

pub fn is_future_connector(connector: &str) -> bool {
    FUTURE_CONNECTORS.contains(&connector)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeus_ln_is_reserved_and_distinct_from_the_mint_lightning_door() {
        assert_eq!(ZEUS_LN, "zeus-ln");
        assert!(is_future_connector(ZEUS_LN));
        assert!(!is_future_connector("ldk-lightning"));
        assert!(!is_future_connector("cdk-mint"));
    }
}
