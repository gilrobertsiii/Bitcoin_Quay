use std::sync::Arc;

use axum::http::StatusCode;
use mint_core::config::{DeskConfig, VaultKind};
use mint_core::controls::{Admission, admit};
use mint_core::{
    LabNetwork, LedgerStore, MintdConfig, OperationId, PqsbLockIndex, WatchedDescriptor,
    now_rfc3339, pays_pqsb, unix_now,
};
use quay::{ActionKind, Intent, Ledger, Status};
use serde::Serialize;

use crate::store::{Binding, BindingDirection, BindingState, EnclosureStore};

pub const METHOD_BOLT11: &str = "bolt11";
pub const METHOD_BOLT12: &str = "bolt12";
pub const METHOD_ONCHAIN: &str = "onchain";

/// Why the enclosure refused a request. Every refusal names its rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "refusal", rename_all = "snake_case")]
pub enum Refusal {
    Unauthorized,
    MissingOperationId,
    BadOperationId {
        value: String,
    },
    UnknownUnit {
        unit: String,
    },
    Halted {
        unit: String,
    },
    ThresholdHold {
        operation_id: String,
        amount: u64,
        threshold: u64,
    },
    OperationReused {
        operation_id: String,
    },
    NotTreasury {
        desk: String,
    },
    NoApprovedMovement {
        intent_id: String,
    },
    WrongDestination {
        detail: String,
    },
    AmountMismatch {
        expected: u64,
        got: u64,
    },
    UnknownQuote,
    WrongDesk,
    QuoteSettled {
        state: BindingState,
    },
    MethodNotAllowed {
        method: String,
    },
    AlphaInactive {
        feature: String,
        unit: String,
    },
    BatchRefused,
    BadRequest {
        detail: String,
    },
    Internal {
        detail: String,
    },
}

impl Refusal {
    pub fn status(&self) -> StatusCode {
        match self {
            Refusal::Unauthorized => StatusCode::UNAUTHORIZED,
            Refusal::UnknownQuote => StatusCode::NOT_FOUND,
            Refusal::WrongDesk
            | Refusal::NotTreasury { .. }
            | Refusal::NoApprovedMovement { .. }
            | Refusal::WrongDestination { .. }
            | Refusal::ThresholdHold { .. } => StatusCode::FORBIDDEN,
            Refusal::Halted { .. } | Refusal::AlphaInactive { .. } => {
                StatusCode::SERVICE_UNAVAILABLE
            }
            Refusal::OperationReused { .. } | Refusal::QuoteSettled { .. } => StatusCode::CONFLICT,
            Refusal::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
            _ => StatusCode::BAD_REQUEST,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Refusal::Unauthorized => "unauthorized",
            Refusal::MissingOperationId => "missing_operation_id",
            Refusal::BadOperationId { .. } => "bad_operation_id",
            Refusal::UnknownUnit { .. } => "unknown_unit",
            Refusal::Halted { .. } => "issuance_halted",
            Refusal::ThresholdHold { .. } => "threshold_hold",
            Refusal::OperationReused { .. } => "operation_reused",
            Refusal::NotTreasury { .. } => "not_treasury",
            Refusal::NoApprovedMovement { .. } => "no_approved_movement",
            Refusal::WrongDestination { .. } => "wrong_destination",
            Refusal::AmountMismatch { .. } => "amount_mismatch",
            Refusal::UnknownQuote => "unknown_quote",
            Refusal::WrongDesk => "wrong_desk",
            Refusal::QuoteSettled { .. } => "quote_settled",
            Refusal::MethodNotAllowed { .. } => "method_not_allowed",
            Refusal::AlphaInactive { .. } => "alpha_inactive",
            Refusal::BatchRefused => "batch_refused",
            Refusal::BadRequest { .. } => "bad_request",
            Refusal::Internal { .. } => "internal",
        }
    }

    pub fn detail(&self) -> String {
        match self {
            Refusal::Unauthorized => "a desk service token is required".to_string(),
            Refusal::MissingOperationId => {
                "quote requests need an X-Quay-Operation-Id header from the core".to_string()
            }
            Refusal::BadOperationId { value } => format!("operation id `{value}` is malformed"),
            Refusal::UnknownUnit { unit } => format!("unit `{unit}` is not served by this mint"),
            Refusal::Halted { unit } => format!("issuance of `{unit}` is halted"),
            Refusal::ThresholdHold {
                operation_id,
                amount,
                threshold,
            } => format!(
                "operation {operation_id} for {amount} is over the {threshold} threshold and waits for a Compliance release"
            ),
            Refusal::OperationReused { operation_id } => {
                format!("operation {operation_id} already has a quote")
            }
            Refusal::NotTreasury { desk } => {
                format!("desk `{desk}` is not a treasury desk; on-chain quotes are treasury-only")
            }
            Refusal::NoApprovedMovement { intent_id } => {
                format!("`{intent_id}` is not an approved treasury intent for this move")
            }
            Refusal::WrongDestination { detail } => detail.clone(),
            Refusal::AmountMismatch { expected, got } => {
                format!("the approved amount is {expected}, this request moves {got}")
            }
            Refusal::UnknownQuote => "this quote was not created through the enclosure".to_string(),
            Refusal::WrongDesk => "this quote belongs to another desk".to_string(),
            Refusal::QuoteSettled { state } => format!("this quote is already {state:?}"),
            Refusal::MethodNotAllowed { method } => {
                format!("payment method `{method}` is not served by the enclosure")
            }
            Refusal::AlphaInactive { feature, unit } => {
                format!("unit `{unit}` belongs to the `{feature}` alpha door, which is not active")
            }
            Refusal::BatchRefused => {
                "batch minting is refused so each quote maps to one operation".to_string()
            }
            Refusal::BadRequest { detail } | Refusal::Internal { detail } => detail.clone(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuoteAdmission {
    pub release_intent: Option<String>,
    pub movement_intent: Option<String>,
    pub expected_amount: Option<u64>,
}

/// The enclosure's policy. It reads the Quay ledger on every decision, so a
/// release or a halt takes effect on the next request.
#[derive(Debug, Clone)]
pub struct Gatekeeper {
    config: Arc<MintdConfig>,
    ledger: LedgerStore,
    store: Arc<EnclosureStore>,
}

impl Gatekeeper {
    pub fn new(config: Arc<MintdConfig>, ledger: LedgerStore, store: Arc<EnclosureStore>) -> Self {
        Self {
            config,
            ledger,
            store,
        }
    }

    pub fn authorize(&self, token: &str) -> Option<&DeskConfig> {
        let holders = self
            .config
            .desks
            .iter()
            .map(|desk| (desk.name.as_str(), desk.token_sha256.as_str()));
        let name = mint_core::tokens::match_token(token, holders)?;
        self.config.desk(name)
    }

    pub fn operation_id(&self, header: Option<&str>) -> Result<OperationId, Refusal> {
        let value = header.ok_or(Refusal::MissingOperationId)?.trim();
        value.parse().map_err(|_| Refusal::BadOperationId {
            value: value.to_string(),
        })
    }

    fn ledger(&self) -> Result<Ledger, Refusal> {
        self.ledger.read().map_err(|err| Refusal::Internal {
            detail: format!("Quay ledger: {err}"),
        })
    }

    fn check_unit(&self, unit: &str) -> Result<(), Refusal> {
        if unit == quay::UNIT_USD {
            return Err(Refusal::AlphaInactive {
                feature: quay::ALPHA_STABLE_CHANNELS.to_string(),
                unit: unit.to_string(),
            });
        }
        if self
            .config
            .mint
            .units
            .iter()
            .any(|known| known.as_str() == unit)
        {
            Ok(())
        } else {
            Err(Refusal::UnknownUnit {
                unit: unit.to_string(),
            })
        }
    }

    fn check_not_halted(&self, unit: &str) -> Result<(), Refusal> {
        match self.store.is_halted(unit) {
            Ok(false) => Ok(()),
            Ok(true) => Err(Refusal::Halted {
                unit: unit.to_string(),
            }),
            Err(err) => Err(Refusal::Internal {
                detail: err.to_string(),
            }),
        }
    }

    fn check_unused(&self, operation_id: &OperationId) -> Result<(), Refusal> {
        match self.store.binding_by_operation(operation_id.as_str()) {
            Ok(None) => Ok(()),
            Ok(Some(_)) => Err(Refusal::OperationReused {
                operation_id: operation_id.to_string(),
            }),
            Err(err) => Err(Refusal::Internal {
                detail: err.to_string(),
            }),
        }
    }

    fn threshold(
        &self,
        ledger: &Ledger,
        unit: &str,
        amount: u64,
        operation_id: &str,
    ) -> Result<Option<String>, Refusal> {
        match admit(ledger, unit, amount, operation_id) {
            Admission::Allowed => Ok(None),
            Admission::Released { intent_id } => Ok(Some(intent_id)),
            Admission::Held { threshold } => {
                self.note_hold(operation_id, unit, amount, threshold);
                Err(Refusal::ThresholdHold {
                    operation_id: operation_id.to_string(),
                    amount,
                    threshold,
                })
            }
        }
    }

    fn note_hold(&self, operation_id: &str, unit: &str, amount: u64, threshold: u64) {
        let key = format!("hold:{operation_id}:{amount}");
        if self.store.note_once(&key, unix_now()).unwrap_or(false) {
            let detail = format!("{amount} {unit} over the {threshold} threshold");
            if let Err(err) = self.ledger.record_observation(
                "mint.threshold_hold",
                &detail,
                Some(operation_id),
                &now_rfc3339(),
            ) {
                tracing::warn!("could not record threshold hold for {operation_id}: {err}");
            }
        }
    }

    fn approved_movement(
        &self,
        ledger: &Ledger,
        desk: &DeskConfig,
        intent_id: &str,
        kind: ActionKind,
        unit: &str,
    ) -> Result<Intent, Refusal> {
        if !desk.treasury {
            return Err(Refusal::NotTreasury {
                desk: desk.name.to_string(),
            });
        }
        let intent = mint_core::controls::approved_movement(ledger, intent_id, kind)
            .cloned()
            .ok_or_else(|| Refusal::NoApprovedMovement {
                intent_id: intent_id.to_string(),
            })?;
        if intent.unit.as_deref() != Some(unit) {
            return Err(Refusal::NoApprovedMovement {
                intent_id: intent_id.to_string(),
            });
        }
        Ok(intent)
    }

    /// A desk asks for a mint quote (value coming in).
    pub fn admit_mint_quote(
        &self,
        desk: &DeskConfig,
        operation_id: &OperationId,
        method: &str,
        unit: &str,
        amount: Option<u64>,
    ) -> Result<QuoteAdmission, Refusal> {
        self.check_unit(unit)?;
        self.check_not_halted(unit)?;
        self.check_unused(operation_id)?;
        let ledger = self.ledger()?;
        match method {
            METHOD_ONCHAIN => {
                // On-chain value comes in only as a vault rebalance, carried by
                // the treasury desk under the approved intent's id.
                let intent = self.approved_movement(
                    &ledger,
                    desk,
                    operation_id.as_str(),
                    ActionKind::VaultRebalance,
                    unit,
                )?;
                let till =
                    self.config
                        .till_destination()
                        .ok_or_else(|| Refusal::WrongDestination {
                            detail: "no till destination is configured".to_string(),
                        })?;
                if intent.destination.as_deref() != Some(till.as_str()) {
                    return Err(Refusal::WrongDestination {
                        detail: format!(
                            "intent {} pays `{}`, not the till `{till}`",
                            intent.id,
                            intent.destination.as_deref().unwrap_or("")
                        ),
                    });
                }
                Ok(QuoteAdmission {
                    movement_intent: Some(intent.id),
                    expected_amount: intent.amount_minor,
                    ..QuoteAdmission::default()
                })
            }
            METHOD_BOLT11 | METHOD_BOLT12 => {
                let release_intent = match amount {
                    Some(amount) => self.threshold(&ledger, unit, amount, operation_id.as_str())?,
                    None => None,
                };
                Ok(QuoteAdmission {
                    release_intent,
                    expected_amount: amount,
                    ..QuoteAdmission::default()
                })
            }
            other => Err(Refusal::MethodNotAllowed {
                method: other.to_string(),
            }),
        }
    }

    fn owned_open_binding(
        &self,
        desk: &DeskConfig,
        quote_id: &str,
        direction: BindingDirection,
    ) -> Result<Binding, Refusal> {
        let binding = self
            .store
            .binding_by_quote(quote_id)
            .map_err(|err| Refusal::Internal {
                detail: err.to_string(),
            })?
            .ok_or(Refusal::UnknownQuote)?;
        if binding.direction != direction {
            return Err(Refusal::UnknownQuote);
        }
        if binding.desk != desk.name.as_str() {
            return Err(Refusal::WrongDesk);
        }
        if binding.state != BindingState::Open {
            return Err(Refusal::QuoteSettled {
                state: binding.state,
            });
        }
        Ok(binding)
    }

    /// A desk asks the mint to issue notes against a paid mint quote.
    pub fn admit_mint(
        &self,
        desk: &DeskConfig,
        quote_id: &str,
        amount: u64,
    ) -> Result<Binding, Refusal> {
        let mut binding = self.owned_open_binding(desk, quote_id, BindingDirection::In)?;
        self.check_not_halted(&binding.unit)?;
        let ledger = self.ledger()?;
        if let Some(intent_id) = binding.movement_intent.as_deref() {
            let intent = ledger
                .intent(intent_id)
                .ok_or_else(|| Refusal::NoApprovedMovement {
                    intent_id: intent_id.to_string(),
                })?;
            if !matches!(intent.status, Status::Approved | Status::Executed) {
                return Err(Refusal::NoApprovedMovement {
                    intent_id: intent_id.to_string(),
                });
            }
            if let Some(expected) = intent.amount_minor
                && amount > expected
            {
                return Err(Refusal::AmountMismatch {
                    expected,
                    got: amount,
                });
            }
            return Ok(binding);
        }
        if binding.release_intent.is_none() {
            let total = binding.settled_amount.saturating_add(amount);
            if let Some(intent_id) =
                self.threshold(&ledger, &binding.unit, total, &binding.operation_id)?
            {
                self.store
                    .set_release(quote_id, &intent_id)
                    .map_err(|err| Refusal::Internal {
                        detail: err.to_string(),
                    })?;
                binding.release_intent = Some(intent_id);
            }
        }
        Ok(binding)
    }

    /// A desk asks for a melt quote (value going out).
    pub fn admit_melt_quote(
        &self,
        desk: &DeskConfig,
        operation_id: &OperationId,
        method: &str,
        unit: &str,
        request: &str,
        amount: Option<u64>,
    ) -> Result<QuoteAdmission, Refusal> {
        self.check_unit(unit)?;
        self.check_not_halted(unit)?;
        self.check_unused(operation_id)?;
        let ledger = self.ledger()?;
        match method {
            METHOD_ONCHAIN => {
                // On-chain value leaves only as a till sweep to a named vault.
                let intent = self.approved_movement(
                    &ledger,
                    desk,
                    operation_id.as_str(),
                    ActionKind::TillSweep,
                    unit,
                )?;
                let destination = intent.destination.clone().unwrap_or_default();
                let slot_open = self
                    .store
                    .slot(&intent.id)
                    .ok()
                    .flatten()
                    .is_some_and(|slot| slot.state == "open");
                if !slot_open {
                    return Err(Refusal::NoApprovedMovement {
                        intent_id: intent.id,
                    });
                }
                if !self.pays_named_vault(&destination, request)? {
                    return Err(Refusal::WrongDestination {
                        detail: format!(
                            "the request does not pay an address of vault `{destination}`"
                        ),
                    });
                }
                if let (Some(expected), Some(got)) = (intent.amount_minor, amount)
                    && expected != got
                {
                    return Err(Refusal::AmountMismatch { expected, got });
                }
                Ok(QuoteAdmission {
                    movement_intent: Some(intent.id),
                    expected_amount: intent.amount_minor,
                    ..QuoteAdmission::default()
                })
            }
            METHOD_BOLT11 | METHOD_BOLT12 => Ok(QuoteAdmission::default()),
            other => Err(Refusal::MethodNotAllowed {
                method: other.to_string(),
            }),
        }
    }

    /// A desk asks the mint to pay out a melt quote.
    pub fn admit_melt(&self, desk: &DeskConfig, quote_id: &str) -> Result<Binding, Refusal> {
        let mut binding = self.owned_open_binding(desk, quote_id, BindingDirection::Out)?;
        self.check_not_halted(&binding.unit)?;
        let ledger = self.ledger()?;
        if let Some(intent_id) = binding.movement_intent.as_deref() {
            mint_core::controls::approved_movement(&ledger, intent_id, ActionKind::TillSweep)
                .ok_or_else(|| Refusal::NoApprovedMovement {
                    intent_id: intent_id.to_string(),
                })?;
            return Ok(binding);
        }
        if binding.release_intent.is_none() {
            let amount = binding.amount.unwrap_or(0);
            if let Some(intent_id) =
                self.threshold(&ledger, &binding.unit, amount, &binding.operation_id)?
            {
                self.store
                    .set_release(quote_id, &intent_id)
                    .map_err(|err| Refusal::Internal {
                        detail: err.to_string(),
                    })?;
                binding.release_intent = Some(intent_id);
            }
        }
        Ok(binding)
    }
}

impl Gatekeeper {
    fn pays_named_vault(&self, destination: &str, request: &str) -> Result<bool, Refusal> {
        if let Some(kind) = self.config.destinations.get(destination).map(|d| d.kind) {
            match kind {
                VaultKind::Pqsb => {
                    let inventories =
                        self.config
                            .pqsb_vault_destinations()
                            .map_err(|err| Refusal::Internal {
                                detail: err.to_string(),
                            })?;
                    let Some((_, index)) = inventories
                        .into_iter()
                        .find(|(name, _)| name.as_str() == destination)
                    else {
                        return Err(Refusal::WrongDestination {
                            detail: format!("`{destination}` is not a vault destination"),
                        });
                    };
                    let spent = self.pqsb_used_scripts(&index, self.config.network);
                    Ok(pays_pqsb(&index, &spent, request, self.config.network))
                }
                VaultKind::Descriptor => {
                    let vault = self
                        .config
                        .vault_destinations()
                        .into_iter()
                        .find(|(name, _, _)| name.as_str() == destination)
                        .ok_or_else(|| Refusal::WrongDestination {
                            detail: format!("`{destination}` is not a vault destination"),
                        })?;
                    Ok(pays_vault(&vault.1, vault.2, request))
                }
            }
        } else {
            Err(Refusal::WrongDestination {
                detail: format!("`{destination}` is not a vault destination"),
            })
        }
    }

    fn pqsb_used_scripts(
        &self,
        index: &PqsbLockIndex,
        network: LabNetwork,
    ) -> std::collections::HashSet<bitcoin::ScriptBuf> {
        let mut spent = index.funded_scripts();
        if let Ok(bindings) = self.store.bindings(None) {
            for binding in bindings {
                if let Some(address) = mint_core::pqsb::parse_address(&binding.request, network)
                    && index.is_lock_script(&address.script_pubkey())
                {
                    spent.insert(address.script_pubkey());
                }
            }
        }
        spent
    }
}

/// True when `request` is one of the vault's first `lookahead` addresses.
pub fn pays_vault(vault: &WatchedDescriptor, lookahead: u32, request: &str) -> bool {
    let Ok(address) = request
        .trim()
        .parse::<bitcoin::Address<bitcoin::address::NetworkUnchecked>>()
    else {
        return false;
    };
    let Ok(address) = address.require_network(vault.network().bitcoin()) else {
        return false;
    };
    vault
        .index_of(&address.script_pubkey(), lookahead)
        .is_some()
}
