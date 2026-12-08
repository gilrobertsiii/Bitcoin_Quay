use serde::Deserialize;

use crate::{Bolt11Invoice, InboundSettlement, SettlementError};

#[derive(Debug, Clone, Deserialize)]
pub struct ClnInvoice {
    pub label: String,
    pub bolt11: String,
    pub payment_hash: String,
}

pub struct ClnAdapter;

impl ClnAdapter {
    pub fn from_invoice_rpc(
        operation_id: &str,
        response: &str,
    ) -> Result<Bolt11Invoice, SettlementError> {
        let parsed: ClnInvoice = serde_json::from_str(response)
            .map_err(|err| SettlementError::Invalid(err.to_string()))?;
        if parsed.label != operation_id {
            return Err(SettlementError::Invalid(
                "CLN invoice label must equal operation id".into(),
            ));
        }
        Ok(Bolt11Invoice {
            operation_id: operation_id.to_string(),
            bolt11: parsed.bolt11,
            payment_hash_hex: parsed.payment_hash,
        })
    }
}

impl InboundSettlement for ClnAdapter {
    fn create_invoice(
        &self,
        _operation_id: &str,
        _amount_sat: u64,
    ) -> Result<Bolt11Invoice, SettlementError> {
        Err(SettlementError::Invalid(
            "CLN adapter uses recorded invoice RPC fixtures".into(),
        ))
    }

    fn wait_paid(&self, _payment_hash_hex: &str) -> Result<(), SettlementError> {
        Ok(())
    }
}
