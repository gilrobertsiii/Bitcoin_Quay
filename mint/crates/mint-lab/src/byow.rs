use std::str::FromStr;

use lightning_invoice::Bolt11Invoice;
use mint_core::OperationId;

use crate::lab::LabResult;

/// Parsed BOLT11 `payment_hash` (hex), without calling NWC or external Lightning APIs.
pub fn bolt11_payment_hash(invoice: &str) -> LabResult<String> {
    let parsed = Bolt11Invoice::from_str(invoice.trim())
        .map_err(|error| format!("bolt11 payment hash: {error}"))?;
    let hash = parsed.payment_hash();
    Ok(hash.to_string())
}

pub fn format_byow_inbound_detail(
    source_wallet: &str,
    quote_id: &str,
    payment_hash: &str,
) -> String {
    format!("source={source_wallet} quote={quote_id} payment_hash={payment_hash}")
}

pub fn refuse_non_byo_source(source_wallet: &str) -> LabResult<()> {
    if quay::is_settlement_plugin_connector(source_wallet) {
        return Err(format!(
            "settlement connector `{source_wallet}` cannot be recorded as the member BYO source"
        ));
    }
    if !quay::is_byo_wallet_connector(source_wallet) {
        return Err(format!(
            "`{source_wallet}` is not a bring-your-own wallet connector id"
        ));
    }
    Ok(())
}

pub fn operation_ref(operation: &OperationId) -> String {
    operation.as_str().to_string()
}
