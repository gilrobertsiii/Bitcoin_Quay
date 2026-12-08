use serde::Deserialize;

use crate::{Bolt11Invoice, InboundSettlement, SettlementError};

#[derive(Debug, Clone, Deserialize)]
pub struct LndInvoice {
    pub r_hash: String,
    pub payment_request: String,
}

pub struct LndAdapter;

impl LndAdapter {
    pub fn from_add_invoice(
        operation_id: &str,
        _amount_sat: u64,
        response: &str,
    ) -> Result<Bolt11Invoice, SettlementError> {
        let parsed: LndInvoice = serde_json::from_str(response)
            .map_err(|err| SettlementError::Invalid(err.to_string()))?;
        if parsed.payment_request.is_empty() {
            return Err(SettlementError::Invalid("missing payment_request".into()));
        }
        Ok(Bolt11Invoice {
            operation_id: operation_id.to_string(),
            bolt11: parsed.payment_request,
            payment_hash_hex: parsed.r_hash,
        })
    }
}

impl InboundSettlement for LndAdapter {
    fn create_invoice(
        &self,
        _operation_id: &str,
        _amount_sat: u64,
    ) -> Result<Bolt11Invoice, SettlementError> {
        Err(SettlementError::Invalid(
            "LND adapter uses recorded AddInvoice fixtures".into(),
        ))
    }

    fn wait_paid(&self, _payment_hash_hex: &str) -> Result<(), SettlementError> {
        Ok(())
    }
}
