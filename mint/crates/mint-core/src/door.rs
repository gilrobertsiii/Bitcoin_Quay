use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::names::{DestinationName, Unit};

/// An amount in the unit's minor denomination (sats for `sat`).
pub type Amount = u64;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Cursor(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Range {
    pub from: Cursor,
    pub limit: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    In,
    Out,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credit {
    pub cursor: Cursor,
    pub reference: String,
    pub amount: Amount,
    pub operation_id: Option<String>,
    pub at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoorEvent {
    pub cursor: Cursor,
    pub direction: Direction,
    pub reference: String,
    pub amount: Amount,
    pub fee: Amount,
    pub operation_id: Option<String>,
    pub destination: Option<DestinationName>,
    pub at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoorRef(pub String);

#[derive(Debug, Error)]
pub enum DoorError {
    #[error("door `{0}` is an alpha feature and is not active")]
    AlphaDisabled(&'static str),
    #[error("door `{door}` does not support {operation}")]
    Unsupported {
        door: String,
        operation: &'static str,
    },
    #[error("destination `{0}` is not a named destination for this door")]
    UnknownDestination(String),
    #[error("intent `{0}` is not an approved treasury move for this door")]
    NotApproved(String),
    #[error("door backend failed: {0}")]
    Backend(String),
}

/// A rail the till holds value on: Lightning, on-chain, and later others.
///
/// A door only sees what crossed it: credits that arrived, events in both
/// directions, and its balance. Treasury moves leave only toward a named
/// destination and only under an approved Quay intent. Member-initiated
/// payments enter through core-banking operation ids, never through a door.
#[async_trait]
pub trait Door: Send + Sync {
    /// The connector name this door answers to in the Quay profile.
    fn connector(&self) -> &str;

    fn unit(&self) -> &Unit;

    async fn incoming(&self, since: Cursor) -> Result<Vec<Credit>, DoorError>;

    /// Opens an outgoing slot toward a named destination for an approved
    /// intent. The payment itself happens when the treasury desk's melt
    /// arrives carrying the same intent id; anything else is refused.
    async fn request_outgoing(
        &self,
        destination: &DestinationName,
        amount: Amount,
        intent_id: &str,
    ) -> Result<DoorRef, DoorError>;

    async fn history(&self, range: Range) -> Result<Vec<DoorEvent>, DoorError>;

    async fn balance(&self) -> Result<Amount, DoorError>;
}
