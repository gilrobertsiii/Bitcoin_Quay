use bitcoin::bip32::Xpriv;
use bitcoin::hashes::Hash;
use bitcoin::secp256k1::{Message, Secp256k1};
use bitcoin::sighash::{EcdsaSighashType, Prevouts, SighashCache, TapSighashType};
use bitcoin::{Psbt, TxOut};
use miniscript::psbt::PsbtExt;

use crate::error::VaultError;

/// Signs every PSBT input this master key can sign, using the key origins
/// the descriptor put in the PSBT: Taproot script leaves and segwit v0
/// multisig alike. Returns how many signatures it added.
///
/// This holds a private key in process memory. Callers allow it only on
/// regtest; signet uses an external signer through a PSBT round trip.
pub fn sign_psbt(psbt: &mut Psbt, master: &Xpriv) -> Result<usize, VaultError> {
    let secp = Secp256k1::new();
    let fingerprint = master.fingerprint(&secp);
    let unsigned = psbt.unsigned_tx.clone();
    let prevouts: Vec<TxOut> = psbt
        .inputs
        .iter()
        .map(|input| {
            input
                .witness_utxo
                .clone()
                .ok_or_else(|| VaultError::Psbt("every input needs a witness_utxo".to_string()))
        })
        .collect::<Result<_, _>>()?;
    let mut cache = SighashCache::new(&unsigned);
    let mut signed = 0;

    for (index, input) in psbt.inputs.iter_mut().enumerate() {
        for (xonly, (leaves, (origin, path))) in input.tap_key_origins.clone() {
            if origin != fingerprint {
                continue;
            }
            let child = master
                .derive_priv(&secp, &path)
                .map_err(|err| VaultError::Signing(err.to_string()))?;
            let keypair = child.to_keypair(&secp);
            if keypair.x_only_public_key().0 != xonly {
                continue;
            }
            for leaf in leaves {
                let sighash = cache
                    .taproot_script_spend_signature_hash(
                        index,
                        &Prevouts::All(&prevouts),
                        leaf,
                        TapSighashType::Default,
                    )
                    .map_err(|err| VaultError::Signing(err.to_string()))?;
                let message = Message::from_digest(sighash.to_byte_array());
                let signature = secp.sign_schnorr_no_aux_rand(&message, &keypair);
                input.tap_script_sigs.insert(
                    (xonly, leaf),
                    bitcoin::taproot::Signature {
                        signature,
                        sighash_type: TapSighashType::Default,
                    },
                );
                signed += 1;
            }
        }

        for (pubkey, (origin, path)) in input.bip32_derivation.clone() {
            if origin != fingerprint {
                continue;
            }
            let child = master
                .derive_priv(&secp, &path)
                .map_err(|err| VaultError::Signing(err.to_string()))?;
            if child.private_key.public_key(&secp) != pubkey {
                continue;
            }
            let Some(script) = input.witness_script.clone() else {
                continue;
            };
            let value = prevouts[index].value;
            let sighash = cache
                .p2wsh_signature_hash(index, &script, value, EcdsaSighashType::All)
                .map_err(|err| VaultError::Signing(err.to_string()))?;
            let message = Message::from_digest(sighash.to_byte_array());
            let signature = secp.sign_ecdsa(&message, &child.private_key);
            input.partial_sigs.insert(
                bitcoin::PublicKey::new(pubkey),
                bitcoin::ecdsa::Signature {
                    signature,
                    sighash_type: EcdsaSighashType::All,
                },
            );
            signed += 1;
        }
    }
    Ok(signed)
}

/// Finalizes every input and extracts the transaction. Extraction runs the
/// miniscript interpreter, so a transaction that would fail script checks
/// never leaves this function.
pub fn finalize(mut psbt: Psbt) -> Result<bitcoin::Transaction, VaultError> {
    let secp = Secp256k1::verification_only();
    psbt.finalize_mut(&secp).map_err(|errors| {
        VaultError::Psbt(
            errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; "),
        )
    })?;
    psbt.extract(&secp)
        .map_err(|err| VaultError::Psbt(err.to_string()))
}
