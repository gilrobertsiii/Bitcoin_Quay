use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::QuayError;
use crate::future::{connector_alpha_feature, destination_alpha_feature};
use crate::mempool::{self, is_mempool_overlay_connector, is_mint_explorer_connector};
use crate::mining::{self, is_mining_connector};
use crate::profile::{MiningLimits, Profile};
use crate::types::{
    ActionKind, Actor, Decision, EvidenceEvent, GovernedRequest, Intent, IntentRequest, Outcome,
    Role, Shape, Status, Threshold, VerifyReport,
};

const EVIDENCE_DOMAIN: &str = "quay-evidence-v2";
const OBSERVATION_PREFIXES: &[&str] = &["audit.", "mint.", "vault."];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ledger {
    profile_name: String,
    mask_member_data: bool,
    require_vendor_decision_id: bool,
    allowed_kinds: BTreeSet<ActionKind>,
    connectors: BTreeSet<String>,
    #[serde(default)]
    destinations: BTreeSet<String>,
    #[serde(default)]
    units: BTreeSet<String>,
    #[serde(default)]
    alpha_features: BTreeSet<String>,
    #[serde(default)]
    thresholds: Vec<Threshold>,
    #[serde(default)]
    mining: Option<MiningLimits>,
    intents: Vec<Intent>,
    evidence: Vec<EvidenceEvent>,
    next_id: u64,
}

/// The ledger's allowlists. The first evidence event chains from a hash of
/// these, so editing an allowlist in a saved ledger breaks verification.
#[derive(Serialize)]
struct Genesis<'a> {
    domain: &'a str,
    profile_name: &'a str,
    mask_member_data: bool,
    require_vendor_decision_id: bool,
    allowed_kinds: &'a BTreeSet<ActionKind>,
    connectors: &'a BTreeSet<String>,
    destinations: &'a BTreeSet<String>,
    units: &'a BTreeSet<String>,
    alpha_features: &'a BTreeSet<String>,
    thresholds: &'a [Threshold],
    mining: Option<&'a MiningLimits>,
}

#[derive(Serialize)]
struct Hashed<'a> {
    seq: u64,
    at: &'a str,
    actor_id: &'a str,
    role: Role,
    kind: &'a str,
    intent_id: &'a str,
    detail: &'a str,
    vendor_decision_id: &'a Option<String>,
    action: &'a Option<ActionKind>,
    connector: &'a Option<String>,
    destination: &'a Option<String>,
    unit: &'a Option<String>,
    amount_minor: &'a Option<u64>,
    subject: &'a Option<String>,
    network: &'a Option<crate::types::MiningNetwork>,
    device_class: &'a Option<String>,
    sink_class: &'a Option<crate::types::SinkClass>,
    script_pointer: &'a Option<String>,
    prev_hash: &'a str,
}

impl Ledger {
    pub fn from_profile(profile: Profile) -> Self {
        Self {
            profile_name: profile.name,
            mask_member_data: profile.mask_member_data,
            require_vendor_decision_id: profile.require_vendor_decision_id,
            allowed_kinds: profile.allowed_kinds.into_iter().collect(),
            connectors: profile.connectors.into_iter().collect(),
            destinations: profile.destinations.into_iter().collect(),
            units: profile.units.into_iter().collect(),
            alpha_features: profile.alpha_features.into_iter().collect(),
            thresholds: profile.thresholds,
            mining: profile.mining,
            intents: Vec::new(),
            evidence: Vec::new(),
            next_id: 1,
        }
    }

    pub fn profile_name(&self) -> &str {
        &self.profile_name
    }

    pub fn mask_member_data(&self) -> bool {
        self.mask_member_data
    }

    pub fn intents(&self) -> &[Intent] {
        &self.intents
    }

    pub fn intent(&self, intent_id: &str) -> Option<&Intent> {
        self.intents.iter().find(|intent| intent.id == intent_id)
    }

    pub fn evidence(&self) -> &[EvidenceEvent] {
        &self.evidence
    }

    pub fn destinations(&self) -> &BTreeSet<String> {
        &self.destinations
    }

    pub fn units(&self) -> &BTreeSet<String> {
        &self.units
    }

    pub fn thresholds(&self) -> &[Threshold] {
        &self.thresholds
    }

    pub fn threshold_for(&self, unit: &str) -> Option<u64> {
        self.thresholds
            .iter()
            .find(|threshold| threshold.unit == unit)
            .map(|threshold| threshold.amount_minor)
    }

    pub fn alpha_enabled(&self, feature: &str) -> bool {
        self.alpha_features.contains(feature)
    }

    /// Approved intents that have not recorded an outcome yet.
    pub fn approvals(&self) -> Vec<&Intent> {
        self.intents
            .iter()
            .filter(|intent| intent.status == Status::Approved)
            .collect()
    }

    pub fn create_intent(
        &mut self,
        actor: &Actor,
        request: IntentRequest,
        at: &str,
    ) -> Result<String, QuayError> {
        if !actor.role.can_create() {
            return Err(QuayError::RoleCannotCreate(actor.role));
        }
        if let Some(payload) = request.member_data.as_deref()
            && !payload.trim().is_empty()
        {
            return Err(QuayError::MemberDataRefused);
        }

        let (connector, vendor_decision_id) = match request.kind {
            kind if kind.is_prohibited() => return Err(QuayError::ForbiddenAction(kind)),
            ActionKind::Integration => {
                if !self.allowed_kinds.contains(&ActionKind::Integration) {
                    return Err(QuayError::KindNotAllowed(ActionKind::Integration));
                }
                let connector = request
                    .connector
                    .as_deref()
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .ok_or(QuayError::MissingConnector)?
                    .to_string();
                if crate::future::is_refused_swap_connector(&connector) {
                    return Err(QuayError::UnknownConnector(connector));
                }
                if !self.connectors.contains(&connector) {
                    return Err(QuayError::UnknownConnector(connector));
                }
                require_alpha_for_connector(&self.alpha_features, &connector)?;
                let vendor_decision_id = normalized(request.vendor_decision_id.as_deref());
                if self.require_vendor_decision_id && vendor_decision_id.is_none() {
                    return Err(QuayError::MissingVendorDecisionId);
                }
                crate::future::validate_byow_integration_request(
                    &connector,
                    vendor_decision_id.as_deref(),
                )?;
                if is_mining_connector(&connector) {
                    let limits = self
                        .mining
                        .as_ref()
                        .ok_or(QuayError::MiningProfileMissing)?;
                    mining::validate_mining_request(
                        &connector,
                        &request,
                        limits,
                        &self.intents,
                        None,
                    )?;
                }
                if is_mempool_overlay_connector(&connector) {
                    mempool::validate_mempool_request(&connector, &request)?;
                }
                (Some(connector), vendor_decision_id)
            }
            other => return Err(QuayError::ForbiddenAction(other)),
        };

        let id = format!("int-{}", self.next_id);
        self.next_id += 1;
        let connector_name = connector.as_deref().unwrap_or("");
        let detail = if is_mining_connector(connector_name) {
            mining::mining_detail(&request, connector_name)
        } else if is_mempool_overlay_connector(connector_name) {
            mempool::mempool_detail(connector_name)
        } else {
            connector
                .clone()
                .unwrap_or_else(|| request.kind.to_string())
        };
        let intent = Intent {
            id: id.clone(),
            maker_id: actor.id.clone(),
            kind: request.kind,
            connector,
            vendor_decision_id: vendor_decision_id.clone(),
            status: Status::Pending,
            destination: None,
            unit: None,
            amount_minor: None,
            subject: None,
            outcome_ref: None,
            network: request.network,
            device_class: request.device_class,
            sink_class: request.sink_class,
            script_pointer: request.script_pointer,
        };
        let mut event = self.intent_event(actor, "intent.created", &intent, at);
        event.detail = detail;
        event.destination = intent.destination.clone();
        event.unit = intent.unit.clone();
        event.amount_minor = intent.amount_minor;
        event.subject = intent.subject.clone();
        copy_mining_fields(&mut event, &intent);
        self.push(event)?;
        self.intents.push(intent);
        Ok(id)
    }

    pub fn create_governed_intent(
        &mut self,
        actor: &Actor,
        request: GovernedRequest,
        at: &str,
    ) -> Result<String, QuayError> {
        if !actor.role.can_create() {
            return Err(QuayError::RoleCannotCreate(actor.role));
        }
        self.create(actor, request, at)
    }

    fn create(
        &mut self,
        actor: &Actor,
        request: GovernedRequest,
        at: &str,
    ) -> Result<String, QuayError> {
        let kind = request.kind;
        if kind.is_prohibited() {
            return Err(QuayError::ForbiddenAction(kind));
        }
        if let Some(feature) = kind.alpha_feature()
            && !self.alpha_features.contains(feature)
        {
            return Err(QuayError::AlphaFeatureDisabled(feature));
        }
        if !self.allowed_kinds.contains(&kind) {
            return Err(QuayError::KindNotAllowed(kind));
        }
        let connector = request
            .connector
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .ok_or(QuayError::MissingConnector)?
            .to_string();
        if crate::future::is_refused_swap_connector(&connector) {
            return Err(QuayError::UnknownConnector(connector));
        }
        if !self.connectors.contains(&connector) {
            return Err(QuayError::UnknownConnector(connector));
        }
        require_alpha_for_connector(&self.alpha_features, &connector)?;
        let vendor_decision_id = normalized(request.vendor_decision_id.as_deref());
        if self.require_vendor_decision_id && vendor_decision_id.is_none() {
            return Err(QuayError::MissingVendorDecisionId);
        }

        let destination = normalized(request.destination.as_deref());
        let unit = normalized(request.unit.as_deref());
        let subject = normalized(request.subject.as_deref());
        let amount_minor = request.amount_minor;
        let (needs_destination, needs_unit, needs_amount, needs_subject) = match kind.shape() {
            Shape::Bare => (false, false, false, false),
            Shape::Move => (true, true, true, false),
            Shape::Unit => (false, true, false, false),
            Shape::Release => (false, true, true, true),
            Shape::Target => (false, true, true, false),
        };
        check_field(
            kind,
            "destination",
            needs_destination,
            destination.is_some(),
        )?;
        check_field(kind, "unit", needs_unit, unit.is_some())?;
        check_field(kind, "amount_minor", needs_amount, amount_minor.is_some())?;
        check_field(kind, "subject", needs_subject, subject.is_some())?;
        if let Some(name) = destination.as_deref() {
            if !self.destinations.contains(name) {
                return Err(QuayError::UnknownDestination(name.to_string()));
            }
            require_alpha_for_destination(&self.alpha_features, name)?;
        }
        if let Some(name) = unit.as_deref()
            && !self.units.contains(name)
        {
            return Err(QuayError::UnknownUnit(name.to_string()));
        }
        if amount_minor == Some(0) {
            return Err(QuayError::InvalidAmount);
        }
        if let Some(value) = subject.as_deref()
            && !is_subject(value)
        {
            return Err(QuayError::InvalidSubject(value.to_string()));
        }

        let id = format!("int-{}", self.next_id);
        self.next_id += 1;
        let intent = Intent {
            id: id.clone(),
            maker_id: actor.id.clone(),
            kind,
            connector: Some(connector),
            vendor_decision_id,
            status: Status::Pending,
            destination,
            unit,
            amount_minor,
            subject,
            outcome_ref: None,
            network: None,
            device_class: None,
            sink_class: None,
            script_pointer: None,
        };
        let mut event = self.intent_event(actor, "intent.created", &intent, at);
        event.destination = intent.destination.clone();
        event.unit = intent.unit.clone();
        event.amount_minor = intent.amount_minor;
        event.subject = intent.subject.clone();
        copy_mining_fields(&mut event, &intent);
        self.push(event)?;
        self.intents.push(intent);
        Ok(id)
    }

    pub fn decide(
        &mut self,
        actor: &Actor,
        intent_id: &str,
        decision: Decision,
        at: &str,
    ) -> Result<(), QuayError> {
        if !actor.role.can_decide() {
            return Err(QuayError::RoleCannotDecide(actor.role));
        }
        let position = self.position(intent_id)?;
        let intent = &self.intents[position];
        if intent.status != Status::Pending {
            return Err(QuayError::AlreadyDecided(intent_id.to_string()));
        }
        if intent.maker_id == actor.id {
            return Err(QuayError::SelfApproval);
        }
        let mining_approve = (decision == Decision::Approve
            && intent
                .connector
                .as_deref()
                .is_some_and(is_mining_connector))
            .then_some(intent_id);
        self.validate_stored_intent(intent, &self.intents, mining_approve)?;
        if intent.kind.compliance_decides() && actor.role != Role::Compliance {
            return Err(QuayError::ComplianceDecides(intent.kind));
        }
        if decision == Decision::Approve
            && intent
                .connector
                .as_deref()
                .is_some_and(is_mint_explorer_connector)
            && actor.role != Role::Compliance
        {
            return Err(QuayError::MintExplorerRestricted);
        }

        let (kind, status) = match decision {
            Decision::Approve => ("intent.approved", Status::Approved),
            Decision::Reject => ("intent.rejected", Status::Rejected),
        };
        self.intents[position].status = status;
        let event = self.intent_event(actor, kind, &self.intents[position], at);
        self.push(event)?;
        Ok(())
    }

    /// A Service actor records what happened to an approved intent.
    pub fn record_outcome(
        &mut self,
        actor: &Actor,
        intent_id: &str,
        outcome: Outcome,
        outcome_ref: Option<&str>,
        at: &str,
    ) -> Result<(), QuayError> {
        if !actor.role.can_record() {
            return Err(QuayError::RoleCannotRecord(actor.role));
        }
        let position = self.position(intent_id)?;
        let status = self.intents[position].status;
        if status != Status::Approved {
            return Err(QuayError::NotApproved {
                intent_id: intent_id.to_string(),
                status,
            });
        }
        let outcome_ref = normalized(outcome_ref);
        if outcome == Outcome::Executed && outcome_ref.is_none() {
            return Err(QuayError::MissingOutcomeRef);
        }
        let (kind, status) = match outcome {
            Outcome::Executed => ("intent.executed", Status::Executed),
            Outcome::Failed => ("intent.failed", Status::Failed),
        };
        self.intents[position].status = status;
        self.intents[position].outcome_ref = outcome_ref.clone();
        let mut event = self.intent_event(actor, kind, &self.intents[position], at);
        event.vendor_decision_id = outcome_ref;
        self.push(event)?;
        Ok(())
    }

    /// A Service actor records a finding that is not tied to one intent, such
    /// as an auditor reconciliation or an automatic halt.
    pub fn record_observation(
        &mut self,
        actor: &Actor,
        kind: &str,
        detail: &str,
        reference: Option<&str>,
        at: &str,
    ) -> Result<(), QuayError> {
        if !actor.role.can_record() {
            return Err(QuayError::RoleCannotRecord(actor.role));
        }
        if !is_observation_kind(kind) {
            return Err(QuayError::InvalidObservation(kind.to_string()));
        }
        let event = EvidenceEvent {
            seq: 0,
            at: at.to_string(),
            actor_id: actor.id.clone(),
            role: actor.role,
            kind: kind.to_string(),
            intent_id: String::new(),
            detail: detail.to_string(),
            vendor_decision_id: normalized(reference),
            action: None,
            connector: None,
            destination: None,
            unit: None,
            amount_minor: None,
            subject: None,
            network: None,
            device_class: None,
            sink_class: None,
            script_pointer: None,
            prev_hash: String::new(),
            hash: String::new(),
        };
        self.push(event)?;
        Ok(())
    }

    /// Checks the hash chain and replays every event against the stored intents.
    pub fn verify(&self) -> Result<VerifyReport, QuayError> {
        let mut prev = self.genesis_hash()?;
        let mut replay: Vec<Intent> = Vec::new();
        for (index, event) in self.evidence.iter().enumerate() {
            let expected_seq = u64::try_from(index).unwrap_or(u64::MAX) + 1;
            let at = format!("event {expected_seq}");
            if event.seq != expected_seq {
                return Err(QuayError::Tampered(format!("{at} has seq {}", event.seq)));
            }
            if event.prev_hash != prev {
                return Err(QuayError::Tampered(format!(
                    "{at} does not chain from the previous event"
                )));
            }
            if hash_event(event)? != event.hash {
                return Err(QuayError::Tampered(format!("{at} has the wrong hash")));
            }
            replay_event(self, &mut replay, event)
                .map_err(|why| QuayError::Tampered(format!("{at} {why}")))?;
            prev = event.hash.clone();
        }
        if replay != self.intents {
            return Err(QuayError::Tampered(
                "stored intents do not match the evidence".to_string(),
            ));
        }
        let expected_next = u64::try_from(replay.len()).unwrap_or(u64::MAX) + 1;
        if self.next_id != expected_next {
            return Err(QuayError::Tampered(format!(
                "next intent id is {} but the evidence implies {expected_next}",
                self.next_id
            )));
        }
        Ok(VerifyReport {
            profile: self.profile_name.clone(),
            events: u64::try_from(self.evidence.len()).unwrap_or(u64::MAX),
            intents: u64::try_from(self.intents.len()).unwrap_or(u64::MAX),
            head_hash: prev,
        })
    }

    pub fn to_json(&self) -> Result<String, QuayError> {
        serde_json::to_string_pretty(self).map_err(|err| QuayError::Ledger(err.to_string()))
    }

    pub fn from_json(text: &str) -> Result<Self, QuayError> {
        serde_json::from_str(text).map_err(|err| QuayError::Ledger(err.to_string()))
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), QuayError> {
        fs::write(path.as_ref(), self.to_json()?)?;
        Ok(())
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, QuayError> {
        let text = fs::read_to_string(path.as_ref())?;
        Self::from_json(&text)
    }

    pub fn export_evidence_json(&self) -> Result<String, QuayError> {
        serde_json::to_string_pretty(&self.evidence)
            .map_err(|err| QuayError::Ledger(err.to_string()))
    }

    pub fn approvals_json(&self) -> Result<String, QuayError> {
        serde_json::to_string_pretty(&self.approvals())
            .map_err(|err| QuayError::Ledger(err.to_string()))
    }

    fn position(&self, intent_id: &str) -> Result<usize, QuayError> {
        self.intents
            .iter()
            .position(|intent| intent.id == intent_id)
            .ok_or_else(|| QuayError::IntentNotFound(intent_id.to_string()))
    }

    fn intent_event(&self, actor: &Actor, kind: &str, intent: &Intent, at: &str) -> EvidenceEvent {
        EvidenceEvent {
            seq: 0,
            at: at.to_string(),
            actor_id: actor.id.clone(),
            role: actor.role,
            kind: kind.to_string(),
            intent_id: intent.id.clone(),
            detail: intent_detail(intent),
            vendor_decision_id: intent.vendor_decision_id.clone(),
            action: Some(intent.kind),
            connector: intent.connector.clone(),
            destination: None,
            unit: None,
            amount_minor: None,
            subject: intent.subject.clone(),
            network: intent.network,
            device_class: intent.device_class.clone(),
            sink_class: intent.sink_class,
            script_pointer: intent.script_pointer.clone(),
            prev_hash: String::new(),
            hash: String::new(),
        }
    }

    fn validate_stored_intent(
        &self,
        intent: &Intent,
        intents_for_cap: &[Intent],
        mining_approve: Option<&str>,
    ) -> Result<(), QuayError> {
        if intent.kind.is_prohibited() {
            return Err(QuayError::ForbiddenAction(intent.kind));
        }
        if !self.allowed_kinds.contains(&intent.kind) {
            return Err(QuayError::KindNotAllowed(intent.kind));
        }
        if let Some(feature) = intent.kind.alpha_feature()
            && !self.alpha_features.contains(feature)
        {
            return Err(QuayError::AlphaFeatureDisabled(feature));
        }

        let connector = intent
            .connector
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .ok_or(QuayError::MissingConnector)?
            .to_string();
        if crate::future::is_refused_swap_connector(&connector) {
            return Err(QuayError::UnknownConnector(connector));
        }
        if !self.connectors.contains(&connector) {
            return Err(QuayError::UnknownConnector(connector.clone()));
        }
        require_alpha_for_connector(&self.alpha_features, &connector)?;
        let vendor_decision_id = normalized(intent.vendor_decision_id.as_deref());
        if self.require_vendor_decision_id && vendor_decision_id.is_none() {
            return Err(QuayError::MissingVendorDecisionId);
        }

        if intent.kind == ActionKind::Integration {
            crate::future::validate_byow_integration_request(
                &connector,
                vendor_decision_id.as_deref(),
            )?;
            let request = intent_to_request(intent);
            if is_mining_connector(&connector) {
                let limits = self
                    .mining
                    .as_ref()
                    .ok_or(QuayError::MiningProfileMissing)?;
                mining::validate_mining_request(
                    &connector,
                    &request,
                    limits,
                    intents_for_cap,
                    mining_approve,
                )?;
            }
            if is_mempool_overlay_connector(&connector) {
                mempool::validate_mempool_request(&connector, &request)?;
            }
            if intent.destination.is_some()
                || intent.unit.is_some()
                || intent.amount_minor.is_some()
                || intent.subject.is_some()
            {
                return Err(QuayError::UnexpectedField {
                    kind: ActionKind::Integration,
                    field: "destination",
                });
            }
            return Ok(());
        }

        let destination = normalized(intent.destination.as_deref());
        let unit = normalized(intent.unit.as_deref());
        let subject = normalized(intent.subject.as_deref());
        let amount_minor = intent.amount_minor;
        let (needs_destination, needs_unit, needs_amount, needs_subject) =
            match intent.kind.shape() {
                Shape::Bare => (false, false, false, false),
                Shape::Move => (true, true, true, false),
                Shape::Unit => (false, true, false, false),
                Shape::Release => (false, true, true, true),
                Shape::Target => (false, true, true, false),
            };
        check_field(
            intent.kind,
            "destination",
            needs_destination,
            destination.is_some(),
        )?;
        check_field(intent.kind, "unit", needs_unit, unit.is_some())?;
        check_field(intent.kind, "amount_minor", needs_amount, amount_minor.is_some())?;
        check_field(intent.kind, "subject", needs_subject, subject.is_some())?;
        if let Some(name) = destination.as_deref() {
            if !self.destinations.contains(name) {
                return Err(QuayError::UnknownDestination(name.to_string()));
            }
            require_alpha_for_destination(&self.alpha_features, name)?;
        }
        if let Some(name) = unit.as_deref()
            && !self.units.contains(name)
        {
            return Err(QuayError::UnknownUnit(name.to_string()));
        }
        if amount_minor == Some(0) {
            return Err(QuayError::InvalidAmount);
        }
        if let Some(value) = subject.as_deref()
            && !is_subject(value)
        {
            return Err(QuayError::InvalidSubject(value.to_string()));
        }
        if intent.network.is_some()
            || intent.device_class.is_some()
            || intent.sink_class.is_some()
            || intent.script_pointer.is_some()
        {
            return Err(QuayError::UnexpectedField {
                kind: intent.kind,
                field: "network",
            });
        }
        Ok(())
    }

    fn push(&mut self, mut event: EvidenceEvent) -> Result<(), QuayError> {
        event.seq = u64::try_from(self.evidence.len()).unwrap_or(u64::MAX) + 1;
        event.prev_hash = match self.evidence.last() {
            Some(last) => last.hash.clone(),
            None => self.genesis_hash()?,
        };
        event.hash = hash_event(&event)?;
        self.evidence.push(event);
        Ok(())
    }

    fn genesis_hash(&self) -> Result<String, QuayError> {
        let genesis = Genesis {
            domain: EVIDENCE_DOMAIN,
            profile_name: &self.profile_name,
            mask_member_data: self.mask_member_data,
            require_vendor_decision_id: self.require_vendor_decision_id,
            allowed_kinds: &self.allowed_kinds,
            connectors: &self.connectors,
            destinations: &self.destinations,
            units: &self.units,
            alpha_features: &self.alpha_features,
            thresholds: &self.thresholds,
            mining: self.mining.as_ref(),
        };
        let bytes =
            serde_json::to_vec(&genesis).map_err(|err| QuayError::Ledger(err.to_string()))?;
        Ok(sha256_hex(&bytes))
    }
}

fn hash_event(event: &EvidenceEvent) -> Result<String, QuayError> {
    let hashed = Hashed {
        seq: event.seq,
        at: &event.at,
        actor_id: &event.actor_id,
        role: event.role,
        kind: &event.kind,
        intent_id: &event.intent_id,
        detail: &event.detail,
        vendor_decision_id: &event.vendor_decision_id,
        action: &event.action,
        connector: &event.connector,
        destination: &event.destination,
        unit: &event.unit,
        amount_minor: &event.amount_minor,
        subject: &event.subject,
        network: &event.network,
        device_class: &event.device_class,
        sink_class: &event.sink_class,
        script_pointer: &event.script_pointer,
        prev_hash: &event.prev_hash,
    };
    let bytes = serde_json::to_vec(&hashed).map_err(|err| QuayError::Ledger(err.to_string()))?;
    Ok(sha256_hex(&bytes))
}

fn copy_mining_fields(event: &mut EvidenceEvent, intent: &Intent) {
    event.network = intent.network;
    event.device_class = intent.device_class.clone();
    event.sink_class = intent.sink_class;
    event.script_pointer = intent.script_pointer.clone();
}

fn replay_event(
    ledger: &Ledger,
    replay: &mut Vec<Intent>,
    event: &EvidenceEvent,
) -> Result<(), String> {
    let find = |replay: &[Intent]| -> Result<usize, String> {
        replay
            .iter()
            .position(|intent| intent.id == event.intent_id)
            .ok_or_else(|| format!("names unknown intent `{}`", event.intent_id))
    };
    match event.kind.as_str() {
        "intent.created" => {
            if !event.role.can_create() {
                return Err(format!("was created by the {} role", event.role));
            }
            if replay.iter().any(|intent| intent.id == event.intent_id) {
                return Err(format!("creates `{}` twice", event.intent_id));
            }
            let kind = event.action.ok_or("has no action")?;
            let intent = Intent {
                id: event.intent_id.clone(),
                maker_id: event.actor_id.clone(),
                kind,
                connector: event.connector.clone(),
                vendor_decision_id: event.vendor_decision_id.clone(),
                status: Status::Pending,
                destination: event.destination.clone(),
                unit: event.unit.clone(),
                amount_minor: event.amount_minor,
                subject: event.subject.clone(),
                outcome_ref: None,
                network: event.network,
                device_class: event.device_class.clone(),
                sink_class: event.sink_class,
                script_pointer: event.script_pointer.clone(),
            };
            ledger
                .validate_stored_intent(&intent, replay, None)
                .map_err(|err| err.to_string())?;
            replay.push(intent);
        }
        "intent.approved" | "intent.rejected" => {
            let position = find(replay)?;
            {
                let intent = &replay[position];
                if intent.status != Status::Pending {
                    return Err("decides an intent that was not pending".to_string());
                }
                if !event.role.can_decide() {
                    return Err(format!("was decided by the {} role", event.role));
                }
                if event.actor_id == intent.maker_id {
                    return Err("was decided by its maker".to_string());
                }
                if intent.kind.compliance_decides() && event.role != Role::Compliance {
                    return Err("needed a Compliance decision".to_string());
                }
                if event.kind == "intent.approved"
                    && intent
                        .connector
                        .as_deref()
                        .is_some_and(is_mint_explorer_connector)
                    && event.role != Role::Compliance
                {
                    return Err("mint explorer needed a Compliance decision".to_string());
                }
                if event.kind == "intent.approved" {
                    ledger
                        .validate_stored_intent(intent, replay, Some(&event.intent_id))
                        .map_err(|err| err.to_string())?;
                }
            }
            let intent = &mut replay[position];
            intent.status = if event.kind == "intent.approved" {
                Status::Approved
            } else {
                Status::Rejected
            };
        }
        "intent.executed" | "intent.failed" => {
            let position = find(replay)?;
            let intent = &mut replay[position];
            if intent.status != Status::Approved {
                return Err("records an outcome for an intent that was not approved".to_string());
            }
            if !event.role.can_record() {
                return Err(format!("was recorded by the {} role", event.role));
            }
            intent.status = if event.kind == "intent.executed" {
                Status::Executed
            } else {
                Status::Failed
            };
            intent.outcome_ref = event.vendor_decision_id.clone();
        }
        kind if is_observation_kind(kind) => {
            if !event.role.can_record() {
                return Err(format!("is an observation by the {} role", event.role));
            }
        }
        other => return Err(format!("has unknown kind `{other}`")),
    }
    Ok(())
}

fn require_alpha_for_connector(
    alpha_features: &BTreeSet<String>,
    connector: &str,
) -> Result<(), QuayError> {
    if let Some(feature) = connector_alpha_feature(connector)
        && !alpha_features.contains(feature)
    {
        return Err(QuayError::AlphaFeatureDisabled(feature));
    }
    Ok(())
}

fn require_alpha_for_destination(
    alpha_features: &BTreeSet<String>,
    destination: &str,
) -> Result<(), QuayError> {
    if let Some(feature) = destination_alpha_feature(destination)
        && !alpha_features.contains(feature)
    {
        return Err(QuayError::AlphaFeatureDisabled(feature));
    }
    Ok(())
}

fn check_field(
    kind: ActionKind,
    field: &'static str,
    needed: bool,
    present: bool,
) -> Result<(), QuayError> {
    match (needed, present) {
        (true, false) => Err(QuayError::MissingField { kind, field }),
        (false, true) => Err(QuayError::UnexpectedField { kind, field }),
        _ => Ok(()),
    }
}

fn intent_detail(intent: &Intent) -> String {
    let connector = intent.connector.as_deref().unwrap_or("");
    let unit = intent.unit.as_deref().unwrap_or("");
    let amount = intent.amount_minor.unwrap_or(0);
    match intent.kind.shape() {
        Shape::Bare => {
            if connector.is_empty() {
                intent.kind.to_string()
            } else {
                connector.to_string()
            }
        }
        Shape::Move => format!(
            "{connector}: {} {amount} {unit} to {}",
            intent.kind,
            intent.destination.as_deref().unwrap_or("")
        ),
        Shape::Unit => format!("{connector}: {} {unit}", intent.kind),
        Shape::Release => format!(
            "{connector}: release {amount} {unit} for {}",
            intent.subject.as_deref().unwrap_or("")
        ),
        Shape::Target => format!("{connector}: target {amount} {unit}"),
    }
}

fn is_subject(value: &str) -> bool {
    (1..=64).contains(&value.len())
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | ':' | '-'))
}

fn is_observation_kind(kind: &str) -> bool {
    OBSERVATION_PREFIXES.iter().any(|prefix| {
        kind.strip_prefix(prefix).is_some_and(|name| {
            !name.is_empty()
                && name
                    .chars()
                    .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
        })
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn intent_to_request(intent: &Intent) -> IntentRequest {
    IntentRequest {
        kind: intent.kind,
        connector: intent.connector.clone(),
        vendor_decision_id: intent.vendor_decision_id.clone(),
        member_data: None,
        network: intent.network,
        device_class: intent.device_class.clone(),
        sink_class: intent.sink_class,
        script_pointer: intent.script_pointer.clone(),
    }
}

/// `quay export --ledger <ledger.json>`
pub fn export_command<I, S>(args: I) -> Result<String, QuayError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let path = ledger_path("export", args)?;
    let ledger = Ledger::load(path)?;
    ledger.verify()?;
    ledger.export_evidence_json()
}

/// `quay verify --ledger <ledger.json>`
pub fn verify_command<I, S>(args: I) -> Result<String, QuayError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let path = ledger_path("verify", args)?;
    let report = Ledger::load(path)?.verify()?;
    serde_json::to_string_pretty(&report).map_err(|err| QuayError::Ledger(err.to_string()))
}

/// `quay approvals --ledger <ledger.json>`. Verifies the ledger first, so a
/// tampered file never yields approvals.
pub fn approvals_command<I, S>(args: I) -> Result<String, QuayError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let path = ledger_path("approvals", args)?;
    let ledger = Ledger::load(path)?;
    ledger.verify()?;
    ledger.approvals_json()
}

pub fn run_command<I, S>(args: I) -> Result<String, QuayError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args
        .into_iter()
        .map(|arg| arg.as_ref().to_string())
        .collect();
    match args.first().map(String::as_str) {
        Some("export") => export_command(&args),
        Some("verify") => verify_command(&args),
        Some("approvals") => approvals_command(&args),
        _ => Err(QuayError::Ledger(usage())),
    }
}

fn ledger_path<I, S>(command: &str, args: I) -> Result<String, QuayError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args
        .into_iter()
        .map(|arg| arg.as_ref().to_string())
        .collect();
    let mut ledger_path: Option<String> = None;
    let mut saw_command = false;
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if !saw_command && arg == command {
            saw_command = true;
            index += 1;
            continue;
        }
        if let Some(path) = arg.strip_prefix("--ledger=") {
            ledger_path = Some(path.to_string());
            index += 1;
            continue;
        }
        if arg == "--ledger" {
            let path = args
                .get(index + 1)
                .ok_or_else(|| QuayError::Ledger(usage()))?;
            ledger_path = Some(path.clone());
            index += 2;
            continue;
        }
        return Err(QuayError::Ledger(usage()));
    }
    if !saw_command {
        return Err(QuayError::Ledger(usage()));
    }
    ledger_path.ok_or_else(|| QuayError::Ledger(usage()))
}

fn usage() -> String {
    "usage: quay <export|verify|approvals> --ledger <ledger.json>".to_string()
}

fn normalized(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

pub fn actor(id: &str, role: Role) -> Actor {
    Actor {
        id: id.to_string(),
        role,
    }
}
