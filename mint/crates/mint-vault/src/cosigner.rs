use async_trait::async_trait;
use base64::Engine;
use bitcoin::Psbt;
use bitcoin::bip32::Xpriv;
use mint_core::LabNetwork;
use serde_json::{Value, json};

use crate::error::{GateError, VaultError};
use crate::signer::sign_psbt;

/// The key on the co-signer side of a vault (BitVault's key C). The gate
/// decides whether a spend may be signed; a co-signer only signs.
#[async_trait]
pub trait CoSigner: Send + Sync {
    fn describe(&self) -> String;
    async fn sign(&self, psbt: Psbt) -> Result<Psbt, GateError>;
}

/// Holds key C in memory. Regtest only.
pub struct LabCoSigner {
    master: Xpriv,
}

impl LabCoSigner {
    pub fn new(master: Xpriv, network: LabNetwork) -> Result<Self, VaultError> {
        if !network.allows_software_keys() {
            return Err(VaultError::SoftwareKeyRefused);
        }
        Ok(Self { master })
    }

    pub fn from_file(path: &std::path::Path, network: LabNetwork) -> Result<Self, VaultError> {
        let text = std::fs::read_to_string(path)
            .map_err(|err| VaultError::Signing(format!("{}: {err}", path.display())))?;
        let master: Xpriv = text
            .trim()
            .parse()
            .map_err(|err: bitcoin::bip32::Error| VaultError::Signing(err.to_string()))?;
        Self::new(master, network)
    }
}

#[async_trait]
impl CoSigner for LabCoSigner {
    fn describe(&self) -> String {
        "lab co-signer (regtest software key)".to_string()
    }

    async fn sign(&self, mut psbt: Psbt) -> Result<Psbt, GateError> {
        let signed = sign_psbt(&mut psbt, &self.master)?;
        if signed == 0 {
            return Err(GateError::CoSigner(
                "the co-signer key is not part of this spend".to_string(),
            ));
        }
        Ok(psbt)
    }
}

/// A co-signer behind HTTP, such as an HSM-backed signer or BitVault's
/// self-hosted convenience service once it publishes an API. It receives
/// only PSBTs the gate already approved.
pub struct ExternalCoSigner {
    url: String,
    client: reqwest::Client,
}

impl ExternalCoSigner {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl CoSigner for ExternalCoSigner {
    fn describe(&self) -> String {
        format!("external co-signer at {}", self.url)
    }

    async fn sign(&self, psbt: Psbt) -> Result<Psbt, GateError> {
        let encoded = base64::engine::general_purpose::STANDARD.encode(psbt.serialize());
        let reply: Value = self
            .client
            .post(&self.url)
            .json(&json!({ "psbt": encoded }))
            .send()
            .await
            .map_err(|err| GateError::CoSigner(err.to_string()))?
            .json()
            .await
            .map_err(|err| GateError::CoSigner(err.to_string()))?;
        let signed = reply
            .get("psbt")
            .and_then(Value::as_str)
            .ok_or_else(|| GateError::CoSigner("reply has no psbt".to_string()))?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(signed)
            .map_err(|err| GateError::CoSigner(err.to_string()))?;
        Psbt::deserialize(&bytes).map_err(|err| GateError::CoSigner(err.to_string()))
    }
}
