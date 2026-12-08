//! Inbound settlement plugins: who issues the receive invoice. Credentials
//! live on the operator host; this crate never holds keys.

mod btcpay;
mod channel_gate;
mod cln;
mod lnd;
mod paying_vins;
mod screening;

pub use btcpay::{BtcpayAdapter, BtcpayInvoice};
pub use channel_gate::{ChannelFundingDecision, ChannelGate, ChannelScreenHit};
pub use cln::{ClnAdapter, ClnInvoice};
pub use lnd::{LndAdapter, LndInvoice};
pub use paying_vins::paying_input_outpoints;
pub use screening::{ScreeningDecision, UtxoVetoGate};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bolt11Invoice {
    pub operation_id: String,
    pub bolt11: String,
    pub payment_hash_hex: String,
}

/// Keyless settlement surface shared by BTCPay, LND, and CLN adapters.
pub trait InboundSettlement: Send + Sync {
    fn create_invoice(
        &self,
        operation_id: &str,
        amount_sat: u64,
    ) -> Result<Bolt11Invoice, SettlementError>;

    fn wait_paid(&self, payment_hash_hex: &str) -> Result<(), SettlementError>;

    /// Optional hook when the operator joins node keys to the sidecar.
    fn join_keys(&self) -> Result<(), SettlementError> {
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SettlementError {
    #[error("{0}")]
    Invalid(String),
    #[error("invoice not paid")]
    NotPaid,
    #[error("mainnet refused in lab")]
    MainnetRefused,
}
