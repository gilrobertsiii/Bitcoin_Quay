//! Keyless building blocks shared by the enclosed mint, the vault gate, and
//! the auditor. Nothing in this crate holds or derives private keys.

pub mod alpha;
pub mod chain;
pub mod config;
pub mod controls;
pub mod descriptors;
pub mod door;
pub mod error;
pub mod ledger_store;
pub mod names;
pub mod network;
pub mod pqsb;
pub mod secrets;
pub mod tokens;

pub use alpha::{AlphaError, AlphaLock, AlphaLocks, AlphaStatus};
pub use chain::{
    ChainSource, MemoryChain, RpcAuth, RpcChain, ScriptWatcher, TxPresence, WatchedSpend,
    WatchedUtxo,
};
pub use config::{DestinationConfig, DestinationRole, MintdConfig, VaultKind};
pub use controls::{Admission, MintControl};
pub use descriptors::WatchedDescriptor;
pub use door::{Amount, Cursor, Direction, Door, DoorError, DoorEvent, DoorRef};
pub use error::{
    ChainError, ConfigError, DescriptorError, LedgerStoreError, NameError, NetworkError, PqsbError,
};
pub use ledger_store::LedgerStore;
pub use names::{DeskName, DestinationName, OperationId, Unit};
pub use network::LabNetwork;
pub use pqsb::{
    DEFAULT_LEVEL, PqsbLayout, PqsbLock, PqsbLockIndex, PqsbSpendCheck, check_pqsb_spend,
    lock_from_hash, pays_pqsb,
};
pub use secrets::{restrict_secret_path, write_secret_file};

/// The connector names the mint's doors answer to in a Quay profile.
pub mod connectors {
    pub const MINT: &str = "cdk-mint";
    pub const LIGHTNING: &str = "ldk-lightning";
    pub const ONCHAIN: &str = "bdk-onchain";
    pub const BITVAULT: &str = "bitvault-vault";
    pub const DESCRIPTOR_VAULT: &str = "descriptor-vault";
    pub const STABLE_CHANNELS: &str = "stable-channels-lsp";
    pub const PQSB: &str = quay::PQSB_VAULT;
}

/// Current UTC time as RFC 3339, for evidence timestamps.
pub fn now_rfc3339() -> String {
    let secs = unix_now();
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let (year, month, day) = civil_from_days(i64::try_from(days).unwrap_or(0));
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3_600,
        (rem % 3_600) / 60,
        rem % 60
    )
}

pub fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

/// Howard Hinnant's days-to-civil conversion.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (
        year,
        u32::try_from(m).unwrap_or(1),
        u32::try_from(d).unwrap_or(1),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn civil_dates() {
        assert_eq!(super::civil_from_days(0), (1970, 1, 1));
        assert_eq!(super::civil_from_days(20_788), (2026, 12, 1));
        assert!(super::now_rfc3339().ends_with('Z'));
    }
}
