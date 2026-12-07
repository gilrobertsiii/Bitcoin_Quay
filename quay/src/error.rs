use std::fmt::{self, Display};

use crate::types::{ActionKind, Role, Status};

#[derive(Debug)]
pub enum QuayError {
    RoleCannotCreate(Role),
    RoleCannotDecide(Role),
    RoleCannotRecord(Role),
    ComplianceDecides(ActionKind),
    SelfApproval,
    UnknownConnector(String),
    MissingConnector,
    MissingVendorDecisionId,
    MemberDataRefused,
    ForbiddenAction(ActionKind),
    KindNotAllowed(ActionKind),
    AlphaFeatureDisabled(&'static str),
    MissingField {
        kind: ActionKind,
        field: &'static str,
    },
    UnexpectedField {
        kind: ActionKind,
        field: &'static str,
    },
    UnknownDestination(String),
    UnknownUnit(String),
    InvalidAmount,
    InvalidSubject(String),
    InvalidObservation(String),
    IntentNotFound(String),
    AlreadyDecided(String),
    NotApproved {
        intent_id: String,
        status: Status,
    },
    MissingOutcomeRef,
    AttestationClaim,
    Tampered(String),
    MiningProfileMissing,
    MissingMiningNetwork,
    MissingDeviceClass,
    MissingSinkClass,
    MissingScriptPointer,
    DeviceClassRefused(String),
    MiningCapExceeded {
        network: String,
        max: u32,
    },
    CommonsPoolNetworkRefused {
        network: String,
    },
    IntelligenceMintBleed(String),
    MintExplorerNoScripts,
    MintExplorerWrongProfile,
    MintExplorerRestricted,
    Profile(String),
    Ledger(String),
    Io(std::io::Error),
}

impl Display for QuayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QuayError::RoleCannotCreate(role) => write!(
                f,
                "Creating an intent requires the Maker or Compliance role. This actor is {role}."
            ),
            QuayError::RoleCannotDecide(role) => write!(
                f,
                "Deciding an intent requires the Checker or Compliance role. This actor is {role}."
            ),
            QuayError::RoleCannotRecord(role) => write!(
                f,
                "Recording an outcome or observation requires the Service role. This actor is {role}."
            ),
            QuayError::ComplianceDecides(kind) => {
                write!(f, "Only the Compliance role can decide `{kind}` intents.")
            }
            QuayError::SelfApproval => {
                write!(f, "The maker of an intent cannot decide it.")
            }
            QuayError::UnknownConnector(name) => {
                write!(f, "Connector `{name}` is outside the allowlist.")
            }
            QuayError::MissingConnector => {
                write!(f, "This intent needs a connector name.")
            }
            QuayError::MissingVendorDecisionId => {
                write!(f, "This profile requires a vendor decision id.")
            }
            QuayError::MemberDataRefused => {
                write!(f, "Member data stays out of this ledger.")
            }
            QuayError::ForbiddenAction(kind) => {
                write!(f, "Action `{kind}` is outside the Quay control set.")
            }
            QuayError::KindNotAllowed(kind) => {
                write!(f, "The loaded profile does not allow action `{kind}`.")
            }
            QuayError::AlphaFeatureDisabled(feature) => write!(
                f,
                "Alpha feature `{feature}` is not enabled in the loaded profile."
            ),
            QuayError::MissingField { kind, field } => {
                write!(f, "A `{kind}` intent needs `{field}`.")
            }
            QuayError::UnexpectedField { kind, field } => {
                write!(f, "A `{kind}` intent does not take `{field}`.")
            }
            QuayError::UnknownDestination(name) => write!(
                f,
                "Destination `{name}` is not a named destination in the loaded profile."
            ),
            QuayError::UnknownUnit(unit) => {
                write!(f, "Unit `{unit}` is not in the loaded profile.")
            }
            QuayError::InvalidAmount => write!(f, "The amount must be greater than zero."),
            QuayError::InvalidSubject(subject) => write!(
                f,
                "Subject `{subject}` must be 1 to 64 characters of letters, digits, `.`, `_`, `:`, or `-`."
            ),
            QuayError::InvalidObservation(kind) => write!(
                f,
                "Observation kind `{kind}` must look like `audit.<name>`, `mint.<name>`, or `vault.<name>`."
            ),
            QuayError::IntentNotFound(id) => write!(f, "Intent `{id}` is not in this ledger."),
            QuayError::AlreadyDecided(id) => write!(f, "Intent `{id}` already has a decision."),
            QuayError::NotApproved { intent_id, status } => write!(
                f,
                "Intent `{intent_id}` is {status:?}. Only an approved intent can record an outcome."
            ),
            QuayError::MissingOutcomeRef => write!(
                f,
                "An executed outcome needs a reference such as a txid, quote id, or keyset id."
            ),
            QuayError::AttestationClaim => write!(
                f,
                "A profile cannot claim a certification. Set attestation to false or omit it."
            ),
            QuayError::Tampered(message) => write!(f, "Evidence does not verify: {message}"),
            QuayError::MiningProfileMissing => write!(
                f,
                "A profile that lists mining connectors must include a [mining] table."
            ),
            QuayError::MissingMiningNetwork => {
                write!(f, "A mining integration intent needs a network.")
            }
            QuayError::MissingDeviceClass => {
                write!(f, "A mining-device intent needs a device_class.")
            }
            QuayError::MissingSinkClass => {
                write!(f, "A mining integration intent needs a sink_class.")
            }
            QuayError::MissingScriptPointer => {
                write!(
                    f,
                    "A mining integration intent needs a non-empty script_pointer."
                )
            }
            QuayError::DeviceClassRefused(class) => write!(
                f,
                "Device class `{class}` is outside the profile mining allowance."
            ),
            QuayError::MiningCapExceeded { network, max } => write!(
                f,
                "The profile allows at most {max} approved mining-device intent(s) on {network}."
            ),
            QuayError::CommonsPoolNetworkRefused { network } => write!(
                f,
                "Commons Pool membership is not allowed on network `{network}` for this profile."
            ),
            QuayError::IntelligenceMintBleed(name) => write!(
                f,
                "Intelligence connector `{name}` cannot carry till, vault, or mining scripts. The mint desk explorer is a separate connector."
            ),
            QuayError::MintExplorerNoScripts => write!(
                f,
                "The mint desk explorer is watch-only. It does not take sink or script pointers."
            ),
            QuayError::MintExplorerWrongProfile => write!(
                f,
                "The mint desk explorer may only be listed on a mint profile. It is not general employee access."
            ),
            QuayError::MintExplorerRestricted => write!(
                f,
                "Only the Compliance role can decide mint-desk explorer intents. Other employees do not share that access."
            ),
            QuayError::Profile(message) => write!(f, "Profile could not be loaded: {message}"),
            QuayError::Ledger(message) => write!(f, "Ledger could not be read: {message}"),
            QuayError::Io(err) => write!(f, "Ledger file could not be read: {err}"),
        }
    }
}

impl std::error::Error for QuayError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            QuayError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for QuayError {
    fn from(value: std::io::Error) -> Self {
        QuayError::Io(value)
    }
}
