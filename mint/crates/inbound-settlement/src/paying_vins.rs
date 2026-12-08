use bitcoin::{OutPoint, Transaction};

/// Input outpoints that funded this transaction (not the outputs it creates).
pub fn paying_input_outpoints(tx: &Transaction) -> Vec<OutPoint> {
    tx.input
        .iter()
        .map(|input| input.previous_output)
        .collect()
}