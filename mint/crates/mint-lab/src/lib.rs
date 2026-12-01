//! Lab harness for the enclosed mint. Regtest only: it holds software keys
//! for the mint signer, the desks, and the vault.

pub mod core_bank;
pub mod desk;
pub mod lab;

pub use core_bank::{CoreBank, CoreTotals, OperationKind, OperationState};
pub use desk::{Desk, DeskTransport, MeltResult};
pub use lab::{Lab, LabOptions};
