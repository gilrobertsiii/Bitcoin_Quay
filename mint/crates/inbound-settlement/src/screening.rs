use bitcoin::OutPoint;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreeningDecision {
    pub vendor_decision_id: String,
    pub allowed: bool,
}

/// Requires a sanctions-vendor decision id before crediting on-chain inbound.
#[derive(Debug, Default)]
pub struct UtxoVetoGate;

impl UtxoVetoGate {
    pub fn allow_credit(
        &self,
        paying_vins: &[OutPoint],
        vendor_decision_id: Option<&str>,
    ) -> Result<ScreeningDecision, String> {
        if paying_vins.is_empty() {
            return Err("no paying vins to screen".into());
        }
        let Some(id) = vendor_decision_id
            .map(str::trim)
            .filter(|id| !id.is_empty())
        else {
            return Err("sanctions-vendor vendor_decision_id required before credit".into());
        };
        Ok(ScreeningDecision {
            vendor_decision_id: id.to_string(),
            // Lab stub: record the id but refuse credit until a sanctions vendor
            // integration clears the UTXO set.
            allowed: false,
        })
    }
}
