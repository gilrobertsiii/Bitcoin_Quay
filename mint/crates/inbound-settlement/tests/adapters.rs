use bitcoin::{OutPoint, TxIn, TxOut, Witness};
use inbound_settlement::{
    BtcpayAdapter, ChannelFundingDecision, ChannelGate, ClnAdapter, LndAdapter, UtxoVetoGate,
    paying_input_outpoints,
};

#[test]
fn btcpay_greenfield_requires_order_id_and_full_amount() {
    let adapter = BtcpayAdapter::new("lab-store");
    let ok = r#"{
        "id": "inv-1",
        "amount": "5000",
        "metadata": { "orderId": "op-88" },
        "checkoutLink": "lnbc5000n1...",
        "status": "New"
    }"#;
    let invoice = adapter
        .invoice_from_greenfield("op-88", 5_000, ok)
        .expect("invoice");
    assert_eq!(invoice.operation_id, "op-88");

    let partial = r#"{
        "id": "inv-2",
        "amount": "5000",
        "metadata": { "orderId": "op-88" },
        "status": "PaidPartial"
    }"#;
    assert!(
        adapter
            .invoice_from_greenfield("op-88", 5_000, partial)
            .is_err()
    );
}

#[test]
fn lnd_and_cln_map_operation_ids() {
    let lnd = LndAdapter::from_add_invoice(
        "op-lnd",
        1_000,
        r#"{"r_hash":"abc","payment_request":"lnbc..."}"#,
    )
    .expect("lnd");
    assert_eq!(lnd.payment_hash_hex, "abc");

    let cln = ClnAdapter::from_invoice_rpc(
        "op-cln",
        r#"{"label":"op-cln","bolt11":"lnbc2...","payment_hash":"def"}"#,
    )
    .expect("cln");
    assert_eq!(cln.bolt11, "lnbc2...");
}

#[test]
fn paying_vins_and_utxo_veto_require_vendor_id() {
    let tx = bitcoin::Transaction {
        version: bitcoin::transaction::Version(2),
        lock_time: bitcoin::absolute::LockTime::ZERO,
        input: vec![TxIn {
            previous_output: OutPoint::null(),
            script_sig: bitcoin::ScriptBuf::new(),
            sequence: bitcoin::Sequence::MAX,
            witness: Witness::new(),
        }],
        output: vec![TxOut {
            value: bitcoin::Amount::from_sat(1_000),
            script_pubkey: bitcoin::ScriptBuf::new(),
        }],
    };
    let vins = paying_input_outpoints(&tx);
    assert_eq!(vins.len(), 1);
    let gate = UtxoVetoGate;
    assert!(gate.allow_credit(&vins, None).is_err());
    assert!(
        !gate
            .allow_credit(&vins, Some("vd-sanctions-1"))
            .expect("ok")
            .allowed
    );
}

#[test]
fn channel_gate_force_close_after_funding() {
    let gate = ChannelGate;
    let vins = vec![OutPoint::null()];
    let decision = gate.evaluate_funding(10_000, &vins, Some("vd-aml"), false);
    assert!(matches!(
        decision,
        ChannelFundingDecision::ForceClose { .. }
    ));
    assert!(matches!(
        gate.evaluate_funding(10_000, &vins, None, true),
        ChannelFundingDecision::Reject { .. }
    ));
    assert!(matches!(
        gate.evaluate_funding(10_000, &vins, None, false),
        ChannelFundingDecision::Reject { .. }
    ));
}
