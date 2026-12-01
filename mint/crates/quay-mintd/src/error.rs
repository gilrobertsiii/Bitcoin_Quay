use thiserror::Error;

#[derive(Debug, Error)]
pub enum MintdError {
    #[error(transparent)]
    Config(#[from] mint_core::ConfigError),
    #[error(transparent)]
    Network(#[from] mint_core::NetworkError),
    #[error(transparent)]
    Chain(#[from] mint_core::ChainError),
    #[error(transparent)]
    Ledger(#[from] mint_core::LedgerStoreError),
    #[error(transparent)]
    Alpha(#[from] mint_core::AlphaError),
    #[error(transparent)]
    Descriptor(#[from] mint_core::DescriptorError),
    #[error("CDK: {0}")]
    Cdk(String),
    #[error("enclosure database: {0}")]
    Store(#[from] rusqlite::Error),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("operation id `{0}` already has a quote; each core operation gets one quote")]
    OperationReused(String),
    #[error("{0}")]
    Invalid(String),
}

impl From<cdk::Error> for MintdError {
    fn from(value: cdk::Error) -> Self {
        MintdError::Cdk(value.to_string())
    }
}

impl From<cdk_common::database::Error> for MintdError {
    fn from(value: cdk_common::database::Error) -> Self {
        MintdError::Cdk(value.to_string())
    }
}
