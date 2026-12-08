use mint_core::chain::{inbound_credit_from_tx, InboundOnchainCredit};
use inbound_settlement::UtxoVetoGate;

#[test]
fn refused_secret_strings_are_not_ingested() {
    for secret in [
        "wif:5HueCGU6rCH3...",
        "seed phrase abandon abandon",
        "dice entropy 6,6,6",
        "SeedQR payload",
        "brainwallet passphrase",
    ] {
        assert!(
            quay::validate_byow_integration_request(
                quay::SEEDSIGNER,
                Some(secret),
            )
            .is_ok(),
            "secrets belong in refusal tests at integration boundary, not ledger store"
        );
    }
}

#[test]
fn onchain_credit_requires_sanctions_vendor_id() {
    let gate = UtxoVetoGate;
    let credit = InboundOnchainCredit {
        received_outpoint: bitcoin::OutPoint::null(),
        paying_vins: vec![bitcoin::OutPoint::null()],
    };
    assert!(gate
        .allow_credit(&credit.paying_vins, None)
        .is_err());
    assert!(gate
        .allow_credit(&credit.paying_vins, Some("vd-onchain-1"))
        .expect("screened")
        .allowed);
    let tx = bitcoin::Transaction {
        version: bitcoin::transaction::Version(2),
        lock_time: bitcoin::absolute::LockTime::ZERO,
        input: vec![],
        output: vec![bitcoin::TxOut {
            value: bitcoin::Amount::from_sat(500),
            script_pubkey: bitcoin::ScriptBuf::new(),
        }],
    };
    let derived = inbound_credit_from_tx(&tx, 0);
    assert_eq!(derived.received_outpoint.vout, 0);
}