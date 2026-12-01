use thiserror::Error;

#[derive(Debug, Error)]
pub enum VaultError {
    #[error(transparent)]
    Descriptor(#[from] mint_core::DescriptorError),
    #[error(transparent)]
    Chain(#[from] mint_core::ChainError),
    #[error("vault policy is invalid: {0}")]
    Policy(String),
    #[error("vault holds {available} sats; this spend needs {needed}")]
    InsufficientFunds { available: u64, needed: u64 },
    #[error("PSBT: {0}")]
    Psbt(String),
    #[error("signing: {0}")]
    Signing(String),
    #[error("software keys are regtest-only; use an external signer on signet")]
    SoftwareKeyRefused,
}

#[derive(Debug, Error)]
pub enum GateError {
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Ledger(#[from] mint_core::LedgerStoreError),
    #[error(transparent)]
    Chain(#[from] mint_core::ChainError),
    #[error("`{0}` is not an approved vault rebalance")]
    NotApproved(String),
    #[error("no vault answers to connector `{0}`")]
    UnknownVault(String),
    #[error("the till address for `{intent}` could not be resolved: {reason}")]
    Till { intent: String, reason: String },
    #[error("refused: {0}")]
    Refused(String),
    #[error("co-signer: {0}")]
    CoSigner(String),
    #[error("`{0}` already has a co-signed spend waiting")]
    AlreadyPending(String),
    #[error("no pending spend for `{0}`")]
    NoPending(String),
    #[error("pending store: {0}")]
    Store(String),
}
