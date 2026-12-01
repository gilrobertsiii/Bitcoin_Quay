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
}

impl Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Role::Viewer => "Viewer",
            Role::Maker => "Maker",
            Role::Checker => "Checker",
            Role::Compliance => "Compliance",
            Role::Examiner => "Examiner",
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
}

impl ActionKind {
    pub fn is_prohibited(self) -> bool {
        matches!(
            self,
            ActionKind::FreeformSend | ActionKind::Custody | ActionKind::Pan | ActionKind::AchFile
        )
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
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pending,
    Approved,
    Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Decision {
    Approve,
    Reject,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Intent {
    pub id: String,
    pub maker_id: String,
    pub kind: ActionKind,
    pub connector: Option<String>,
    pub vendor_decision_id: Option<String>,
    pub status: Status,
    #[serde(default)]
    pub network: Option<MiningNetwork>,
    #[serde(default)]
    pub device_class: Option<String>,
    #[serde(default)]
    pub sink_class: Option<SinkClass>,
    #[serde(default)]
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
}
