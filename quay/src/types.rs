use std::fmt::{self, Display};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Viewer,
    Maker,
    Checker,
    Compliance,
    Examiner,
    Service,
}

impl Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Role::Viewer => "Viewer",
            Role::Maker => "Maker",
            Role::Checker => "Checker",
            Role::Compliance => "Compliance",
            Role::Examiner => "Examiner",
            Role::Service => "Service",
        })
    }
}

impl Role {
    pub fn can_create(self) -> bool {
        matches!(self, Role::Maker | Role::Compliance)
    }

    pub fn can_decide(self) -> bool {
        matches!(self, Role::Checker | Role::Compliance)
    }

    pub fn can_record(self) -> bool {
        matches!(self, Role::Service)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Actor {
    pub id: String,
    pub role: Role,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    Integration,
    FreeformSend,
    Custody,
    Pan,
    AchFile,
    VaultRebalance,
    TillSweep,
    KeysetRotation,
    IssuanceHalt,
    IssuanceResume,
    ThresholdRelease,
    StableChannel,
}

/// The fields a kind of intent needs, beyond its connector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// No destination, unit, amount, or subject.
    Bare,
    /// A named destination, a unit, and an amount.
    Move,
    /// A unit only.
    Unit,
    /// A unit, an amount, and the core operation id being released.
    Release,
    /// A unit and a target amount.
    Target,
}

impl ActionKind {
    pub fn is_prohibited(self) -> bool {
        matches!(
            self,
            ActionKind::FreeformSend | ActionKind::Custody | ActionKind::Pan | ActionKind::AchFile
        )
    }

    pub fn shape(self) -> Shape {
        match self {
            ActionKind::VaultRebalance | ActionKind::TillSweep => Shape::Move,
            ActionKind::KeysetRotation | ActionKind::IssuanceHalt | ActionKind::IssuanceResume => {
                Shape::Unit
            }
            ActionKind::ThresholdRelease => Shape::Release,
            ActionKind::StableChannel => Shape::Target,
            ActionKind::Integration
            | ActionKind::FreeformSend
            | ActionKind::Custody
            | ActionKind::Pan
            | ActionKind::AchFile => Shape::Bare,
        }
    }

    /// Only the Compliance role may decide intents of this kind.
    pub fn compliance_decides(self) -> bool {
        matches!(self, ActionKind::ThresholdRelease)
    }

    /// The alpha feature a profile must enable before this kind can be created.
    pub fn alpha_feature(self) -> Option<&'static str> {
        match self {
            ActionKind::StableChannel => Some(crate::profile::ALPHA_STABLE_CHANNELS),
            _ => None,
        }
    }
}

impl Display for ActionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ActionKind::Integration => "integration",
            ActionKind::FreeformSend => "freeform_send",
            ActionKind::Custody => "custody",
            ActionKind::Pan => "pan",
            ActionKind::AchFile => "ach_file",
            ActionKind::VaultRebalance => "vault_rebalance",
            ActionKind::TillSweep => "till_sweep",
            ActionKind::KeysetRotation => "keyset_rotation",
            ActionKind::IssuanceHalt => "issuance_halt",
            ActionKind::IssuanceResume => "issuance_resume",
            ActionKind::ThresholdRelease => "threshold_release",
            ActionKind::StableChannel => "stable_channel",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pending,
    Approved,
    Rejected,
    Executed,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Decision {
    Approve,
    Reject,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Executed,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MiningNetwork {
    Mainnet,
    Signet,
    Testnet,
    Regtest,
}

impl MiningNetwork {
    pub fn as_str(self) -> &'static str {
        match self {
            MiningNetwork::Mainnet => "mainnet",
            MiningNetwork::Signet => "signet",
            MiningNetwork::Testnet => "testnet",
            MiningNetwork::Regtest => "regtest",
        }
    }
}

impl std::fmt::Display for MiningNetwork {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SinkClass {
    Byo,
    Vault,
    Till,
}

impl std::fmt::Display for SinkClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SinkClass::Byo => "byo",
            SinkClass::Vault => "vault",
            SinkClass::Till => "till",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntentRequest {
    pub kind: ActionKind,
    pub connector: Option<String>,
    pub vendor_decision_id: Option<String>,
    pub member_data: Option<String>,
    pub network: Option<MiningNetwork>,
    pub device_class: Option<String>,
    pub sink_class: Option<SinkClass>,
    pub script_pointer: Option<String>,
}

impl IntentRequest {
    pub fn integration(
        connector: impl Into<String>,
        vendor_decision_id: impl Into<String>,
    ) -> Self {
        Self {
            kind: ActionKind::Integration,
            connector: Some(connector.into()),
            vendor_decision_id: Some(vendor_decision_id.into()),
            member_data: None,
            network: None,
            device_class: None,
            sink_class: None,
            script_pointer: None,
        }
    }

    pub fn mining_integration(
        connector: impl Into<String>,
        vendor_decision_id: impl Into<String>,
        network: MiningNetwork,
        device_class: Option<&str>,
        sink_class: SinkClass,
        script_pointer: impl Into<String>,
    ) -> Self {
        Self {
            kind: ActionKind::Integration,
            connector: Some(connector.into()),
            vendor_decision_id: Some(vendor_decision_id.into()),
            member_data: None,
            network: Some(network),
            device_class: device_class.map(ToString::to_string),
            sink_class: Some(sink_class),
            script_pointer: Some(script_pointer.into()),
        }
    }
}

/// A treasury or mint-control intent. It has no member-data field, so member
/// data cannot reach the ledger through it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GovernedRequest {
    pub kind: ActionKind,
    pub connector: Option<String>,
    pub vendor_decision_id: Option<String>,
    pub destination: Option<String>,
    pub unit: Option<String>,
    pub amount_minor: Option<u64>,
    pub subject: Option<String>,
}

impl GovernedRequest {
    pub fn new(
        kind: ActionKind,
        connector: impl Into<String>,
        vendor_decision_id: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            connector: Some(connector.into()),
            vendor_decision_id: Some(vendor_decision_id.into()),
            destination: None,
            unit: None,
            amount_minor: None,
            subject: None,
        }
    }

    /// Move value between the vault and the till: `VaultRebalance` or `TillSweep`.
    pub fn movement(
        kind: ActionKind,
        connector: impl Into<String>,
        destination: impl Into<String>,
        unit: impl Into<String>,
        amount_minor: u64,
        vendor_decision_id: impl Into<String>,
    ) -> Self {
        Self {
            destination: Some(destination.into()),
            unit: Some(unit.into()),
            amount_minor: Some(amount_minor),
            ..Self::new(kind, connector, vendor_decision_id)
        }
    }

    /// Halt, resume, or rotate keys for one unit.
    pub fn unit_control(
        kind: ActionKind,
        connector: impl Into<String>,
        unit: impl Into<String>,
        vendor_decision_id: impl Into<String>,
    ) -> Self {
        Self {
            unit: Some(unit.into()),
            ..Self::new(kind, connector, vendor_decision_id)
        }
    }

    /// Release one held core operation over a profile threshold.
    pub fn threshold_release(
        connector: impl Into<String>,
        unit: impl Into<String>,
        amount_minor: u64,
        operation_id: impl Into<String>,
        vendor_decision_id: impl Into<String>,
    ) -> Self {
        Self {
            unit: Some(unit.into()),
            amount_minor: Some(amount_minor),
            subject: Some(operation_id.into()),
            ..Self::new(ActionKind::ThresholdRelease, connector, vendor_decision_id)
        }
    }

    /// Set a stable target. Alpha: refused unless the profile enables it.
    pub fn stable_target(
        connector: impl Into<String>,
        unit: impl Into<String>,
        amount_minor: u64,
        vendor_decision_id: impl Into<String>,
    ) -> Self {
        Self {
            unit: Some(unit.into()),
            amount_minor: Some(amount_minor),
            ..Self::new(ActionKind::StableChannel, connector, vendor_decision_id)
        }
    }

    pub fn with_destination(mut self, destination: impl Into<String>) -> Self {
        self.destination = Some(destination.into());
        self
    }

    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    pub fn with_amount(mut self, amount_minor: u64) -> Self {
        self.amount_minor = Some(amount_minor);
        self
    }

    pub fn with_subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Intent {
    pub id: String,
    pub maker_id: String,
    pub kind: ActionKind,
    pub connector: Option<String>,
    pub vendor_decision_id: Option<String>,
    pub status: Status,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_minor: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<MiningNetwork>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_class: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sink_class: Option<SinkClass>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script_pointer: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceEvent {
    pub seq: u64,
    pub at: String,
    pub actor_id: String,
    pub role: Role,
    pub kind: String,
    pub intent_id: String,
    pub detail: String,
    pub vendor_decision_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<ActionKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connector: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_minor: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<MiningNetwork>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_class: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sink_class: Option<SinkClass>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script_pointer: Option<String>,
    #[serde(default)]
    pub prev_hash: String,
    #[serde(default)]
    pub hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Threshold {
    pub unit: String,
    pub amount_minor: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifyReport {
    pub profile: String,
    pub events: u64,
    pub intents: u64,
    pub head_hash: String,
}
