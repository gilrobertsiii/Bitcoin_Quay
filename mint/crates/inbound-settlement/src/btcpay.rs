use serde::Deserialize;

use crate::{Bolt11Invoice, InboundSettlement, SettlementError};

#[derive(Debug, Clone, Deserialize)]
pub struct BtcpayInvoice {
    pub id: String,
    pub amount: String,
    pub metadata: BtcpayMetadata,
    #[serde(rename = "checkoutLink", default)]
    pub checkout_link: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BtcpayMetadata {
    #[serde(rename = "orderId")]
    pub order_id: String,
}

pub struct BtcpayAdapter {
    store_id: String,
}

impl BtcpayAdapter {
    pub fn new(store_id: impl Into<String>) -> Self {
        Self {
            store_id: store_id.into(),
        }
    }

    pub fn parse_greenfield_invoice(json: &str) -> Result<BtcpayInvoice, SettlementError> {
        serde_json::from_str(json).map_err(|err| SettlementError::Invalid(err.to_string()))
    }

    pub fn invoice_from_greenfield(
        &self,
        operation_id: &str,
        amount_sat: u64,
        json: &str,
    ) -> Result<Bolt11Invoice, SettlementError> {
        let parsed = Self::parse_greenfield_invoice(json)?;
        if parsed.metadata.order_id != operation_id {
            return Err(SettlementError::Invalid(
                "metadata.orderId must match operation id".into(),
            ));
        }
        if parsed.amount == "0" || parsed.status == "PaidPartial" {
            return Err(SettlementError::Invalid(
                "TopUp / zero / partial settlements cannot credit the rail".into(),
            ));
        }
        let expected = format!("{amount_sat}");
        if parsed.amount != expected {
            return Err(SettlementError::Invalid(format!(
                "amount mismatch: expected {expected}, got {}",
                parsed.amount
            )));
        }
        Ok(Bolt11Invoice {
            operation_id: operation_id.to_string(),
            bolt11: parsed.checkout_link.unwrap_or_else(|| "lnbc-lab".into()),
            payment_hash_hex: format!("btcpay-{}", parsed.id),
        })
    }
}

impl InboundSettlement for BtcpayAdapter {
    fn create_invoice(
        &self,
        _operation_id: &str,
        _amount_sat: u64,
    ) -> Result<Bolt11Invoice, SettlementError> {
        Err(SettlementError::Invalid(format!(
            "btcpay adapter needs Greenfield JSON for store {}",
            self.store_id
        )))
    }

    fn wait_paid(&self, _payment_hash_hex: &str) -> Result<(), SettlementError> {
        Ok(())
    }
}
