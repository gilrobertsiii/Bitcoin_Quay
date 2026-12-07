use thiserror::Error;

#[derive(Debug, Error)]
pub enum NetworkError {
    #[error("mainnet is refused: the enclosed mint runs on regtest and signet only")]
    MainnetRefused,
    #[error("network `{0}` is not supported: use regtest or signet")]
    Unsupported(String),
    #[error("the node reports chain `{reported}`, but this mint is configured for `{expected}`")]
    ChainMismatch {
        expected: &'static str,
        reported: String,
    },
}

#[derive(Debug, Error)]
pub enum NameError {
    #[error("desk name `{0}` must be 1 to 32 lowercase letters, digits, or hyphens")]
    Desk(String),
    #[error("operation id `{0}` must be 1 to 64 letters, digits, `.`, `_`, `:`, or `-`")]
    Operation(String),
    #[error("destination `{0}` must be a kebab-case name of two or more words")]
    Destination(String),
    #[error("unit `{0}` must be 2 to 8 lowercase letters")]
    Unit(String),
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("config could not be read: {0}")]
    Io(#[from] std::io::Error),
    #[error("config could not be parsed: {0}")]
    Parse(String),
    #[error(transparent)]
    Network(#[from] NetworkError),
    #[error(transparent)]
    Name(#[from] NameError),
    #[error(transparent)]
    Pqsb(#[from] PqsbError),
    #[error("{0}")]
    Invalid(String),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PqsbError {
    #[error("pqsb lock index could not be read: {0}")]
    Io(String),
    #[error("pqsb lock index could not be parsed: {0}")]
    Parse(String),
    #[error("{0}")]
    Invalid(String),
    #[error("alpha feature `pqsb` is armed but not active in this release")]
    NotActive,
}

#[derive(Debug, Error)]
pub enum LedgerStoreError {
    #[error("Quay ledger at {path} could not be opened: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error(transparent)]
    Quay(#[from] quay::QuayError),
}

#[derive(Debug, Error)]
pub enum ChainError {
    #[error("node RPC failed: {0}")]
    Rpc(String),
    #[error("node returned data that could not be decoded: {0}")]
    Decode(String),
    #[error("transaction rejected: {0}")]
    Rejected(String),
    #[error(transparent)]
    Network(#[from] NetworkError),
}

#[derive(Debug, Error)]
pub enum DescriptorError {
    #[error("descriptor could not be parsed: {0}")]
    Parse(String),
    #[error("descriptor could not be derived at index {index}: {reason}")]
    Derive { index: u32, reason: String },
    #[error("descriptor contains private key material; mint config takes public descriptors only")]
    PrivateKey,
}
