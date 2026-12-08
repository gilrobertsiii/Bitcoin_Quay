use std::collections::{BTreeMap, BTreeSet};
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::chain::RpcAuth;
use crate::descriptors::WatchedDescriptor;
use crate::error::ConfigError;
use crate::names::{DeskName, DestinationName, Unit};
use crate::network::LabNetwork;
use crate::pqsb::PqsbLockIndex;
use crate::tokens::is_token_hash;

/// Configuration for `quay-mintd`. The vault gate and the auditor read the
/// same file for the mint's network, destinations, and data paths.
///
/// Secrets never appear inline: mnemonics and passwords are file paths, and
/// service tokens are stored as SHA-256 hashes.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MintdConfig {
    pub network: LabNetwork,
    pub node: NodeConfig,
    pub quay: QuayConfig,
    pub enclosure: EnclosureConfig,
    pub desks: Vec<DeskConfig>,
    pub mint: MintSection,
    pub signatory: SignatoryConfig,
    pub lightning: LightningConfig,
    #[serde(default)]
    pub onchain: Option<OnchainConfig>,
    #[serde(default)]
    pub destinations: BTreeMap<String, DestinationConfig>,
    #[serde(default)]
    pub alpha: AlphaConfig,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeConfig {
    pub rpc_url: String,
    pub auth: RpcAuth,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuayConfig {
    pub ledger: PathBuf,
    pub service_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnclosureConfig {
    /// The Cashu API for desk wallets. Loopback or a private address only.
    pub listen: SocketAddr,
    /// Status, sync, and auto-halt. Loopback or a private address only.
    pub admin_listen: SocketAddr,
    pub admin_token_sha256: String,
    pub auditor_token_sha256: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeskConfig {
    pub name: DeskName,
    pub token_sha256: String,
    /// Treasury desks carry vault rebalances and till sweeps.
    #[serde(default)]
    pub treasury: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MintSection {
    pub data_dir: PathBuf,
    pub units: Vec<Unit>,
    #[serde(default = "default_quote_ttl")]
    pub quote_ttl_secs: u64,
    /// After this long, a paid quote that never issued is closed back to its
    /// core operation, and a stuck melt is returned.
    #[serde(default = "default_reserve_close")]
    pub reserve_close_after_secs: u64,
    #[serde(default = "default_rotation_days")]
    pub keyset_rotation_days: u32,
    #[serde(default = "default_sync_interval")]
    pub sync_interval_secs: u64,
    #[serde(default = "default_mint_max")]
    pub max_amount: u64,
}

fn default_quote_ttl() -> u64 {
    600
}
fn default_reserve_close() -> u64 {
    3_600
}
fn default_rotation_days() -> u32 {
    90
}
fn default_sync_interval() -> u64 {
    10
}
fn default_mint_max() -> u64 {
    100_000_000
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum SignatoryConfig {
    /// Signing keys live in the mint process. Regtest only.
    Embedded { mnemonic_file: PathBuf },
    /// Signing keys live on a separate `cdk-signatory` host.
    Remote {
        host: String,
        port: u16,
        #[serde(default)]
        tls_dir: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "backend", rename_all = "snake_case", deny_unknown_fields)]
pub enum LightningConfig {
    /// CDK's fake backend: invoices pay themselves. Regtest only.
    Fake,
    Ldk {
        storage_dir: PathBuf,
        listen: Vec<String>,
        mnemonic_file: PathBuf,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "backend", rename_all = "snake_case", deny_unknown_fields)]
pub enum OnchainConfig {
    /// CDK's fake on-chain backend. Regtest only.
    Fake,
    Bdk {
        storage_dir: PathBuf,
        mnemonic_file: PathBuf,
        #[serde(default = "default_confs")]
        num_confs: u32,
        /// The till's watch-only view scans blocks from here.
        #[serde(default)]
        watch_from_height: u32,
    },
}

fn default_confs() -> u32 {
    1
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DestinationRole {
    /// The mint's own on-chain receive side. Addresses come from on-chain
    /// mint quotes, one per vault rebalance.
    Till,
    /// A vault. Addresses come from its public descriptor, or from a PQSB
    /// public lock index when `kind = "pqsb"`.
    Vault,
}

/// How a vault destination names the scripts it watches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum VaultKind {
    /// A public miniscript descriptor with a lookahead window.
    #[default]
    Descriptor,
    /// A public PQSB lock index: one-time P2WSH scripts, no descriptor.
    Pqsb,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DestinationConfig {
    pub role: DestinationRole,
    #[serde(default)]
    pub kind: VaultKind,
    #[serde(default)]
    pub descriptor: Option<String>,
    /// How many addresses of a ranged vault descriptor to accept and watch.
    #[serde(default = "default_lookahead")]
    pub lookahead: u32,
    /// Path to a public PQSB lock index (scriptPubKeys only). Required when
    /// `kind = "pqsb"`.
    #[serde(default)]
    pub lock_index: Option<PathBuf>,
}

fn default_lookahead() -> u32 {
    20
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlphaConfig {
    /// Runtime lock for the Stable Channels door. The door stays inactive
    /// in this release even when every lock is set.
    #[serde(default)]
    pub stable_channels: bool,
    #[serde(default)]
    pub stable_channels_lsp: Option<String>,
    /// Runtime lock for the PQSB vault lane. Spends stay refused even when
    /// every lock is set.
    #[serde(default)]
    pub pqsb: bool,
    /// Optional path to an external PQSB solver. The sidecar does not invoke
    /// it until a later activation.
    #[serde(default)]
    pub pqsb_tool: Option<PathBuf>,
}

impl MintdConfig {
    pub fn from_toml_str(text: &str) -> Result<Self, ConfigError> {
        let config: Self =
            toml::from_str(text).map_err(|err| ConfigError::Parse(err.to_string()))?;
        config.validate()?;
        Ok(config)
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let text = std::fs::read_to_string(path.as_ref())?;
        let mut config = Self::from_toml_str(&text)?;
        config.resolve_relative_paths(path.as_ref().parent().unwrap_or(Path::new(".")));
        config.validate_pqsb_indexes()?;
        Ok(config)
    }

    fn validate(&self) -> Result<(), ConfigError> {
        let regtest = self.network.allows_software_keys();
        for (label, addr) in [
            ("enclosure.listen", self.enclosure.listen),
            ("enclosure.admin_listen", self.enclosure.admin_listen),
        ] {
            if !is_private_bind(&addr) {
                return Err(ConfigError::Invalid(format!(
                    "{label} {addr} must be a loopback or private address; the mint is not public"
                )));
            }
        }
        if self.enclosure.listen == self.enclosure.admin_listen {
            return Err(invalid(
                "enclosure.listen and enclosure.admin_listen must differ",
            ));
        }
        for (label, hash) in [
            ("admin_token_sha256", &self.enclosure.admin_token_sha256),
            ("auditor_token_sha256", &self.enclosure.auditor_token_sha256),
        ] {
            if !is_token_hash(hash) {
                return Err(ConfigError::Invalid(format!(
                    "enclosure.{label} must be a lowercase SHA-256 hex digest"
                )));
            }
        }
        if self.quay.service_id.trim().is_empty() {
            return Err(invalid("quay.service_id is empty"));
        }

        if self.desks.is_empty() {
            return Err(invalid("at least one desk is required"));
        }
        let mut desk_names = BTreeSet::new();
        let mut token_hashes = BTreeSet::new();
        for desk in &self.desks {
            if !desk_names.insert(desk.name.clone()) {
                return Err(ConfigError::Invalid(format!(
                    "desk `{}` appears twice",
                    desk.name
                )));
            }
            if !is_token_hash(&desk.token_sha256) {
                return Err(ConfigError::Invalid(format!(
                    "desk `{}` token_sha256 must be a lowercase SHA-256 hex digest",
                    desk.name
                )));
            }
            if !token_hashes.insert(desk.token_sha256.as_str()) {
                return Err(invalid("two desks share a token"));
            }
        }
        if !self.desks.iter().any(|desk| desk.treasury) {
            return Err(invalid("one desk must be marked treasury = true"));
        }
        for (label, hash) in [
            (
                "admin_token_sha256",
                self.enclosure.admin_token_sha256.as_str(),
            ),
            (
                "auditor_token_sha256",
                self.enclosure.auditor_token_sha256.as_str(),
            ),
        ] {
            if !token_hashes.insert(hash) {
                return Err(ConfigError::Invalid(format!(
                    "enclosure.{label} must differ from every desk token and from the other enclosure token hash"
                )));
            }
        }

        if self.mint.units.is_empty() {
            return Err(invalid("mint.units is empty"));
        }
        let mut units = BTreeSet::new();
        for unit in &self.mint.units {
            if !units.insert(unit.as_str()) {
                return Err(ConfigError::Invalid(format!("unit `{unit}` appears twice")));
            }
            if unit.is_alpha_reserved() && !self.alpha.stable_channels {
                return Err(ConfigError::Invalid(format!(
                    "unit `{unit}` is reserved for the Stable Channels alpha door"
                )));
            }
        }

        if !regtest {
            if matches!(self.signatory, SignatoryConfig::Embedded { .. }) {
                return Err(invalid(
                    "an embedded signatory is regtest-only; signet needs signatory.mode = \"remote\"",
                ));
            }
            if matches!(self.lightning, LightningConfig::Fake) {
                return Err(invalid("the fake Lightning backend is regtest-only"));
            }
            if matches!(self.onchain, Some(OnchainConfig::Fake)) {
                return Err(invalid("the fake on-chain backend is regtest-only"));
            }
        }

        let mut tills = 0;
        for (name, destination) in &self.destinations {
            name.parse::<DestinationName>()?;
            match destination.role {
                DestinationRole::Till => {
                    tills += 1;
                    if destination.descriptor.is_some() || destination.lock_index.is_some() {
                        return Err(ConfigError::Invalid(format!(
                            "till destination `{name}` takes no descriptor or lock index; its addresses come from mint quotes"
                        )));
                    }
                    if destination.kind != VaultKind::Descriptor {
                        return Err(ConfigError::Invalid(format!(
                            "till destination `{name}` cannot be kind = \"pqsb\""
                        )));
                    }
                }
                DestinationRole::Vault => match destination.kind {
                    VaultKind::Descriptor => {
                        if destination.lock_index.is_some() {
                            return Err(ConfigError::Invalid(format!(
                                "vault destination `{name}` is a descriptor vault; it takes no lock index"
                            )));
                        }
                        let text = destination.descriptor.as_deref().ok_or_else(|| {
                            ConfigError::Invalid(format!(
                                "vault destination `{name}` needs a descriptor"
                            ))
                        })?;
                        WatchedDescriptor::parse(text, self.network).map_err(|err| {
                            ConfigError::Invalid(format!("vault destination `{name}`: {err}"))
                        })?;
                    }
                    VaultKind::Pqsb => {
                        if destination.descriptor.is_some() {
                            return Err(ConfigError::Invalid(format!(
                                "pqsb destination `{name}` takes a public lock index, not a descriptor"
                            )));
                        }
                        if !self.alpha.pqsb {
                            return Err(ConfigError::Invalid(format!(
                                "pqsb destination `{name}` needs the `[alpha] pqsb` runtime switch"
                            )));
                        }
                        let path = destination.lock_index.as_ref().ok_or_else(|| {
                            ConfigError::Invalid(format!(
                                "pqsb destination `{name}` needs lock_index pointing at a public lock file"
                            ))
                        })?;
                        if path.is_absolute() {
                            let index = PqsbLockIndex::load(path).map_err(|err| {
                                ConfigError::Invalid(format!("pqsb destination `{name}`: {err}"))
                            })?;
                            index.validate(self.network).map_err(|err| {
                                ConfigError::Invalid(format!("pqsb destination `{name}`: {err}"))
                            })?;
                        }
                    }
                },
            }
        }
        if tills > 1 {
            return Err(invalid("only one till destination is supported"));
        }
        if !self.destinations.is_empty() && self.onchain.is_none() {
            return Err(invalid("named destinations need an [onchain] door"));
        }
        Ok(())
    }

    fn resolve_relative_paths(&mut self, base: &Path) {
        let fix = |path: &mut PathBuf| {
            if path.is_relative() {
                *path = base.join(&*path);
            }
        };
        fix(&mut self.quay.ledger);
        fix(&mut self.mint.data_dir);
        match &mut self.node.auth {
            RpcAuth::Cookie { path } => fix(path),
            RpcAuth::UserPass { password_file, .. } => fix(password_file),
        }
        if let SignatoryConfig::Embedded { mnemonic_file } = &mut self.signatory {
            fix(mnemonic_file);
        }
        if let SignatoryConfig::Remote {
            tls_dir: Some(dir), ..
        } = &mut self.signatory
        {
            fix(dir);
        }
        if let LightningConfig::Ldk {
            storage_dir,
            mnemonic_file,
            ..
        } = &mut self.lightning
        {
            fix(storage_dir);
            fix(mnemonic_file);
        }
        if let Some(OnchainConfig::Bdk {
            storage_dir,
            mnemonic_file,
            ..
        }) = &mut self.onchain
        {
            fix(storage_dir);
            fix(mnemonic_file);
        }
        if let Some(tool) = &mut self.alpha.pqsb_tool {
            fix(tool);
        }
        for destination in self.destinations.values_mut() {
            if let Some(path) = &mut destination.lock_index {
                fix(path);
            }
        }
    }

    /// After relative `lock_index` paths are resolved, load and check each
    /// public inventory. `validate` skips relative paths so a config file can
    /// parse before its directory is known.
    fn validate_pqsb_indexes(&self) -> Result<(), ConfigError> {
        for (name, destination) in &self.destinations {
            if destination.role != DestinationRole::Vault || destination.kind != VaultKind::Pqsb {
                continue;
            }
            let path = destination.lock_index.as_ref().ok_or_else(|| {
                ConfigError::Invalid(format!(
                    "pqsb destination `{name}` needs lock_index pointing at a public lock file"
                ))
            })?;
            let index = PqsbLockIndex::load(path)
                .map_err(|err| ConfigError::Invalid(format!("pqsb destination `{name}`: {err}")))?;
            index
                .validate(self.network)
                .map_err(|err| ConfigError::Invalid(format!("pqsb destination `{name}`: {err}")))?;
        }
        Ok(())
    }

    pub fn desk(&self, name: &str) -> Option<&DeskConfig> {
        self.desks.iter().find(|desk| desk.name.as_str() == name)
    }

    pub fn till_destination(&self) -> Option<DestinationName> {
        self.destinations
            .iter()
            .find(|(_, destination)| destination.role == DestinationRole::Till)
            .and_then(|(name, _)| name.parse().ok())
    }

    pub fn vault_destinations(&self) -> Vec<(DestinationName, WatchedDescriptor, u32)> {
        self.destinations
            .iter()
            .filter(|(_, destination)| {
                destination.role == DestinationRole::Vault
                    && destination.kind == VaultKind::Descriptor
            })
            .filter_map(|(name, destination)| {
                let descriptor =
                    WatchedDescriptor::parse(destination.descriptor.as_deref()?, self.network)
                        .ok()?;
                Some((name.parse().ok()?, descriptor, destination.lookahead))
            })
            .collect()
    }

    /// Named PQSB vault destinations and their public lock inventories.
    pub fn pqsb_vault_destinations(
        &self,
    ) -> Result<Vec<(DestinationName, PqsbLockIndex)>, ConfigError> {
        let mut out = Vec::new();
        for (name, destination) in &self.destinations {
            if destination.role != DestinationRole::Vault || destination.kind != VaultKind::Pqsb {
                continue;
            }
            let path = destination.lock_index.as_ref().ok_or_else(|| {
                ConfigError::Invalid(format!("pqsb destination `{name}` needs lock_index"))
            })?;
            let index = PqsbLockIndex::load(path)?;
            out.push((name.parse()?, index));
        }
        Ok(out)
    }

    pub fn pqsb_destination_names(&self) -> Vec<DestinationName> {
        self.destinations
            .iter()
            .filter(|(_, destination)| {
                destination.role == DestinationRole::Vault && destination.kind == VaultKind::Pqsb
            })
            .filter_map(|(name, _)| name.parse().ok())
            .collect()
    }

    /// The mint's CDK database file, which the auditor opens read-only.
    pub fn mint_db_path(&self) -> PathBuf {
        self.mint.data_dir.join("cdk-mint.sqlite")
    }

    /// The mint's own records: operation bindings, halts, door journal.
    pub fn enclosure_db_path(&self) -> PathBuf {
        self.mint.data_dir.join("enclosure.sqlite")
    }
}

fn invalid(message: &str) -> ConfigError {
    ConfigError::Invalid(message.to_string())
}

/// Loopback, RFC 1918, and IPv6 unique-local addresses. Unspecified
/// addresses such as `0.0.0.0` are refused because they bind every
/// interface, including public ones.
pub fn is_private_bind(addr: &SocketAddr) -> bool {
    match addr.ip() {
        IpAddr::V4(ip) => ip.is_loopback() || ip.is_private(),
        IpAddr::V6(ip) => ip.is_loopback() || (ip.segments()[0] & 0xfe00) == 0xfc00,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const HASH_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const HASH_C: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

    fn base(network: &str, extra: &str) -> String {
        format!(
            r#"
network = "{network}"

[node]
rpc_url = "http://127.0.0.1:18443"
auth = {{ kind = "cookie", path = "data/.cookie" }}

[quay]
ledger = "ledger.json"
service_id = "quay-mintd"

[enclosure]
listen = "127.0.0.1:8085"
admin_listen = "127.0.0.1:8086"
admin_token_sha256 = "{HASH_A}"
auditor_token_sha256 = "{HASH_B}"

[[desks]]
name = "treasury"
token_sha256 = "{HASH_C}"
treasury = true

[mint]
data_dir = "data/mint"
units = ["sat"]

{extra}
"#
        )
    }

    const REGTEST_BACKENDS: &str = r#"
[signatory]
mode = "embedded"
mnemonic_file = "secrets/mint.mnemonic"

[lightning]
backend = "fake"
"#;

    #[test]
    fn regtest_lab_config_loads() {
        let config =
            MintdConfig::from_toml_str(&base("regtest", REGTEST_BACKENDS)).expect("config");
        assert_eq!(config.network, LabNetwork::Regtest);
        assert_eq!(config.mint.reserve_close_after_secs, 3_600);
        assert!(config.desk("treasury").is_some_and(|desk| desk.treasury));
    }

    #[test]
    fn mainnet_and_public_binds_are_refused() {
        let err =
            MintdConfig::from_toml_str(&base("mainnet", REGTEST_BACKENDS)).expect_err("mainnet");
        assert!(err.to_string().contains("mainnet"), "{err}");

        let public = base("regtest", REGTEST_BACKENDS).replace("127.0.0.1:8085", "0.0.0.0:8085");
        let err = MintdConfig::from_toml_str(&public).expect_err("public bind");
        assert!(err.to_string().contains("loopback or private"), "{err}");
        let public = base("regtest", REGTEST_BACKENDS).replace("127.0.0.1:8086", "8.8.8.8:8086");
        assert!(MintdConfig::from_toml_str(&public).is_err());
    }

    #[test]
    fn signet_refuses_regtest_only_pieces() {
        let err =
            MintdConfig::from_toml_str(&base("signet", REGTEST_BACKENDS)).expect_err("signet");
        assert!(err.to_string().contains("regtest-only"), "{err}");

        let remote_but_fake = r#"
[signatory]
mode = "remote"
host = "10.0.0.5"
port = 15060

[lightning]
backend = "fake"
"#;
        let err =
            MintdConfig::from_toml_str(&base("signet", remote_but_fake)).expect_err("fake ln");
        assert!(err.to_string().contains("fake Lightning"), "{err}");
    }

    #[test]
    fn inline_secrets_and_reserved_units_are_refused() {
        let inline = r#"
[signatory]
mode = "embedded"
mnemonic = "abandon abandon abandon"

[lightning]
backend = "fake"
"#;
        assert!(MintdConfig::from_toml_str(&base("regtest", inline)).is_err());

        let usd = base("regtest", REGTEST_BACKENDS)
            .replace("units = [\"sat\"]", "units = [\"sat\", \"usd\"]");
        let err = MintdConfig::from_toml_str(&usd).expect_err("usd");
        assert!(err.to_string().contains("Stable Channels"), "{err}");
    }

    #[test]
    fn destinations_need_the_right_shape() {
        let vault_without_descriptor = format!(
            "{REGTEST_BACKENDS}\n[onchain]\nbackend = \"fake\"\n\n[destinations.vault-reserve]\nrole = \"vault\"\n"
        );
        let err = MintdConfig::from_toml_str(&base("regtest", &vault_without_descriptor))
            .expect_err("descriptor");
        assert!(err.to_string().contains("needs a descriptor"), "{err}");

        let raw_address = format!(
            "{REGTEST_BACKENDS}\n[onchain]\nbackend = \"fake\"\n\n[destinations.bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080]\nrole = \"till\"\n"
        );
        assert!(MintdConfig::from_toml_str(&base("regtest", &raw_address)).is_err());
    }

    #[test]
    fn pqsb_vaults_need_the_alpha_switch_and_a_lock_index() {
        let without_alpha = format!(
            "{REGTEST_BACKENDS}\n[onchain]\nbackend = \"fake\"\n\n[destinations.vault-pqsb]\nrole = \"vault\"\nkind = \"pqsb\"\nlock_index = \"locks.json\"\n"
        );
        let err = MintdConfig::from_toml_str(&base("regtest", &without_alpha)).expect_err("alpha");
        assert!(err.to_string().contains("[alpha] pqsb"), "{err}");

        let with_alpha = format!(
            "{REGTEST_BACKENDS}\n[onchain]\nbackend = \"fake\"\n\n[alpha]\npqsb = true\n\n[destinations.vault-pqsb]\nrole = \"vault\"\nkind = \"pqsb\"\n"
        );
        let err = MintdConfig::from_toml_str(&base("regtest", &with_alpha)).expect_err("index");
        assert!(err.to_string().contains("lock_index"), "{err}");

        let dir = std::env::temp_dir().join(format!(
            "quay-pqsb-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("dir");
        let lock = crate::pqsb::lock_from_hash(
            [0xab; 32],
            crate::pqsb::DEFAULT_LEVEL,
            LabNetwork::Regtest,
        )
        .expect("lock");
        let index = crate::pqsb::PqsbLockIndex {
            layout: crate::pqsb::PqsbLayout::SegwitP2wshPins,
            level: crate::pqsb::DEFAULT_LEVEL,
            locks: vec![lock],
        };
        let path = dir.join("locks.json");
        std::fs::write(&path, serde_json::to_string(&index).expect("json")).expect("write");
        let ok = format!(
            "{REGTEST_BACKENDS}\n[onchain]\nbackend = \"fake\"\n\n[alpha]\npqsb = true\n\n[destinations.vault-pqsb]\nrole = \"vault\"\nkind = \"pqsb\"\nlock_index = \"{}\"\n",
            path.display()
        );
        let config = MintdConfig::from_toml_str(&base("regtest", &ok)).expect("pqsb dest");
        assert_eq!(config.pqsb_destination_names().len(), 1);
        assert!(config.vault_destinations().is_empty());
        let loaded = config.pqsb_vault_destinations().expect("load");
        assert_eq!(loaded[0].0.as_str(), "vault-pqsb");
        assert_eq!(loaded[0].1.level, 80);

        let config_path = dir.join("mint.toml");
        std::fs::write(
            &config_path,
            base(
                "regtest",
                &format!(
                    "{REGTEST_BACKENDS}\n[onchain]\nbackend = \"fake\"\n\n[alpha]\npqsb = true\n\n[destinations.vault-pqsb]\nrole = \"vault\"\nkind = \"pqsb\"\nlock_index = \"locks.json\"\n"
                ),
            ),
        )
        .expect("config file");
        let from_file = MintdConfig::load(&config_path).expect("relative lock_index");
        assert_eq!(from_file.pqsb_destination_names()[0].as_str(), "vault-pqsb");
    }

    #[test]
    fn private_bind_rules() {
        for ok in [
            "127.0.0.1:1",
            "10.1.2.3:1",
            "192.168.1.1:1",
            "172.16.0.1:1",
            "[::1]:1",
            "[fd00::1]:1",
        ] {
            assert!(is_private_bind(&ok.parse().expect("addr")), "{ok}");
        }
        for bad in ["0.0.0.0:1", "8.8.8.8:1", "[::]:1", "[2001:db8::1]:1"] {
            assert!(!is_private_bind(&bad.parse().expect("addr")), "{bad}");
        }
    }
}
