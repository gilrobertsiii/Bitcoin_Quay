use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use mint_core::config::{NodeConfig, QuayConfig, is_private_bind};
use mint_core::tokens::is_token_hash;
use mint_core::{ConfigError, DestinationName, LabNetwork};
use serde::Deserialize;

use crate::policy::VaultPolicy;

/// Configuration for `vault-gate`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateConfig {
    pub network: LabNetwork,
    pub listen: SocketAddr,
    pub operator_token_sha256: String,
    pub auditor_token_sha256: String,
    #[serde(default = "default_max_fee")]
    pub max_fee_sat: u64,
    pub pending_file: PathBuf,
    #[serde(default = "default_release_interval")]
    pub release_interval_secs: u64,
    pub node: NodeConfig,
    pub quay: QuayConfig,
    pub mint: MintLink,
    pub vaults: Vec<VaultConfig>,
    pub cosigner: CoSignerConfig,
}

fn default_max_fee() -> u64 {
    5_000
}
fn default_release_interval() -> u64 {
    10
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MintLink {
    pub admin_url: String,
    /// File holding the mint's read-only service token.
    pub token_file: PathBuf,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VaultConfig {
    pub name: DestinationName,
    pub policy: VaultPolicy,
    #[serde(default = "default_lookahead")]
    pub lookahead: u32,
    #[serde(default)]
    pub watch_from_height: u32,
}

fn default_lookahead() -> u32 {
    20
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CoSignerConfig {
    /// Key C in a local file. Regtest only.
    Lab { xprv_file: PathBuf },
    /// Key C behind HTTP.
    External { url: String },
}

impl GateConfig {
    pub fn from_toml_str(text: &str) -> Result<Self, ConfigError> {
        let config: Self =
            toml::from_str(text).map_err(|err| ConfigError::Parse(err.to_string()))?;
        if !is_private_bind(&config.listen) {
            return Err(ConfigError::Invalid(format!(
                "listen {} must be a loopback or private address",
                config.listen
            )));
        }
        for hash in [&config.operator_token_sha256, &config.auditor_token_sha256] {
            if !is_token_hash(hash) {
                return Err(ConfigError::Invalid(
                    "token hashes must be lowercase SHA-256 hex digests".to_string(),
                ));
            }
        }
        if config.vaults.is_empty() {
            return Err(ConfigError::Invalid(
                "at least one vault is required".to_string(),
            ));
        }
        if matches!(config.cosigner, CoSignerConfig::Lab { .. })
            && !config.network.allows_software_keys()
        {
            return Err(ConfigError::Invalid(
                "the lab co-signer is regtest-only; use kind = \"external\" on signet".to_string(),
            ));
        }
        for vault in &config.vaults {
            vault
                .policy
                .descriptor(config.network)
                .map_err(|err| ConfigError::Invalid(format!("vault `{}`: {err}", vault.name)))?;
        }
        Ok(config)
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let base = path
            .as_ref()
            .parent()
            .unwrap_or(Path::new("."))
            .to_path_buf();
        let mut config = Self::from_toml_str(&std::fs::read_to_string(path.as_ref())?)?;
        let fix = |path: &mut PathBuf| {
            if path.is_relative() {
                *path = base.join(&*path);
            }
        };
        fix(&mut config.pending_file);
        fix(&mut config.quay.ledger);
        fix(&mut config.mint.token_file);
        match &mut config.node.auth {
            mint_core::RpcAuth::Cookie { path } => fix(path),
            mint_core::RpcAuth::UserPass { password_file, .. } => fix(password_file),
        }
        if let CoSignerConfig::Lab { xprv_file } = &mut config.cosigner {
            fix(xprv_file);
        }
        Ok(config)
    }
}
