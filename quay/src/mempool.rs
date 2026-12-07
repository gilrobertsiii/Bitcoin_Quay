//! Mempool overlay: a shared intelligence surface, plus a separate mint-desk
//! explorer.
//!
//! [`MEMPOOL_SPACE`] is not a mint product. It is a self-hosted Mempool
//! instance other intelligence tasks can attach to — Anti-Fraud Circle first.
//! Till, vault, and mining scripts stay off that instance so general
//! employees on an intelligence lane cannot browse mint UTXOs.
//!
//! [`MINT_EXPLORER`] is the mint desk's own explorer. It is not listed on
//! general credit-union profiles. Only Compliance can decide its enrollment.
//! The mint's `ChainSource::tx_presence` helper stays inside `mint/` and is
//! not this overlay.

use crate::error::QuayError;
use crate::types::IntentRequest;

/// First reserved intelligence mempool: a self-hosted
/// [Mempool](https://github.com/mempool/mempool) instance (the software
/// behind mempool.space).
///
/// Intelligence tasks query this instance. It is not the mint desk explorer
/// and it is not public mempool.space. Shipped profiles do not list this
/// name.
pub const MEMPOOL_SPACE: &str = "mempool-space";

/// First intelligence consumer of the enhanced mempool:
/// [Anti-Fraud Circle](https://github.com/gilrobertsiii/anti-fraud-circle).
///
/// `afc-node` already polls a Core-compatible mempool (`getrawmempool`,
/// `getmempoolentry`) when registered coins move. Quay records the
/// enrollment; it does not run the Circle. Further intelligence tasks
/// append to [`INTELLIGENCE_TASKS`] the same way.
pub const ANTI_FRAUD_CIRCLE: &str = "anti-fraud-circle";

/// Restricted mint-desk explorer. Looks up evidence-log till, vault, and
/// mining txids for mint operators. Not general employee access. Not the
/// intelligence mempool. Shipped profiles do not list this name.
pub const MINT_EXPLORER: &str = "mint-explorer";

/// Mint doors that mark a profile as mint-desk. A mint explorer may only
/// be listed beside these.
pub const MINT_DESK_DOORS: &[&str] = &[
    "cdk-mint",
    "ldk-lightning",
    "bdk-onchain",
    "bitvault-vault",
    "descriptor-vault",
];

/// Shared intelligence surface. `mempool-space` is the instance; the rest
/// are consumers. Append another kebab-case intelligence name the same way.
pub const INTELLIGENCE_CONNECTORS: &[&str] = &[MEMPOOL_SPACE, ANTI_FRAUD_CIRCLE];

/// Intelligence tasks that consume [`MEMPOOL_SPACE`]. Anti-Fraud Circle is
/// first. Later tasks (sanctions clustering, examiner chain views that are
/// not mint-desk) append here without touching the mint explorer.
pub const INTELLIGENCE_TASKS: &[&str] = &[ANTI_FRAUD_CIRCLE];

/// Watch-only explorer UIs. The intelligence instance and the mint desk
/// instance are different names so they can be allowlisted and staffed
/// separately.
pub const EXPLORERS: &[&str] = &[MEMPOOL_SPACE, MINT_EXPLORER];

/// Mint-desk only. Not on general credit-union or SOC-crosswalk profiles.
pub const MINT_DESK_EXPLORERS: &[&str] = &[MINT_EXPLORER];

pub fn is_intelligence_connector(connector: &str) -> bool {
    INTELLIGENCE_CONNECTORS.contains(&connector)
}

pub fn is_intelligence_task(connector: &str) -> bool {
    INTELLIGENCE_TASKS.contains(&connector)
}

pub fn is_mint_explorer_connector(connector: &str) -> bool {
    MINT_DESK_EXPLORERS.contains(&connector)
}

pub fn is_explorer_connector(connector: &str) -> bool {
    EXPLORERS.contains(&connector)
}

pub fn is_mempool_overlay_connector(connector: &str) -> bool {
    is_intelligence_connector(connector) || is_mint_explorer_connector(connector)
}

pub fn profile_has_mint_desk(connectors: &[String]) -> bool {
    connectors
        .iter()
        .any(|name| MINT_DESK_DOORS.contains(&name.as_str()))
}

pub fn profile_lists_mint_explorer(connectors: &[String]) -> bool {
    connectors
        .iter()
        .any(|name| is_mint_explorer_connector(name))
}

/// A mint-desk explorer on a profile that has no mint doors would give
/// general employees a path to till and vault lookups.
pub fn validate_mint_explorer_profile(connectors: &[String]) -> Result<(), QuayError> {
    if profile_lists_mint_explorer(connectors) && !profile_has_mint_desk(connectors) {
        return Err(QuayError::MintExplorerWrongProfile);
    }
    Ok(())
}

/// Intelligence lanes cannot carry till, vault, or mining scripts. Those
/// belong on the mint explorer, which is staffed separately.
pub fn validate_mempool_request(connector: &str, request: &IntentRequest) -> Result<(), QuayError> {
    let has_script = request
        .script_pointer
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty());
    let has_desk_fields =
        request.sink_class.is_some() || request.device_class.is_some() || has_script;

    if is_intelligence_connector(connector) && has_desk_fields {
        return Err(QuayError::IntelligenceMintBleed(connector.to_string()));
    }
    if is_mint_explorer_connector(connector) && has_desk_fields {
        return Err(QuayError::MintExplorerNoScripts);
    }
    Ok(())
}

pub fn mempool_detail(connector: &str) -> String {
    if is_intelligence_connector(connector) {
        format!("connector={connector} lane=intelligence")
    } else {
        format!("connector={connector} lane=mint-desk")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intelligence_and_mint_desk_are_separate_lanes() {
        assert_eq!(MEMPOOL_SPACE, "mempool-space");
        assert_eq!(ANTI_FRAUD_CIRCLE, "anti-fraud-circle");
        assert_eq!(MINT_EXPLORER, "mint-explorer");
        assert_eq!(INTELLIGENCE_CONNECTORS, &[MEMPOOL_SPACE, ANTI_FRAUD_CIRCLE]);
        assert_eq!(INTELLIGENCE_TASKS, &[ANTI_FRAUD_CIRCLE]);
        assert_eq!(EXPLORERS, &[MEMPOOL_SPACE, MINT_EXPLORER]);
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
        assert!(!is_mempool_overlay_connector("zeus-ln"));
        assert!(!is_mempool_overlay_connector("cdk-mint"));
        assert!(!is_mempool_overlay_connector("bdk-onchain"));
        assert_eq!(
            mempool_detail(MEMPOOL_SPACE),
            "connector=mempool-space lane=intelligence"
        );
        assert_eq!(
            mempool_detail(ANTI_FRAUD_CIRCLE),
            "connector=anti-fraud-circle lane=intelligence"
        );
        assert_eq!(
            mempool_detail(MINT_EXPLORER),
            "connector=mint-explorer lane=mint-desk"
        );
    }

    #[test]
    fn mint_explorer_needs_mint_doors() {
        let general = vec!["core-query".to_string(), MINT_EXPLORER.to_string()];
        assert!(matches!(
            validate_mint_explorer_profile(&general),
            Err(QuayError::MintExplorerWrongProfile)
        ));
        let mint = vec!["cdk-mint".to_string(), MINT_EXPLORER.to_string()];
        assert!(validate_mint_explorer_profile(&mint).is_ok());
        let intel_only = vec![MEMPOOL_SPACE.to_string(), ANTI_FRAUD_CIRCLE.to_string()];
        assert!(validate_mint_explorer_profile(&intel_only).is_ok());
    }
}
