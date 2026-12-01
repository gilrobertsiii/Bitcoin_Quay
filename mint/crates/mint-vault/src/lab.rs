use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;
use mint_core::LabNetwork;

use crate::error::VaultError;

/// A software key for regtest labs: the master key that signs, and the
/// public key expression a descriptor uses.
#[derive(Debug, Clone)]
pub struct LabKey {
    pub master: Xpriv,
    /// `[fingerprint/86'/1'/0']tpub…/0/*`
    pub expression: String,
}

/// Derives a lab key from seed bytes. Refused off regtest.
pub fn lab_key(seed: &[u8], network: LabNetwork) -> Result<LabKey, VaultError> {
    if !network.allows_software_keys() {
        return Err(VaultError::SoftwareKeyRefused);
    }
    let secp = Secp256k1::new();
    let master = Xpriv::new_master(network.bitcoin(), seed)
        .map_err(|err| VaultError::Signing(err.to_string()))?;
    let path: DerivationPath = "m/86'/1'/0'"
        .parse()
        .map_err(|err: bitcoin::bip32::Error| VaultError::Signing(err.to_string()))?;
    let account = master
        .derive_priv(&secp, &path)
        .map_err(|err| VaultError::Signing(err.to_string()))?;
    let xpub = Xpub::from_priv(&secp, &account);
    Ok(LabKey {
        expression: format!("[{}/86'/1'/0']{xpub}/0/*", master.fingerprint(&secp)),
        master,
    })
}
