use std::str::FromStr;
use std::sync::Arc;

use cdk::mint::Mint;
use cdk::nuts::CurrencyUnit;
use cdk_common::QuoteId;
use cdk_common::nuts::{MeltQuoteState, MintQuoteState};
use mint_core::config::{DestinationRole, OnchainConfig};
use mint_core::controls::{MintControl, pending_mint_controls};
use mint_core::{
    AlphaLocks, AlphaStatus, ChainSource, DestinationName, Door, LedgerStore, MintdConfig, Unit,
    connectors, now_rfc3339, unix_now,
};
use quay::{ActionKind, Outcome};
use serde::Serialize;
use tokio::sync::Mutex;

use crate::build::{BuiltMint, build_mint};
use crate::doors::{BalanceSource, JournalDoor, till_descriptors, till_watcher};
use crate::error::MintdError;
use crate::gatekeeper::Gatekeeper;
use crate::store::{BindingDirection, BindingState, EnclosureStore, Halt};

pub const STABLE_CHANNELS: &str = quay::ALPHA_STABLE_CHANNELS;
pub const PQSB: &str = quay::ALPHA_PQSB;

/// The running enclosed mint: CDK, the enclosure store, the gatekeeper, and
/// the doors, wired to one Quay ledger.
pub struct EnclosedMint {
    pub config: Arc<MintdConfig>,
    pub mint: Arc<Mint>,
    pub store: Arc<EnclosureStore>,
    pub ledger: LedgerStore,
    pub gate: Gatekeeper,
    pub doors: Vec<Arc<JournalDoor>>,
    pub alpha: AlphaStatus,
    pub alpha_pqsb: AlphaStatus,
    /// Present only when the feature is compiled in and all three locks are
    /// set. It refuses every call in this release.
    #[cfg(feature = "alpha-stable-channels")]
    pub stable_door: Option<Arc<crate::doors::stable_channels::StableChannelsDoor>>,
    #[allow(dead_code)]
    built: BuiltMint,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SweepReport {
    pub closed: Vec<String>,
    pub expired: Vec<String>,
    pub returned: Vec<String>,
    pub paid: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UnitStatus {
    pub unit: String,
    pub halted: bool,
    pub halts: Vec<Halt>,
    pub active_keyset: Option<String>,
    pub inactive_keysets: Vec<String>,
    pub last_rotation: Option<u64>,
    pub rotation_due: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DoorStatus {
    pub connector: String,
    pub unit: String,
    pub balance: Option<u64>,
    pub expected: Option<u64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MintStatus {
    pub network: String,
    pub alpha_stable_channels: &'static str,
    pub alpha_pqsb: &'static str,
    pub units: Vec<UnitStatus>,
    pub doors: Vec<DoorStatus>,
    pub open_operations: usize,
}

/// Checks the three Stable Channels locks against this build, this config,
/// and the loaded profile.
pub fn stable_channel_locks(config: &MintdConfig, profile_enabled: bool) -> AlphaLocks {
    AlphaLocks {
        feature: STABLE_CHANNELS,
        compiled: cfg!(feature = "alpha-stable-channels"),
        runtime: config.alpha.stable_channels,
        profile: profile_enabled,
    }
}

/// Checks the three PQSB vault locks against this build, this config, and
/// the loaded profile.
pub fn pqsb_locks(config: &MintdConfig, profile_enabled: bool) -> AlphaLocks {
    AlphaLocks {
        feature: PQSB,
        compiled: cfg!(feature = "alpha-pqsb"),
        runtime: config.alpha.pqsb,
        profile: profile_enabled,
    }
}

fn alpha_label(status: AlphaStatus) -> &'static str {
    match status {
        AlphaStatus::Off => "off",
        AlphaStatus::Armed => "armed (inactive)",
    }
}

impl EnclosedMint {
    /// Starts the mint. Refuses to start if the node is on another chain or
    /// on mainnet, if the Quay ledger is missing or does not verify, or if
    /// an alpha feature was requested without all of its locks.
    pub async fn start(
        config: MintdConfig,
        chain: Arc<dyn ChainSource>,
    ) -> Result<Arc<Self>, MintdError> {
        let reported = chain.chain_name().await?;
        config.network.check_node_chain(&reported)?;

        let ledger = LedgerStore::open(&config.quay.ledger, config.quay.service_id.clone());
        let profile = ledger.read()?;
        let alpha =
            stable_channel_locks(&config, profile.alpha_enabled(STABLE_CHANNELS)).check()?;
        let alpha_pqsb = pqsb_locks(&config, profile.alpha_enabled(PQSB)).check()?;
        if !config.pqsb_destination_names().is_empty() {
            let _ = config.pqsb_vault_destinations()?;
        }
        for unit in &config.mint.units {
            if !profile.units().contains(unit.as_str()) {
                return Err(MintdError::Invalid(format!(
                    "unit `{unit}` is not in the Quay profile `{}`",
                    profile.profile_name()
                )));
            }
        }
        for name in config.destinations.keys() {
            if !profile.destinations().contains(name) {
                return Err(MintdError::Invalid(format!(
                    "destination `{name}` is not in the Quay profile `{}`",
                    profile.profile_name()
                )));
            }
        }

        let built = build_mint(&config).await?;
        let store = Arc::new(EnclosureStore::open(&config.enclosure_db_path())?);
        let config = Arc::new(config);
        let gate = Gatekeeper::new(config.clone(), ledger.clone(), store.clone());
        let doors = Self::doors(&config, &built, &store, &ledger, chain.clone())?;
        #[cfg(feature = "alpha-stable-channels")]
        let stable_door = (alpha == AlphaStatus::Armed).then(|| {
            Arc::new(crate::doors::stable_channels::StableChannelsDoor::new(
                Unit::from_str(quay::UNIT_USD).unwrap_or_else(|_| Unit::sat()),
                None,
            ))
        });
        Ok(Arc::new(Self {
            config,
            mint: built.mint.clone(),
            store,
            ledger,
            gate,
            doors,
            alpha,
            alpha_pqsb,
            #[cfg(feature = "alpha-stable-channels")]
            stable_door,
            built,
        }))
    }

    fn doors(
        config: &MintdConfig,
        built: &BuiltMint,
        store: &Arc<EnclosureStore>,
        ledger: &LedgerStore,
        chain: Arc<dyn ChainSource>,
    ) -> Result<Vec<Arc<JournalDoor>>, MintdError> {
        let _ = built;
        let mut doors = Vec::new();
        let mut vaults: Vec<DestinationName> = config
            .vault_destinations()
            .into_iter()
            .map(|(name, _, _)| name)
            .collect();
        vaults.extend(config.pqsb_destination_names());
        for unit in config
            .mint
            .units
            .iter()
            .filter(|unit| !unit.is_alpha_reserved())
        {
            let lightning_balance = match &config.lightning {
                #[cfg(feature = "ldk")]
                mint_core::config::LightningConfig::Ldk { .. } => built
                    .ldk
                    .clone()
                    .map(BalanceSource::Ldk)
                    .unwrap_or(BalanceSource::Journal),
                _ => BalanceSource::Journal,
            };
            doors.push(Arc::new(JournalDoor::new(
                connectors::LIGHTNING,
                unit.clone(),
                store.clone(),
                ledger.clone(),
                Vec::new(),
                lightning_balance,
            )));
            if let Some(onchain) = &config.onchain {
                let balance = match onchain {
                    OnchainConfig::Fake => BalanceSource::Journal,
                    OnchainConfig::Bdk {
                        mnemonic_file,
                        watch_from_height,
                        ..
                    } => {
                        let text = std::fs::read_to_string(mnemonic_file)?;
                        let mnemonic = bip39::Mnemonic::from_str(text.trim())
                            .map_err(|err| MintdError::Invalid(err.to_string()))?;
                        let (receive, change) = till_descriptors(&mnemonic, config.network)?;
                        BalanceSource::Watched {
                            watcher: Arc::new(Mutex::new(till_watcher(
                                &receive,
                                &change,
                                100,
                                *watch_from_height,
                            )?)),
                            chain: chain.clone(),
                        }
                    }
                };
                doors.push(Arc::new(JournalDoor::new(
                    connectors::ONCHAIN,
                    unit.clone(),
                    store.clone(),
                    ledger.clone(),
                    vaults.clone(),
                    balance,
                )));
            }
        }
        Ok(doors)
    }

    pub fn door(&self, connector: &str, unit: &str) -> Option<&Arc<JournalDoor>> {
        self.doors
            .iter()
            .find(|door| door.connector() == connector && door.unit().as_str() == unit)
    }

    /// Carries out approved halts, resumes, and keyset rotations, and opens
    /// outgoing slots for approved till sweeps. Returns what it did.
    pub async fn sync_controls(&self) -> Result<Vec<String>, MintdError> {
        let ledger = self.ledger.read()?;
        let mut done = Vec::new();
        for control in pending_mint_controls(&ledger) {
            let at = now_rfc3339();
            let served = self
                .config
                .mint
                .units
                .iter()
                .any(|unit| Some(unit.as_str()) == control_unit(&control));
            if !served {
                self.ledger
                    .record_outcome(control.intent_id(), Outcome::Failed, None, &at)?;
                done.push(format!("{}: unit not served", control.intent_id()));
                continue;
            }
            match &control {
                MintControl::Halt { unit, intent_id } => {
                    self.store.add_halt(&Halt {
                        unit: unit.clone(),
                        source: intent_id.clone(),
                        reason: "approved issuance-halt intent".to_string(),
                        created_at: unix_now(),
                    })?;
                    self.ledger.record_outcome(
                        intent_id,
                        Outcome::Executed,
                        Some(&format!("halted:{unit}")),
                        &at,
                    )?;
                    done.push(format!("{intent_id}: halted {unit}"));
                }
                MintControl::Resume { unit, intent_id } => {
                    self.store.clear_halts(unit)?;
                    self.ledger.record_outcome(
                        intent_id,
                        Outcome::Executed,
                        Some(&format!("resumed:{unit}")),
                        &at,
                    )?;
                    done.push(format!("{intent_id}: resumed {unit}"));
                }
                MintControl::RotateKeyset { unit, intent_id } => {
                    match self.rotate_keyset(unit).await {
                        Ok(keyset) => {
                            self.store.set_rotation(unit, unix_now())?;
                            self.ledger.record_outcome(
                                intent_id,
                                Outcome::Executed,
                                Some(&keyset),
                                &at,
                            )?;
                            done.push(format!("{intent_id}: rotated {unit} to {keyset}"));
                        }
                        Err(err) => {
                            tracing::warn!("keyset rotation for {unit} failed: {err}");
                            self.ledger
                                .record_outcome(intent_id, Outcome::Failed, None, &at)?;
                            done.push(format!("{intent_id}: rotation failed"));
                        }
                    }
                }
            }
        }

        for intent in ledger.approvals() {
            if intent.kind != ActionKind::TillSweep {
                continue;
            }
            let (Some(destination), Some(unit), Some(amount)) = (
                intent.destination.as_deref(),
                intent.unit.as_deref(),
                intent.amount_minor,
            ) else {
                continue;
            };
            if self.store.slot(&intent.id)?.is_some() {
                continue;
            }
            let Ok(destination) = destination.parse::<DestinationName>() else {
                continue;
            };
            if let Some(door) = self.door(connectors::ONCHAIN, unit) {
                match door
                    .request_outgoing(&destination, amount, &intent.id)
                    .await
                {
                    Ok(_) => done.push(format!("{}: opened slot to {destination}", intent.id)),
                    Err(err) => tracing::warn!("till sweep {} not opened: {err}", intent.id),
                }
            }
        }

        self.note_rotation_due()?;
        Ok(done)
    }

    async fn rotate_keyset(&self, unit: &str) -> Result<String, MintdError> {
        let currency =
            CurrencyUnit::from_str(unit).map_err(|err| MintdError::Invalid(err.to_string()))?;
        let active = self
            .mint
            .get_active_keysets()
            .get(&currency)
            .copied()
            .ok_or_else(|| MintdError::Invalid(format!("no active keyset for {unit}")))?;
        let info = self
            .mint
            .get_keyset_info(&active)
            .ok_or_else(|| MintdError::Invalid(format!("keyset {active} has no info")))?;
        let rotated = self
            .mint
            .rotate_keyset(
                currency,
                info.amounts.clone(),
                info.input_fee_ppk,
                true,
                None,
            )
            .await?;
        Ok(rotated.id.to_string())
    }

    fn note_rotation_due(&self) -> Result<(), MintdError> {
        for unit in self.unit_statuses_quick()? {
            if unit.rotation_due {
                let day = unix_now() / 86_400;
                if self
                    .store
                    .note_once(&format!("rotation-due:{}:{day}", unit.unit), unix_now())?
                {
                    self.ledger.record_observation(
                        "mint.keyset_rotation_due",
                        &format!("{} keyset is past its rotation date", unit.unit),
                        unit.active_keyset.as_deref(),
                        &now_rfc3339(),
                    )?;
                }
            }
        }
        Ok(())
    }

    /// Closes what has sat open past the reserve-close deadline: paid mint
    /// quotes that never issued go back to their core operation, stuck or
    /// failed melts return their notes, and unpaid quotes expire.
    pub async fn sweep(&self) -> Result<SweepReport, MintdError> {
        self.sweep_older_than(self.config.mint.reserve_close_after_secs)
            .await
    }

    pub async fn sweep_older_than(&self, age_secs: u64) -> Result<SweepReport, MintdError> {
        let now = unix_now();
        let mut report = SweepReport::default();
        let localstore = self.mint.localstore();
        for binding in self.store.bindings(Some(BindingState::Open))? {
            if now.saturating_sub(binding.created_at) < age_secs {
                continue;
            }
            let Ok(quote_id) = QuoteId::from_str(&binding.quote_id) else {
                continue;
            };
            match binding.direction {
                BindingDirection::In => {
                    let _ = self.mint.check_mint_quote(&quote_id).await;
                    let Some(quote) = localstore.get_mint_quote(&quote_id).await? else {
                        continue;
                    };
                    let paid = quote.amount_paid().value();
                    let issued = quote.amount_issued().value();
                    if paid > issued {
                        self.store
                            .settle(&binding.quote_id, BindingState::Closed, 0, now)?;
                        self.ledger.record_observation(
                            "mint.reserve_closed",
                            &format!(
                                "quote {} paid {} {} but issued {issued}; returned to the core operation",
                                binding.quote_id, paid, binding.unit
                            ),
                            Some(&binding.operation_id),
                            &now_rfc3339(),
                        )?;
                        report.closed.push(binding.operation_id);
                    } else if quote.state() == MintQuoteState::Unpaid {
                        self.store
                            .settle(&binding.quote_id, BindingState::Expired, 0, now)?;
                        report.expired.push(binding.operation_id);
                    }
                }
                BindingDirection::Out => {
                    let _ = self.mint.check_melt_quote(&quote_id).await;
                    let Some(quote) = localstore.get_melt_quote(&quote_id).await? else {
                        continue;
                    };
                    match quote.state {
                        MeltQuoteState::Paid => {
                            let amount = binding.amount.unwrap_or(0);
                            // No change outputs are visible here, so the fee
                            // cannot be split from the amount.
                            self.settle_paid_melt(
                                &binding,
                                amount,
                                0,
                                quote.payment_proof.as_deref(),
                            )?;
                            report.paid.push(binding.operation_id);
                        }
                        MeltQuoteState::Unpaid | MeltQuoteState::Failed => {
                            self.store
                                .settle(&binding.quote_id, BindingState::Returned, 0, now)?;
                            if let Some(intent) = binding.movement_intent.as_deref() {
                                self.store.close_slot(intent, "returned")?;
                            }
                            self.ledger.record_observation(
                                "mint.melt_returned",
                                &format!(
                                    "melt quote {} did not pay; its notes stay with the desk",
                                    binding.quote_id
                                ),
                                Some(&binding.operation_id),
                                &now_rfc3339(),
                            )?;
                            report.returned.push(binding.operation_id);
                        }
                        MeltQuoteState::Pending | MeltQuoteState::Unknown => {
                            if self
                                .store
                                .note_once(&format!("melt-stuck:{}", binding.quote_id), now)?
                            {
                                self.ledger.record_observation(
                                    "mint.melt_stuck",
                                    &format!("melt quote {} is still pending", binding.quote_id),
                                    Some(&binding.operation_id),
                                    &now_rfc3339(),
                                )?;
                            }
                        }
                    }
                }
            }
        }
        Ok(report)
    }

    /// Records a paid melt: settles the binding, writes the door journal,
    /// and records the outcome of any release or till sweep it carried.
    pub fn settle_paid_melt(
        &self,
        binding: &crate::store::Binding,
        amount: u64,
        fee: u64,
        proof: Option<&str>,
    ) -> Result<(), MintdError> {
        let now = unix_now();
        self.store
            .settle(&binding.quote_id, BindingState::Paid, amount, now)?;
        let destination = binding.movement_intent.as_deref().and_then(|intent| {
            self.store
                .slot(intent)
                .ok()
                .flatten()
                .map(|slot| slot.destination)
        });
        self.store.journal(
            crate::doors::connector_for_method(&binding.method),
            &binding.unit,
            "out",
            &binding.quote_id,
            amount,
            fee,
            Some(&binding.operation_id),
            destination.as_deref(),
            now,
        )?;
        let at = now_rfc3339();
        let reference = proof.unwrap_or(&binding.quote_id);
        if let Some(intent) = binding.release_intent.as_deref() {
            self.record_if_approved(intent, Some(&binding.quote_id), &at)?;
        }
        if let Some(intent) = binding.movement_intent.as_deref() {
            self.store.close_slot(intent, "paid")?;
            self.record_if_approved(intent, Some(reference), &at)?;
        }
        Ok(())
    }

    /// Records an issuance: settles the binding, writes the door journal,
    /// and records the outcome of any release it used.
    pub fn settle_issue(
        &self,
        binding: &crate::store::Binding,
        amount: u64,
    ) -> Result<(), MintdError> {
        let now = unix_now();
        self.store
            .settle(&binding.quote_id, BindingState::Issued, amount, now)?;
        self.store.journal(
            crate::doors::connector_for_method(&binding.method),
            &binding.unit,
            "in",
            &binding.quote_id,
            amount,
            0,
            Some(&binding.operation_id),
            None,
            now,
        )?;
        let at = now_rfc3339();
        if let Some(intent) = binding.release_intent.as_deref() {
            self.record_if_approved(intent, Some(&binding.quote_id), &at)?;
        }
        if let Some(intent) = binding.movement_intent.as_deref() {
            self.ledger.record_observation(
                "mint.refill_issued",
                &format!("{amount} {} issued to the treasury desk", binding.unit),
                Some(intent),
                &at,
            )?;
        }
        Ok(())
    }

    fn record_if_approved(
        &self,
        intent_id: &str,
        reference: Option<&str>,
        at: &str,
    ) -> Result<(), MintdError> {
        let ledger = self.ledger.read()?;
        if ledger
            .intent(intent_id)
            .is_some_and(|intent| intent.status == quay::Status::Approved)
        {
            self.ledger
                .record_outcome(intent_id, Outcome::Executed, reference, at)?;
        }
        Ok(())
    }

    /// Fail-closed halt from the auditor. Only an approved issuance-resume
    /// intent clears it.
    pub fn auto_halt(
        &self,
        unit: &str,
        reason: &str,
        reference: Option<&str>,
    ) -> Result<(), MintdError> {
        let unit: Unit = unit
            .parse()
            .map_err(|_| MintdError::Invalid(format!("unit `{unit}` is malformed")))?;
        if !self.config.mint.units.contains(&unit) {
            return Err(MintdError::Invalid(format!("unit `{unit}` is not served")));
        }
        self.store.add_halt(&Halt {
            unit: unit.to_string(),
            source: "auditor".to_string(),
            reason: reason.to_string(),
            created_at: unix_now(),
        })?;
        self.ledger.record_observation(
            "mint.auto_halt",
            &format!("{unit} halted: {reason}"),
            reference,
            &now_rfc3339(),
        )?;
        Ok(())
    }

    fn unit_statuses_quick(&self) -> Result<Vec<UnitStatus>, MintdError> {
        let keysets = self.mint.keysets();
        let rotation_secs = u64::from(self.config.mint.keyset_rotation_days) * 86_400;
        let mut statuses = Vec::new();
        for unit in &self.config.mint.units {
            let halts = self.store.halts(unit.as_str())?;
            let mut active = None;
            let mut inactive = Vec::new();
            for keyset in keysets
                .keysets
                .iter()
                .filter(|keyset| keyset.unit.to_string() == unit.as_str())
            {
                if keyset.active {
                    active = Some(keyset.id.to_string());
                } else {
                    inactive.push(keyset.id.to_string());
                }
            }
            let last_rotation = self.store.last_rotation(unit.as_str())?;
            let since = last_rotation.unwrap_or_else(|| {
                active
                    .as_deref()
                    .and_then(|id| cdk::nuts::Id::from_str(id).ok())
                    .and_then(|id| self.mint.get_keyset_info(&id))
                    .map(|info| info.valid_from)
                    .unwrap_or_else(unix_now)
            });
            statuses.push(UnitStatus {
                unit: unit.to_string(),
                halted: !halts.is_empty(),
                halts,
                active_keyset: active,
                inactive_keysets: inactive,
                last_rotation,
                rotation_due: rotation_secs > 0 && unix_now().saturating_sub(since) > rotation_secs,
            });
        }
        Ok(statuses)
    }

    pub async fn status(&self) -> Result<MintStatus, MintdError> {
        let mut doors = Vec::new();
        for door in &self.doors {
            let (balance, error) = match door.balance().await {
                Ok(balance) => (Some(balance), None),
                Err(err) => (None, Some(err.to_string())),
            };
            doors.push(DoorStatus {
                connector: door.connector().to_string(),
                unit: door.unit().to_string(),
                balance,
                expected: door.expected_balance().ok(),
                error,
            });
        }
        Ok(MintStatus {
            network: self.config.network.to_string(),
            alpha_stable_channels: alpha_label(self.alpha),
            alpha_pqsb: alpha_label(self.alpha_pqsb),
            units: self.unit_statuses_quick()?,
            doors,
            open_operations: self.store.bindings(Some(BindingState::Open))?.len(),
        })
    }

    /// The mint's own LDK node id, when the Lightning door is LDK.
    pub fn lightning_node_id(&self) -> Option<String> {
        #[cfg(feature = "ldk")]
        {
            self.built
                .ldk
                .as_ref()
                .map(|node| node.node().node_id().to_string())
        }
        #[cfg(not(feature = "ldk"))]
        {
            None
        }
    }

    /// Stops CDK and its payment backends, including any LDK node.
    pub async fn shutdown(&self) -> Result<(), MintdError> {
        self.mint.stop().await?;
        Ok(())
    }

    /// The till destination name, when the config has one.
    pub fn till_name(&self) -> Option<DestinationName> {
        self.config.till_destination()
    }

    pub fn is_vault(&self, name: &str) -> bool {
        self.config
            .destinations
            .get(name)
            .is_some_and(|destination| destination.role == DestinationRole::Vault)
    }
}

fn control_unit(control: &MintControl) -> Option<&str> {
    match control {
        MintControl::Halt { unit, .. }
        | MintControl::Resume { unit, .. }
        | MintControl::RotateKeyset { unit, .. } => Some(unit),
    }
}
