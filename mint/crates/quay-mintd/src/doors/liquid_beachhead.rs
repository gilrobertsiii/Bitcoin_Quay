//! Liquid beachhead door. Compiled with `alpha-liquid`; every call refuses.

use async_trait::async_trait;
use mint_core::door::{Credit, Range};
use mint_core::{Cursor, DestinationName, Door, DoorError, DoorEvent, DoorRef, Unit};

pub const FEATURE: &str = quay::ALPHA_LIQUID;
pub const CONNECTOR: &str = quay::LIQUID_BEACHHEAD;

pub struct LiquidBeachheadDoor {
    unit: Unit,
}

impl LiquidBeachheadDoor {
    pub fn new(unit: Unit) -> Self {
        Self { unit }
    }
}

#[async_trait]
impl Door for LiquidBeachheadDoor {
    fn connector(&self) -> &str {
        CONNECTOR
    }

    fn unit(&self) -> &Unit {
        &self.unit
    }

    async fn incoming(&self, _since: Cursor) -> Result<Vec<Credit>, DoorError> {
        Err(DoorError::AlphaDisabled(FEATURE))
    }

    async fn request_outgoing(
        &self,
        _destination: &DestinationName,
        _amount: u64,
        _intent_id: &str,
    ) -> Result<DoorRef, DoorError> {
        Err(DoorError::AlphaDisabled(FEATURE))
    }

    async fn history(&self, _range: Range) -> Result<Vec<DoorEvent>, DoorError> {
        Err(DoorError::AlphaDisabled(FEATURE))
    }

    async fn balance(&self) -> Result<u64, DoorError> {
        Err(DoorError::AlphaDisabled(FEATURE))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn refuses_every_call() {
        let door = LiquidBeachheadDoor::new("lbtc".parse().expect("unit"));
        assert!(matches!(
            door.balance().await,
            Err(DoorError::AlphaDisabled(FEATURE))
        ));
    }
}
