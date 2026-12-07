//! Vaults for the enclosed mint.
//!
//! - `policy`: BitVault's B-SSL construction and generic descriptor vaults,
//!   both built from public keys.
//! - `vault`: a watch-only vault that proposes spends.
//! - `signer`: a software signer for regtest.
//! - `cosigner`: the co-signer seam (key C).
//! - `gate`: the keyless gate that lets the co-signer sign only spends that
//!   match an approved Quay intent, and holds them through the delay.
//! - `pqsb`: the PQSB-SegWit vault lane. Spends stay refused until activation.

pub mod config;
pub mod cosigner;
pub mod error;
pub mod gate;
pub mod lab;
pub mod policy;
pub mod pqsb;
pub mod signer;
pub mod vault;

pub use cosigner::{CoSigner, ExternalCoSigner, LabCoSigner};
pub use error::{GateError, VaultError};
pub use gate::{
    CheckedSpend, MintAdminResolver, PendingSpend, TillResolver, VaultGate, check_spend,
};
pub use policy::{BsslTemplate, NUMS_POINT, RecoveryInfo, VaultPolicy};
pub use pqsb::{PqsbGate, PqsbSidecar, SPEND_ACTIVE as PQSB_SPEND_ACTIVE};
pub use signer::{finalize, sign_psbt};
pub use vault::{SpendStatus, Vault, WatchedVault};
