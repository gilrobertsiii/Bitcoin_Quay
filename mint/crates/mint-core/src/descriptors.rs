use std::fmt;
use std::str::FromStr;

use bitcoin::secp256k1::Secp256k1;
use bitcoin::{Address, ScriptBuf};
use miniscript::descriptor::{DefiniteDescriptorKey, Descriptor, DescriptorPublicKey};

use crate::error::DescriptorError;
use crate::network::LabNetwork;

/// A public output descriptor the mint, the gate, or the auditor watches.
/// Private keys are refused: watching never needs them.
#[derive(Clone)]
pub struct WatchedDescriptor {
    descriptor: Descriptor<DescriptorPublicKey>,
    network: LabNetwork,
}

impl fmt::Debug for WatchedDescriptor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WatchedDescriptor")
            .field("descriptor", &self.descriptor.to_string())
            .field("network", &self.network)
            .finish()
    }
}

impl WatchedDescriptor {
    pub fn parse(text: &str, network: LabNetwork) -> Result<Self, DescriptorError> {
        let secp = Secp256k1::signing_only();
        let (descriptor, keymap) =
            Descriptor::<DescriptorPublicKey>::parse_descriptor(&secp, text.trim())
                .map_err(|err| DescriptorError::Parse(err.to_string()))?;
        if !keymap.is_empty() {
            return Err(DescriptorError::PrivateKey);
        }
        if descriptor.is_multipath() {
            return Err(DescriptorError::Parse(
                "multipath descriptors are not accepted; give the receive and change descriptors separately".to_string(),
            ));
        }
        descriptor
            .sanity_check()
            .map_err(|err| DescriptorError::Parse(err.to_string()))?;
        Ok(Self {
            descriptor,
            network,
        })
    }

    pub fn from_descriptor(
        descriptor: Descriptor<DescriptorPublicKey>,
        network: LabNetwork,
    ) -> Result<Self, DescriptorError> {
        Self::parse(&descriptor.to_string(), network)
    }

    pub fn descriptor(&self) -> &Descriptor<DescriptorPublicKey> {
        &self.descriptor
    }

    pub fn network(&self) -> LabNetwork {
        self.network
    }

    pub fn is_ranged(&self) -> bool {
        self.descriptor.has_wildcard()
    }

    pub fn derive(&self, index: u32) -> Result<Descriptor<DefiniteDescriptorKey>, DescriptorError> {
        self.descriptor
            .at_derivation_index(index)
            .map_err(|err| DescriptorError::Derive {
                index,
                reason: err.to_string(),
            })
    }

    pub fn script_pubkey(&self, index: u32) -> Result<ScriptBuf, DescriptorError> {
        Ok(self.derive(index)?.script_pubkey())
    }

    pub fn address(&self, index: u32) -> Result<Address, DescriptorError> {
        self.derive(index)?
            .address(self.network.bitcoin())
            .map_err(|err| DescriptorError::Derive {
                index,
                reason: err.to_string(),
            })
    }

    /// The scripts for indexes `0..count`, or the one script of a
    /// non-ranged descriptor.
    pub fn scripts(&self, count: u32) -> Result<Vec<(u32, ScriptBuf)>, DescriptorError> {
        let count = if self.is_ranged() { count.max(1) } else { 1 };
        (0..count)
            .map(|index| Ok((index, self.script_pubkey(index)?)))
            .collect()
    }

    /// The index whose script is `script`, searched within `0..count`.
    pub fn index_of(&self, script: &ScriptBuf, count: u32) -> Option<u32> {
        self.scripts(count)
            .ok()?
            .into_iter()
            .find(|(_, candidate)| candidate == script)
            .map(|(index, _)| index)
    }
}

impl fmt::Display for WatchedDescriptor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.descriptor)
    }
}

impl FromStr for WatchedDescriptor {
    type Err = DescriptorError;

    /// Parses as a regtest descriptor. Use [`WatchedDescriptor::parse`] to
    /// pick the network.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value, LabNetwork::Regtest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitcoin::bip32::{Xpriv, Xpub};

    #[test]
    fn derives_addresses_and_refuses_private_keys() {
        let secp = Secp256k1::new();
        let xprv = Xpriv::new_master(bitcoin::Network::Regtest, &[7u8; 32]).expect("xprv");
        let xpub = Xpub::from_priv(&secp, &xprv);
        let desc = WatchedDescriptor::parse(&format!("wpkh({xpub}/0/*)"), LabNetwork::Regtest)
            .expect("descriptor");
        assert!(desc.is_ranged());
        let first = desc.address(0).expect("address");
        assert!(first.to_string().starts_with("bcrt1"));
        let script = desc.script_pubkey(3).expect("script");
        assert_eq!(desc.index_of(&script, 10), Some(3));

        assert!(matches!(
            WatchedDescriptor::parse(&format!("wpkh({xprv}/0/*)"), LabNetwork::Regtest),
            Err(DescriptorError::PrivateKey)
        ));
        assert!(WatchedDescriptor::parse("wpkh(nope)", LabNetwork::Regtest).is_err());
    }
}
