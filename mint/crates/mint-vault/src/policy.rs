use mint_core::{LabNetwork, WatchedDescriptor, connectors};
use serde::{Deserialize, Serialize};

use crate::error::VaultError;

/// The BIP341 nothing-up-my-sleeve point. Used as the Taproot internal key so
/// the key path is unspendable and every spend goes through a script path.
pub const NUMS_POINT: &str = "50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0";

/// Blocks in two hours and in fifteen days: BitVault's documented range for
/// the operational delay.
pub const MIN_DELAY_BLOCKS: u32 = 12;
pub const MAX_DELAY_BLOCKS: u32 = 2_160;

/// BitVault's published B-SSL construction, built from public keys.
///
/// - operational: `key_a` and co-signer `key_c`. The delay rides on the
///   transaction's lock time, and the gate refuses to co-sign a shorter one.
/// - user fallback: `key_a` and `key_b` after `fallback_height` (about a year).
/// - recovery: `key_b` and `key_c` after `recovery_height` (about three years).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BsslTemplate {
    /// Descriptor key expressions with origins, e.g. `[fp/86'/1'/0']tpub…/0/*`.
    pub key_a: String,
    pub key_b: String,
    pub key_c: String,
    pub delay_blocks: u32,
    pub fallback_height: u32,
    pub recovery_height: u32,
}

impl BsslTemplate {
    pub fn descriptor_string(&self) -> String {
        format!(
            "tr({NUMS_POINT},{{and_v(v:pk({a}),pk({c})),{{and_v(v:pk({a}),and_v(v:pk({b}),after({t1}))),and_v(v:pk({b}),and_v(v:pk({c}),after({t3})))}}}})",
            a = self.key_a,
            b = self.key_b,
            c = self.key_c,
            t1 = self.fallback_height,
            t3 = self.recovery_height,
        )
    }

    pub fn validate(&self, network: LabNetwork) -> Result<(), VaultError> {
        if self.delay_blocks == 0 {
            return Err(VaultError::Policy(
                "delay_blocks must be at least 1".to_string(),
            ));
        }
        if !network.allows_software_keys()
            && !(MIN_DELAY_BLOCKS..=MAX_DELAY_BLOCKS).contains(&self.delay_blocks)
        {
            return Err(VaultError::Policy(format!(
                "delay_blocks must be between {MIN_DELAY_BLOCKS} (two hours) and {MAX_DELAY_BLOCKS} (fifteen days)"
            )));
        }
        if self.fallback_height >= self.recovery_height {
            return Err(VaultError::Policy(
                "the user fallback must open before the recovery path".to_string(),
            ));
        }
        if self.recovery_height >= 500_000_000 {
            return Err(VaultError::Policy(
                "timelocks are block heights and must be below 500000000".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum VaultPolicy {
    /// BitVault's B-SSL time-delay vault.
    Bitvault(BsslTemplate),
    /// Any public miniscript descriptor, such as a Liana wallet's.
    Descriptor {
        descriptor: String,
        /// Lock-time delay the gate requires on a co-signed spend. Zero
        /// means none.
        #[serde(default)]
        min_delay_blocks: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RecoveryInfo {
    pub connector: &'static str,
    pub descriptor: String,
    pub paths: Vec<String>,
}

impl VaultPolicy {
    pub fn connector(&self) -> &'static str {
        match self {
            VaultPolicy::Bitvault(_) => connectors::BITVAULT,
            VaultPolicy::Descriptor { .. } => connectors::DESCRIPTOR_VAULT,
        }
    }

    pub fn descriptor_string(&self) -> String {
        match self {
            VaultPolicy::Bitvault(template) => template.descriptor_string(),
            VaultPolicy::Descriptor { descriptor, .. } => descriptor.clone(),
        }
    }

    pub fn descriptor(&self, network: LabNetwork) -> Result<WatchedDescriptor, VaultError> {
        if let VaultPolicy::Bitvault(template) = self {
            template.validate(network)?;
        }
        Ok(WatchedDescriptor::parse(
            &self.descriptor_string(),
            network,
        )?)
    }

    pub fn min_delay_blocks(&self) -> u32 {
        match self {
            VaultPolicy::Bitvault(template) => template.delay_blocks,
            VaultPolicy::Descriptor {
                min_delay_blocks, ..
            } => *min_delay_blocks,
        }
    }

    pub fn recovery_info(&self) -> RecoveryInfo {
        let paths = match self {
            VaultPolicy::Bitvault(template) => vec![
                format!(
                    "operational: key A + co-signer C, lock time at least {} blocks past the tip",
                    template.delay_blocks
                ),
                format!(
                    "user fallback: keys A + B from height {}, no co-signer",
                    template.fallback_height
                ),
                format!(
                    "recovery: keys B + C from height {}",
                    template.recovery_height
                ),
            ],
            VaultPolicy::Descriptor {
                min_delay_blocks, ..
            } => vec![format!(
                "spending paths are the descriptor's; the gate requires a lock time {min_delay_blocks} blocks past the tip"
            )],
        };
        RecoveryInfo {
            connector: self.connector(),
            descriptor: self.descriptor_string(),
            paths,
        }
    }
}
