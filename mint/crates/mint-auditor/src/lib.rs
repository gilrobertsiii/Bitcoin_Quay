//! The auditor reads the mint's books without write access, compares them
//! with what backs them, and reports. It is the Taler auditor's job applied
//! to the enclosed mint: it does not trust the mint to be honest.
//!
//! Inputs:
//! - the CDK mint database and the enclosure database, opened read-only
//! - door balances from the mint's admin API, with the read-only token
//! - watch-only vault balances and spends, from the node
//! - the core bank's totals report
//! - the Quay ledger

use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use mint_core::{ChainSource, LedgerStore, MintdConfig, ScriptWatcher, now_rfc3339, unix_now};
use quay::{ActionKind, Ledger, Status};
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::sync::Mutex;

#[derive(Debug, Error)]
pub enum AuditError {
    #[error("database {path}: {source}")]
    Db {
        path: String,
        #[source]
        source: rusqlite::Error,
    },
    #[error(transparent)]
    Ledger(#[from] mint_core::LedgerStoreError),
    #[error(transparent)]
    Chain(#[from] mint_core::ChainError),
    #[error(transparent)]
    Descriptor(#[from] mint_core::DescriptorError),
    #[error("mint admin API: {0}")]
    Admin(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

/// The core bank's report to the auditor: totals only, no members.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreTotals {
    pub unit: String,
    pub member_liabilities_minor: u64,
    /// Credited receives minus settled payments.
    pub net_settled_minor: i64,
    /// Receives the mint closed back to the core.
    pub closed_minor: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeysetLine {
    pub id: String,
    pub unit: String,
    pub active: bool,
    pub valid_from: u64,
    pub issued: u64,
    pub redeemed: u64,
}

impl KeysetLine {
    pub fn outstanding(&self) -> u64 {
        self.issued.saturating_sub(self.redeemed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MintQuoteLine {
    pub id: String,
    pub unit: String,
    pub paid: u64,
    pub issued: u64,
    pub created: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct MintBooks {
    pub keysets: Vec<KeysetLine>,
    pub mint_quotes: Vec<MintQuoteLine>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindingLine {
    pub quote_id: String,
    pub operation_id: String,
    pub unit: String,
    pub direction: String,
    pub state: String,
    pub settled_amount: u64,
    pub movement_intent: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct EnclosureBooks {
    pub bindings: Vec<BindingLine>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoorLine {
    pub connector: String,
    pub unit: String,
    pub balance: Option<u64>,
    pub expected: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Backing {
    pub doors: Vec<DoorLine>,
    pub vault_sat: u64,
    /// Transactions that spent a vault output.
    pub vault_spends: Vec<String>,
}

impl Backing {
    pub fn till(&self, unit: &str) -> u64 {
        self.doors
            .iter()
            .filter(|door| door.unit == unit)
            .filter_map(|door| door.balance)
            .sum()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "category", rename_all = "snake_case")]
pub enum Finding {
    NotesExceedBacking {
        unit: String,
        notes: u64,
        backing: u64,
    },
    QuotePaidNotIssued {
        quote_id: String,
        paid: u64,
        issued: u64,
        age_secs: u64,
    },
    VaultMovementWithoutIntent {
        txid: String,
    },
    PqsbAddressReuse {
        label: String,
    },
    DoorBalanceMismatch {
        connector: String,
        balance: u64,
        expected: u64,
    },
    CoreTotalMismatch {
        unit: String,
        field: &'static str,
        core: i64,
        mint: i64,
    },
    KeysetNotesUnreturned {
        keyset: String,
        outstanding: u64,
    },
}

impl Finding {
    pub fn category(&self) -> &'static str {
        match self {
            Finding::NotesExceedBacking { .. } => "notes_exceed_backing",
            Finding::QuotePaidNotIssued { .. } => "quote_paid_not_issued",
            Finding::VaultMovementWithoutIntent { .. } => "vault_movement_without_intent",
            Finding::PqsbAddressReuse { .. } => "pqsb_address_reuse",
            Finding::DoorBalanceMismatch { .. } => "door_balance_mismatch",
            Finding::CoreTotalMismatch { .. } => "core_total_mismatch",
            Finding::KeysetNotesUnreturned { .. } => "keyset_notes_unreturned",
        }
    }

    fn detail(&self) -> String {
        match self {
            Finding::NotesExceedBacking {
                unit,
                notes,
                backing,
            } => format!("{unit}: {notes} in notes against {backing} of backing"),
            Finding::QuotePaidNotIssued {
                quote_id,
                paid,
                issued,
                age_secs,
            } => format!("quote {quote_id} paid {paid}, issued {issued}, open {age_secs}s"),
            Finding::VaultMovementWithoutIntent { txid } => {
                format!("vault spend {txid} has no executed rebalance intent")
            }
            Finding::PqsbAddressReuse { label } => {
                format!("pqsb lock {label} was funded again after a spend; locks are one-time")
            }
            Finding::DoorBalanceMismatch {
                connector,
                balance,
                expected,
            } => format!("{connector} holds {balance}, its journal expects {expected}"),
            Finding::CoreTotalMismatch {
                unit,
                field,
                core,
                mint,
            } => format!("{unit} {field}: core reports {core}, mint books show {mint}"),
            Finding::KeysetNotesUnreturned {
                keyset,
                outstanding,
            } => format!("inactive keyset {keyset} still has {outstanding} outstanding"),
        }
    }

    fn reference(&self) -> Option<&str> {
        match self {
            Finding::QuotePaidNotIssued { quote_id, .. } => Some(quote_id),
            Finding::VaultMovementWithoutIntent { txid } => Some(txid),
            Finding::PqsbAddressReuse { label } => Some(label),
            Finding::KeysetNotesUnreturned { keyset, .. } => Some(keyset),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AuditReport {
    pub at: String,
    pub unit: String,
    pub notes_outstanding: u64,
    pub till_backing: u64,
    pub vault_backing: u64,
    pub keysets: Vec<KeysetLine>,
    pub doors: Vec<DoorLine>,
    pub findings: Vec<Finding>,
    pub halted: bool,
    /// Partner core report when `mint-auditor` was given `--core-totals`. Echoed
    /// on export for examiners; `member_liabilities_minor` is not equated to notes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub core_totals: Option<CoreTotals>,
    pub notice: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pqsb: Option<PqsbLocksExport>,
}

/// Examiner fields for a PQSB vault. One-time locks; not a quantum attestation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PqsbLocksExport {
    pub destination: String,
    pub lock_count: usize,
    pub unspent: usize,
    pub level: u8,
    pub layout: String,
    pub one_time: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migration_intent_id: Option<String>,
}

impl AuditReport {
    pub fn is_clean(&self) -> bool {
        self.findings.is_empty()
    }
}

pub const NOTICE: &str = "Control design only. This export describes how the mint's books reconcile; it is not an audit opinion or a certification.";

fn open_read_only(path: &Path) -> Result<Connection, AuditError> {
    Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|source| AuditError::Db {
        path: path.display().to_string(),
        source,
    })
}

fn db_err(path: &Path) -> impl Fn(rusqlite::Error) -> AuditError + '_ {
    move |source| AuditError::Db {
        path: path.display().to_string(),
        source,
    }
}

fn to_u64(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

/// Reads keysets, issued and redeemed totals, and mint quotes from CDK's
/// database without write access.
pub fn read_mint_books(path: &Path) -> Result<MintBooks, AuditError> {
    let conn = open_read_only(path)?;
    let err = db_err(path);
    let mut statement = conn
        .prepare(
            "SELECT k.id, k.unit, k.active, k.valid_from,
                    COALESCE(a.total_issued, 0), COALESCE(a.total_redeemed, 0)
             FROM keyset k LEFT JOIN keyset_amounts a ON a.keyset_id = k.id
             ORDER BY k.valid_from, k.id",
        )
        .map_err(&err)?;
    let keysets = statement
        .query_map([], |row| {
            Ok(KeysetLine {
                id: row.get(0)?,
                unit: row.get::<_, String>(1)?.to_lowercase(),
                active: row.get(2)?,
                valid_from: to_u64(row.get(3)?),
                issued: to_u64(row.get(4)?),
                redeemed: to_u64(row.get(5)?),
            })
        })
        .map_err(&err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(&err)?;
    let mut statement = conn
        .prepare("SELECT id, unit, amount_paid, amount_issued, created_time FROM mint_quote ORDER BY created_time")
        .map_err(&err)?;
    let mint_quotes = statement
        .query_map([], |row| {
            Ok(MintQuoteLine {
                id: row.get(0)?,
                unit: row.get::<_, String>(1)?.to_lowercase(),
                paid: to_u64(row.get(2)?),
                issued: to_u64(row.get(3)?),
                created: to_u64(row.get(4)?),
            })
        })
        .map_err(&err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(&err)?;
    Ok(MintBooks {
        keysets,
        mint_quotes,
    })
}

/// Reads the enclosure's operation bindings without write access.
pub fn read_enclosure_books(path: &Path) -> Result<EnclosureBooks, AuditError> {
    let conn = open_read_only(path)?;
    let err = db_err(path);
    let mut statement = conn
        .prepare(
            "SELECT quote_id, operation_id, unit, direction, state, settled_amount, movement_intent
             FROM bindings ORDER BY created_at, quote_id",
        )
        .map_err(&err)?;
    let bindings = statement
        .query_map([], |row| {
            Ok(BindingLine {
                quote_id: row.get(0)?,
                operation_id: row.get(1)?,
                unit: row.get(2)?,
                direction: row.get(3)?,
                state: row.get(4)?,
                settled_amount: to_u64(row.get(5)?),
                movement_intent: row.get(6)?,
            })
        })
        .map_err(&err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(&err)?;
    Ok(EnclosureBooks { bindings })
}

/// The reconciliation itself, with every input supplied, so it can be
/// tested without a running mint.
#[allow(clippy::too_many_arguments)]
pub fn reconcile(
    unit: &str,
    mint: &MintBooks,
    enclosure: &EnclosureBooks,
    backing: &Backing,
    ledger: &Ledger,
    pending_vault_txids: &[String],
    core: Option<&CoreTotals>,
    now: u64,
    grace_secs: u64,
) -> AuditReport {
    let mut findings = Vec::new();
    let keysets: Vec<KeysetLine> = mint
        .keysets
        .iter()
        .filter(|keyset| keyset.unit == unit)
        .cloned()
        .collect();
    let notes: u64 = keysets.iter().map(KeysetLine::outstanding).sum();
    let till = backing.till(unit);
    let vault = backing.vault_sat;
    if notes > till.saturating_add(vault) {
        findings.push(Finding::NotesExceedBacking {
            unit: unit.to_string(),
            notes,
            backing: till + vault,
        });
    }

    let closed: HashSet<&str> = enclosure
        .bindings
        .iter()
        .filter(|binding| binding.state == "closed")
        .map(|binding| binding.quote_id.as_str())
        .collect();
    for quote in mint.mint_quotes.iter().filter(|quote| quote.unit == unit) {
        let age = now.saturating_sub(quote.created);
        if quote.paid > quote.issued && age > grace_secs && !closed.contains(quote.id.as_str()) {
            findings.push(Finding::QuotePaidNotIssued {
                quote_id: quote.id.clone(),
                paid: quote.paid,
                issued: quote.issued,
                age_secs: age,
            });
        }
    }

    let explained: HashSet<String> = ledger
        .intents()
        .iter()
        .filter(|intent| {
            intent.kind == ActionKind::VaultRebalance && intent.status == Status::Executed
        })
        .filter_map(|intent| intent.outcome_ref.clone())
        .chain(pending_vault_txids.iter().cloned())
        .collect();
    for txid in &backing.vault_spends {
        if !explained.contains(txid) {
            findings.push(Finding::VaultMovementWithoutIntent { txid: txid.clone() });
        }
    }

    for door in backing.doors.iter().filter(|door| door.unit == unit) {
        if let (Some(balance), Some(expected)) = (door.balance, door.expected)
            && balance < expected
        {
            findings.push(Finding::DoorBalanceMismatch {
                connector: door.connector.clone(),
                balance,
                expected,
            });
        }
    }

    if let Some(core) = core.filter(|core| core.unit == unit) {
        let member_ops = enclosure
            .bindings
            .iter()
            .filter(|binding| binding.unit == unit && binding.movement_intent.is_none());
        let mut net: i64 = 0;
        let mut closed_total: i64 = 0;
        for binding in member_ops {
            let amount = i64::try_from(binding.settled_amount).unwrap_or(i64::MAX);
            match (binding.direction.as_str(), binding.state.as_str()) {
                ("in", "issued") => net += amount,
                ("out", "paid") => net -= amount,
                _ => {}
            }
        }
        for quote in mint
            .mint_quotes
            .iter()
            .filter(|quote| closed.contains(quote.id.as_str()))
        {
            closed_total += i64::try_from(quote.paid).unwrap_or(i64::MAX);
        }
        if core.net_settled_minor != net {
            findings.push(Finding::CoreTotalMismatch {
                unit: unit.to_string(),
                field: "net_settled_minor",
                core: core.net_settled_minor,
                mint: net,
            });
        }
        let core_closed = i64::try_from(core.closed_minor).unwrap_or(i64::MAX);
        if core_closed != closed_total {
            findings.push(Finding::CoreTotalMismatch {
                unit: unit.to_string(),
                field: "closed_minor",
                core: core_closed,
                mint: closed_total,
            });
        }
    }

    let rotated_at = keysets
        .iter()
        .filter(|keyset| keyset.active)
        .map(|keyset| keyset.valid_from)
        .max()
        .unwrap_or(0);
    for keyset in keysets.iter().filter(|keyset| !keyset.active) {
        if keyset.outstanding() > 0 && now.saturating_sub(rotated_at) > grace_secs {
            findings.push(Finding::KeysetNotesUnreturned {
                keyset: keyset.id.clone(),
                outstanding: keyset.outstanding(),
            });
        }
    }

    AuditReport {
        at: now_rfc3339(),
        unit: unit.to_string(),
        notes_outstanding: notes,
        till_backing: till,
        vault_backing: vault,
        keysets,
        doors: backing.doors.clone(),
        findings,
        halted: false,
        core_totals: core.filter(|report| report.unit == unit).cloned(),
        notice: NOTICE,
        pqsb: None,
    }
}

/// Talks to the mint's admin API with the read-only service token.
#[derive(Debug, Clone)]
pub struct MintAdmin {
    url: String,
    token: String,
    client: reqwest::Client,
}

#[derive(Debug, Deserialize)]
struct StatusDoor {
    connector: String,
    unit: String,
    balance: Option<u64>,
    expected: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct MintStatusReply {
    doors: Vec<StatusDoor>,
}

impl MintAdmin {
    pub fn new(url: impl Into<String>, token: impl Into<String>) -> Self {
        Self {
            url: url.into().trim_end_matches('/').to_string(),
            token: token.into(),
            client: reqwest::Client::new(),
        }
    }

    pub async fn doors(&self) -> Result<Vec<DoorLine>, AuditError> {
        let status: MintStatusReply = self
            .client
            .get(format!("{}/quay/v1/status", self.url))
            .bearer_auth(&self.token)
            .send()
            .await
            .map_err(|err| AuditError::Admin(err.to_string()))?
            .error_for_status()
            .map_err(|err| AuditError::Admin(err.to_string()))?
            .json()
            .await
            .map_err(|err| AuditError::Admin(err.to_string()))?;
        Ok(status
            .doors
            .into_iter()
            .map(|door| DoorLine {
                connector: door.connector,
                unit: door.unit,
                balance: door.balance,
                expected: door.expected,
            })
            .collect())
    }

    pub async fn auto_halt(
        &self,
        unit: &str,
        reason: &str,
        reference: Option<&str>,
    ) -> Result<(), AuditError> {
        self.client
            .post(format!("{}/quay/v1/auto-halt", self.url))
            .bearer_auth(&self.token)
            .json(&serde_json::json!({"unit": unit, "reason": reason, "reference": reference}))
            .send()
            .await
            .map_err(|err| AuditError::Admin(err.to_string()))?
            .error_for_status()
            .map_err(|err| AuditError::Admin(err.to_string()))?;
        Ok(())
    }
}

/// A running auditor over one mint.
pub struct Auditor {
    config: MintdConfig,
    ledger: LedgerStore,
    admin: MintAdmin,
    chain: Arc<dyn ChainSource>,
    vaults: Mutex<Vec<ScriptWatcher>>,
    pqsb: Vec<(mint_core::DestinationName, mint_core::PqsbLockIndex)>,
    grace_secs: u64,
}

impl Auditor {
    pub fn new(
        config: MintdConfig,
        service_id: &str,
        admin: MintAdmin,
        chain: Arc<dyn ChainSource>,
        grace_secs: u64,
    ) -> Result<Self, AuditError> {
        let mut vaults = Vec::new();
        for (name, descriptor, lookahead) in config.vault_destinations() {
            let mut watcher = ScriptWatcher::new(0);
            for (index, script) in descriptor.scripts(lookahead)? {
                watcher.track(script, format!("{name}:{index}"));
            }
            vaults.push(watcher);
        }
        let pqsb = config
            .pqsb_vault_destinations()
            .map_err(|err| AuditError::Admin(err.to_string()))?;
        for (name, index) in &pqsb {
            let mut watcher = ScriptWatcher::new(0);
            for (lock_index, script) in index
                .scripts()
                .map_err(|err| AuditError::Admin(err.to_string()))?
            {
                watcher.track(script, format!("{name}:{lock_index}"));
            }
            vaults.push(watcher);
        }
        Ok(Self {
            ledger: LedgerStore::open(&config.quay.ledger, service_id),
            config,
            admin,
            chain,
            vaults: Mutex::new(vaults),
            pqsb,
            grace_secs,
        })
    }

    async fn backing(&self) -> Result<Backing, AuditError> {
        let doors = self.admin.doors().await?;
        let mut vault_sat = 0;
        let mut vault_spends = Vec::new();
        for watcher in self.vaults.lock().await.iter_mut() {
            watcher.sync(self.chain.as_ref()).await?;
            vault_sat += watcher.balance_sat();
            vault_spends.extend(watcher.spending_txids().iter().map(ToString::to_string));
        }
        Ok(Backing {
            doors,
            vault_sat,
            vault_spends,
        })
    }

    /// Runs one reconciliation per unit. Records each finding in the Quay
    /// ledger, and halts issuance of any unit whose notes exceed backing.
    pub async fn run(
        &self,
        core: Option<&CoreTotals>,
        pending_vault_txids: &[String],
    ) -> Result<Vec<AuditReport>, AuditError> {
        let mint = read_mint_books(&self.config.mint_db_path())?;
        let enclosure = read_enclosure_books(&self.config.enclosure_db_path())?;
        let backing = self.backing().await?;
        let ledger = self.ledger.read()?;
        let mut reports = Vec::new();
        for unit in self
            .config
            .mint
            .units
            .iter()
            .filter(|unit| !unit.is_alpha_reserved())
        {
            let mut report = reconcile(
                unit.as_str(),
                &mint,
                &enclosure,
                &backing,
                &ledger,
                pending_vault_txids,
                core,
                unix_now(),
                self.grace_secs,
            );
            {
                let watchers = self.vaults.lock().await;
                let pqsb_names: HashSet<&str> =
                    self.pqsb.iter().map(|(name, _)| name.as_str()).collect();
                for watcher in watchers.iter() {
                    for label in watcher.reused_labels() {
                        let dest = label.split(':').next().unwrap_or("");
                        if pqsb_names.contains(dest) {
                            report.findings.push(Finding::PqsbAddressReuse { label });
                        }
                    }
                }
                if unit.as_str() == "sat" {
                    report.pqsb = self.pqsb_export(watchers.as_slice(), &ledger);
                }
            }
            let at = now_rfc3339();
            for finding in &report.findings {
                self.ledger.record_observation(
                    &format!("audit.{}", finding.category()),
                    &finding.detail(),
                    finding.reference(),
                    &at,
                )?;
            }
            if report.is_clean() {
                self.ledger.record_observation(
                    "audit.clean",
                    &format!(
                        "{}: {} in notes, {} till, {} vault",
                        report.unit,
                        report.notes_outstanding,
                        report.till_backing,
                        report.vault_backing
                    ),
                    None,
                    &at,
                )?;
            }
            if let Some(Finding::NotesExceedBacking { notes, backing, .. }) = report
                .findings
                .iter()
                .find(|finding| matches!(finding, Finding::NotesExceedBacking { .. }))
            {
                self.admin
                    .auto_halt(
                        unit.as_str(),
                        &format!("notes {notes} exceed backing {backing}"),
                        None,
                    )
                    .await?;
                report.halted = true;
            }
            reports.push(report);
        }
        Ok(reports)
    }

    fn pqsb_export(&self, watchers: &[ScriptWatcher], ledger: &Ledger) -> Option<PqsbLocksExport> {
        let (name, index) = self.pqsb.first()?;
        let spent_labels: HashSet<String> = watchers
            .iter()
            .flat_map(|watcher| watcher.spends().iter().map(|spend| spend.label.clone()))
            .collect();
        let spent = (0..index.locks.len())
            .filter(|lock_index| spent_labels.contains(&format!("{name}:{lock_index}")))
            .count();
        let unspent = index.locks.len().saturating_sub(spent);
        let migration = ledger.intents().iter().find_map(|intent| {
            if matches!(intent.status, Status::Approved | Status::Executed)
                && (intent.connector.as_deref() == Some(mint_core::connectors::PQSB)
                    || intent.destination.as_deref() == Some(name.as_str()))
            {
                Some(intent.id.clone())
            } else {
                None
            }
        });
        Some(PqsbLocksExport {
            destination: name.to_string(),
            lock_count: index.locks.len(),
            unspent,
            level: index.level,
            layout: index.layout.as_str().to_string(),
            one_time: true,
            migration_intent_id: migration,
        })
    }
}

/// Writes the examiner export: every report, the ledger head, and a notice
/// that this is control design.
pub fn write_export(
    path: &Path,
    reports: &[AuditReport],
    ledger_head: Option<&str>,
) -> Result<(), AuditError> {
    let mut by_unit = BTreeMap::new();
    for report in reports {
        by_unit.insert(report.unit.clone(), report);
    }
    let body = serde_json::json!({
        "generated_at": now_rfc3339(),
        "notice": NOTICE,
        "ledger_head_hash": ledger_head,
        "units": by_unit,
    });
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(
        path,
        serde_json::to_string_pretty(&body).unwrap_or_default(),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use quay::Profile;

    fn ledger() -> Ledger {
        Ledger::from_profile(
            Profile::from_toml_str(
                r#"
name = "audit"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["vault_rebalance"]
connectors = ["bitvault-vault"]
destinations = ["till-onchain"]
units = ["sat"]
"#,
            )
            .expect("profile"),
        )
    }

    fn keyset(id: &str, active: bool, issued: u64, redeemed: u64) -> KeysetLine {
        KeysetLine {
            id: id.into(),
            unit: "sat".into(),
            active,
            valid_from: 1_000,
            issued,
            redeemed,
        }
    }

    fn door(balance: u64, expected: u64) -> DoorLine {
        DoorLine {
            connector: "ldk-lightning".into(),
            unit: "sat".into(),
            balance: Some(balance),
            expected: Some(expected),
        }
    }

    #[test]
    fn clean_books_reconcile() {
        let mint = MintBooks {
            keysets: vec![keyset("k1", true, 5_000, 1_000)],
            mint_quotes: vec![MintQuoteLine {
                id: "q1".into(),
                unit: "sat".into(),
                paid: 5_000,
                issued: 5_000,
                created: 1_000,
            }],
        };
        let backing = Backing {
            doors: vec![door(4_000, 4_000)],
            vault_sat: 100_000,
            vault_spends: vec![],
        };
        let report = reconcile(
            "sat",
            &mint,
            &EnclosureBooks::default(),
            &backing,
            &ledger(),
            &[],
            None,
            10_000,
            60,
        );
        assert!(report.is_clean(), "{:?}", report.findings);
        assert_eq!(report.notes_outstanding, 4_000);
    }

    #[test]
    fn each_category_is_detected() {
        let mint = MintBooks {
            keysets: vec![
                keyset("old", false, 3_000, 1_000),
                keyset("new", true, 500_000, 0),
            ],
            mint_quotes: vec![MintQuoteLine {
                id: "stuck".into(),
                unit: "sat".into(),
                paid: 2_000,
                issued: 0,
                created: 1_000,
            }],
        };
        let enclosure = EnclosureBooks {
            bindings: vec![BindingLine {
                quote_id: "q-member".into(),
                operation_id: "op-1".into(),
                unit: "sat".into(),
                direction: "in".into(),
                state: "issued".into(),
                settled_amount: 1_500,
                movement_intent: None,
            }],
        };
        let backing = Backing {
            doors: vec![door(900, 1_500)],
            vault_sat: 10_000,
            vault_spends: vec!["deadbeef".into()],
        };
        let core = CoreTotals {
            unit: "sat".into(),
            member_liabilities_minor: 1_000,
            net_settled_minor: 1_000,
            closed_minor: 0,
        };
        let report = reconcile(
            "sat",
            &mint,
            &enclosure,
            &backing,
            &ledger(),
            &[],
            Some(&core),
            10_000,
            60,
        );
        let categories: Vec<&str> = report.findings.iter().map(Finding::category).collect();
        for expected in [
            "notes_exceed_backing",
            "quote_paid_not_issued",
            "vault_movement_without_intent",
            "door_balance_mismatch",
            "core_total_mismatch",
            "keyset_notes_unreturned",
        ] {
            assert!(
                categories.contains(&expected),
                "missing {expected}: {categories:?}"
            );
        }

        let explained = reconcile(
            "sat",
            &mint,
            &enclosure,
            &backing,
            &ledger(),
            &["deadbeef".to_string()],
            None,
            10_000,
            60,
        );
        assert!(
            !explained
                .findings
                .iter()
                .any(|finding| finding.category() == "vault_movement_without_intent")
        );
    }

    fn fixture_core_totals(name: &str) -> CoreTotals {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/core-query")
            .join(name);
        let raw = std::fs::read_to_string(&path).unwrap_or_else(|err| {
            panic!("read fixture {}: {err}", path.display());
        });
        serde_json::from_str(&raw).unwrap_or_else(|err| {
            panic!("parse fixture {}: {err}", path.display());
        })
    }

    fn member_binding_net_1500() -> EnclosureBooks {
        EnclosureBooks {
            bindings: vec![BindingLine {
                quote_id: "q-member".into(),
                operation_id: "op-fixture-1".into(),
                unit: "sat".into(),
                direction: "in".into(),
                state: "issued".into(),
                settled_amount: 1_500,
                movement_intent: None,
            }],
        }
    }

    fn books_for_core_fixture() -> (MintBooks, Backing) {
        let mint = MintBooks {
            keysets: vec![keyset("k1", true, 5_000, 1_000)],
            mint_quotes: vec![],
        };
        let backing = Backing {
            doors: vec![door(4_000, 4_000)],
            vault_sat: 100_000,
            vault_spends: vec![],
        };
        (mint, backing)
    }

    #[test]
    fn core_query_fixture_match_has_no_core_mismatch() {
        let core = fixture_core_totals("totals.match.json");
        let (mint, backing) = books_for_core_fixture();
        let report = reconcile(
            "sat",
            &mint,
            &member_binding_net_1500(),
            &backing,
            &ledger(),
            &[],
            Some(&core),
            10_000,
            60,
        );
        assert!(
            !report
                .findings
                .iter()
                .any(|finding| finding.category() == "core_total_mismatch"),
            "{:?}",
            report.findings
        );
        assert_eq!(report.core_totals.as_ref(), Some(&core));
    }

    #[test]
    fn core_query_fixture_mismatch_surfaces_core_total_mismatch() {
        let core = fixture_core_totals("totals.mismatch.json");
        let (mint, backing) = books_for_core_fixture();
        let report = reconcile(
            "sat",
            &mint,
            &member_binding_net_1500(),
            &backing,
            &ledger(),
            &[],
            Some(&core),
            10_000,
            60,
        );
        let fields: Vec<&str> = report
            .findings
            .iter()
            .filter_map(|finding| match finding {
                Finding::CoreTotalMismatch { field, .. } => Some(*field),
                _ => None,
            })
            .collect();
        assert!(fields.contains(&"net_settled_minor"), "{fields:?}");
        assert!(fields.contains(&"closed_minor"), "{fields:?}");
    }

    #[test]
    fn pqsb_examiner_fields_are_one_time_and_not_an_attestation() {
        let export = PqsbLocksExport {
            destination: "vault-pqsb".into(),
            lock_count: 4,
            unspent: 3,
            level: 80,
            layout: "segwit-p2wsh-pins".into(),
            one_time: true,
            migration_intent_id: None,
        };
        assert!(export.one_time);
        let report = AuditReport {
            at: "2026-12-07T00:00:00Z".into(),
            unit: "sat".into(),
            notes_outstanding: 0,
            till_backing: 0,
            vault_backing: 0,
            keysets: vec![],
            doors: vec![],
            findings: vec![Finding::PqsbAddressReuse {
                label: "vault-pqsb:0".into(),
            }],
            halted: false,
            core_totals: None,
            notice: NOTICE,
            pqsb: Some(export),
        };
        assert_eq!(report.findings[0].category(), "pqsb_address_reuse");
        assert!(report.notice.contains("Control design only"));
        let json = serde_json::to_string(&report).expect("json");
        assert!(json.contains("one_time"));
        assert!(json.contains("vault-pqsb"));
        assert!(!json.contains("quantum-safe"));
    }
}
