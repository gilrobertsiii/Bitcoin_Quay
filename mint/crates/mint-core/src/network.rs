use std::fmt::{self, Display};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::NetworkError;

/// The networks the enclosed mint runs on. There is no mainnet variant, so
/// no code path in `mint/` can be handed one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum LabNetwork {
    Regtest,
    Signet,
}

impl LabNetwork {
    pub fn bitcoin(self) -> bitcoin::Network {
        match self {
            LabNetwork::Regtest => bitcoin::Network::Regtest,
            LabNetwork::Signet => bitcoin::Network::Signet,
        }
    }

    /// The `chain` value Core-compatible `getblockchaininfo` reports.
    pub fn chain_name(self) -> &'static str {
        match self {
            LabNetwork::Regtest => "regtest",
            LabNetwork::Signet => "signet",
        }
    }

    /// Checks the chain a node reports before the mint uses it.
    pub fn check_node_chain(self, reported: &str) -> Result<(), NetworkError> {
        let reported = reported.trim().to_ascii_lowercase();
        if is_mainnet_name(&reported) {
            return Err(NetworkError::MainnetRefused);
        }
        if reported != self.chain_name() {
            return Err(NetworkError::ChainMismatch {
                expected: self.chain_name(),
                reported,
            });
        }
        Ok(())
    }

    /// Software keys, the embedded signatory, and fake payment backends are
    /// regtest-only. Signet uses external signers and a remote signatory.
    pub fn allows_software_keys(self) -> bool {
        matches!(self, LabNetwork::Regtest)
    }
}

fn is_mainnet_name(name: &str) -> bool {
    matches!(name, "main" | "mainnet" | "bitcoin")
}

impl FromStr for LabNetwork {
    type Err = NetworkError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let name = value.trim().to_ascii_lowercase();
        match name.as_str() {
            "regtest" => Ok(LabNetwork::Regtest),
            "signet" => Ok(LabNetwork::Signet),
            other if is_mainnet_name(other) => Err(NetworkError::MainnetRefused),
            other => Err(NetworkError::Unsupported(other.to_string())),
        }
    }
}

impl TryFrom<String> for LabNetwork {
    type Error = NetworkError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<LabNetwork> for String {
    fn from(value: LabNetwork) -> Self {
        value.chain_name().to_string()
    }
}

impl Display for LabNetwork {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.chain_name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mainnet_is_refused_by_every_name() {
        for name in ["mainnet", "MAIN", "bitcoin", " Mainnet "] {
            assert!(matches!(
                name.parse::<LabNetwork>(),
                Err(NetworkError::MainnetRefused)
            ));
        }
        assert!(matches!(
            "testnet4".parse::<LabNetwork>(),
            Err(NetworkError::Unsupported(_))
        ));
        assert_eq!(
            "regtest".parse::<LabNetwork>().ok(),
            Some(LabNetwork::Regtest)
        );
        assert_eq!(
            "signet".parse::<LabNetwork>().ok(),
            Some(LabNetwork::Signet)
        );
    }

    #[test]
    fn node_chain_must_match_and_never_be_main() {
        let net = LabNetwork::Regtest;
        assert!(net.check_node_chain("regtest").is_ok());
        assert!(matches!(
            net.check_node_chain("main"),
            Err(NetworkError::MainnetRefused)
        ));
        assert!(matches!(
            net.check_node_chain("signet"),
            Err(NetworkError::ChainMismatch { .. })
        ));
    }

    #[test]
    fn serde_refuses_mainnet() {
        #[derive(Deserialize)]
        struct Doc {
            #[allow(dead_code)]
            network: LabNetwork,
        }
        assert!(toml::from_str::<Doc>("network = \"mainnet\"").is_err());
        assert!(toml::from_str::<Doc>("network = \"signet\"").is_ok());
    }
}
