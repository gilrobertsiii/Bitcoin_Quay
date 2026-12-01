//! Stable Channels door scaffold. Compiled only with the
//! `alpha-stable-channels` feature, and inactive in this release: every door
//! call refuses, even when all three alpha locks are set.
//!
//! In a Stable Channel the credit union is the stable receiver and the LP,
//! a vendor behind this door, is the stable provider. Both fund the channel
//! equally, so the peg holds until BTC falls by about half. Each stability
//! settlement carries a signed settlement id, which becomes the Quay
//! `vendor_decision_id` for the payment.

use async_trait::async_trait;
use mint_core::door::{Credit, Direction, Range};
use mint_core::{Cursor, DestinationName, Door, DoorError, DoorEvent, DoorRef, Unit, connectors};
use serde::{Deserialize, Serialize};

pub const FEATURE: &str = quay::ALPHA_STABLE_CHANNELS;

/// The dollar value the receiver side holds, in cents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StableTarget {
    pub usd_cents: u64,
}

/// Provider collateral as a share of the receiver's side, in basis points.
/// Equal funding is 10 000.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollateralRatio {
    pub basis_points: u32,
}

impl CollateralRatio {
    pub const EQUAL: CollateralRatio = CollateralRatio {
        basis_points: 10_000,
    };

    /// How far BTC can fall, in basis points, before the provider's side is
    /// used up and the peg breaks: c / (1 + c) for a ratio c.
    pub fn cliff_drop_bps(self) -> u32 {
        let c = u64::from(self.basis_points);
        u32::try_from(c * 10_000 / (10_000 + c)).unwrap_or(u32::MAX)
    }
}

/// The terms the credit union would set with one LP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StableChannelTerms {
    /// The LP's connector name in the Quay profile.
    pub lsp_connector: String,
    pub target: StableTarget,
    /// Top up or close before collateral falls to this ratio.
    pub collateral_floor: CollateralRatio,
    /// Independent BTC/USD sources that must agree before a settlement.
    pub min_price_sources: u8,
}

/// The id a stability settlement is signed under.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SettlementId(pub String);

/// One stability payment between receiver and provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StabilitySettlement {
    pub id: SettlementId,
    pub channel_id: String,
    pub direction: Direction,
    pub amount_msat: u64,
    pub target: StableTarget,
    pub price_usd_cents_per_btc: u64,
    pub valid_until: u64,
}

impl StabilitySettlement {
    /// The reference Quay records for this payment.
    pub fn vendor_decision_id(&self) -> &str {
        &self.id.0
    }
}

/// The door. It exists so the config, the profile, and the evidence shapes
/// can be exercised before activation; it moves nothing.
pub struct StableChannelsDoor {
    unit: Unit,
    terms: Option<StableChannelTerms>,
}

impl StableChannelsDoor {
    pub fn new(unit: Unit, terms: Option<StableChannelTerms>) -> Self {
        Self { unit, terms }
    }

    pub fn terms(&self) -> Option<&StableChannelTerms> {
        self.terms.as_ref()
    }
}

#[async_trait]
impl Door for StableChannelsDoor {
    fn connector(&self) -> &str {
        connectors::STABLE_CHANNELS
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

    #[test]
    fn equal_funding_breaks_at_half() {
        assert_eq!(CollateralRatio::EQUAL.cliff_drop_bps(), 5_000);
        assert_eq!(
            CollateralRatio {
                basis_points: 5_000
            }
            .cliff_drop_bps(),
            3_333
        );
    }

    #[tokio::test]
    async fn every_door_call_refuses() {
        let door = StableChannelsDoor::new("usd".parse().expect("unit"), None);
        assert_eq!(door.connector(), "stable-channels-lsp");
        assert!(matches!(
            door.balance().await,
            Err(DoorError::AlphaDisabled(FEATURE))
        ));
        assert!(matches!(
            door.incoming(Cursor(0)).await,
            Err(DoorError::AlphaDisabled(FEATURE))
        ));
        assert!(matches!(
            door.history(Range {
                from: Cursor(0),
                limit: 10
            })
            .await,
            Err(DoorError::AlphaDisabled(FEATURE))
        ));
        assert!(matches!(
            door.request_outgoing(&"vault-reserve".parse().expect("name"), 1, "int-1")
                .await,
            Err(DoorError::AlphaDisabled(FEATURE))
        ));
        let settlement = StabilitySettlement {
            id: SettlementId("settle-42".into()),
            channel_id: "chan".into(),
            direction: Direction::In,
            amount_msat: 1_000,
            target: StableTarget { usd_cents: 10_000 },
            price_usd_cents_per_btc: 9_000_000,
            valid_until: 0,
        };
        assert_eq!(settlement.vendor_decision_id(), "settle-42");
    }
}
