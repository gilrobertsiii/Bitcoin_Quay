use std::path::Path;
use std::sync::Mutex;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::error::MintdError;

/// The enclosure's own records, kept beside CDK's database:
/// - bindings tie each CDK quote to one core operation id and one desk
/// - halts block issuance for a unit
/// - the door journal records what crossed each door
/// - outgoing slots are treasury moves an approved intent opened
/// - notices keep one observation per event from being written twice
#[derive(Debug)]
pub struct EnclosureStore {
    conn: Mutex<Connection>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BindingDirection {
    /// A mint quote: value comes in and notes are issued.
    In,
    /// A melt quote: notes are redeemed and value goes out.
    Out,
}

impl BindingDirection {
    fn as_str(self) -> &'static str {
        match self {
            BindingDirection::In => "in",
            BindingDirection::Out => "out",
        }
    }

    fn parse(value: &str) -> Self {
        if value == "out" {
            BindingDirection::Out
        } else {
            BindingDirection::In
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BindingState {
    /// Quote created; nothing settled yet.
    Open,
    /// Notes were issued against a paid mint quote.
    Issued,
    /// A melt paid out.
    Paid,
    /// A paid mint quote never issued and was closed back to its core
    /// operation by the sweeper.
    Closed,
    /// A melt failed or stalled and its notes were returned.
    Returned,
    /// The quote expired with nothing paid.
    Expired,
}

impl BindingState {
    fn as_str(self) -> &'static str {
        match self {
            BindingState::Open => "open",
            BindingState::Issued => "issued",
            BindingState::Paid => "paid",
            BindingState::Closed => "closed",
            BindingState::Returned => "returned",
            BindingState::Expired => "expired",
        }
    }

    fn parse(value: &str) -> Self {
        match value {
            "issued" => BindingState::Issued,
            "paid" => BindingState::Paid,
            "closed" => BindingState::Closed,
            "returned" => BindingState::Returned,
            "expired" => BindingState::Expired,
            _ => BindingState::Open,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub quote_id: String,
    pub operation_id: String,
    pub desk: String,
    pub unit: String,
    pub direction: BindingDirection,
    pub method: String,
    pub amount: Option<u64>,
    pub request: String,
    pub release_intent: Option<String>,
    pub movement_intent: Option<String>,
    pub state: BindingState,
    pub settled_amount: u64,
    /// For melts: the total of the notes the desk spent, so the fee can be
    /// worked out from the change.
    #[serde(default)]
    pub inputs_amount: u64,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Halt {
    pub unit: String,
    pub source: String,
    pub reason: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutgoingSlot {
    pub intent_id: String,
    pub connector: String,
    pub destination: String,
    pub unit: String,
    pub amount: u64,
    pub state: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub seq: u64,
    pub connector: String,
    pub unit: String,
    pub direction: String,
    pub reference: String,
    pub amount: u64,
    pub fee: u64,
    pub operation_id: Option<String>,
    pub destination: Option<String>,
    pub at: u64,
}

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS bindings (
    quote_id TEXT PRIMARY KEY,
    operation_id TEXT NOT NULL UNIQUE,
    desk TEXT NOT NULL,
    unit TEXT NOT NULL,
    direction TEXT NOT NULL,
    method TEXT NOT NULL,
    amount INTEGER,
    request TEXT NOT NULL,
    release_intent TEXT,
    movement_intent TEXT,
    state TEXT NOT NULL,
    settled_amount INTEGER NOT NULL DEFAULT 0,
    inputs_amount INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS halts (
    unit TEXT NOT NULL,
    source TEXT NOT NULL,
    reason TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (unit, source)
);
CREATE TABLE IF NOT EXISTS door_events (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    connector TEXT NOT NULL,
    unit TEXT NOT NULL,
    direction TEXT NOT NULL,
    reference TEXT NOT NULL,
    amount INTEGER NOT NULL,
    fee INTEGER NOT NULL DEFAULT 0,
    operation_id TEXT,
    destination TEXT,
    at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS outgoing_slots (
    intent_id TEXT PRIMARY KEY,
    connector TEXT NOT NULL,
    destination TEXT NOT NULL,
    unit TEXT NOT NULL,
    amount INTEGER NOT NULL,
    state TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS notices (
    key TEXT PRIMARY KEY,
    at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS keyset_rotations (
    unit TEXT PRIMARY KEY,
    rotated_at INTEGER NOT NULL
);
"#;

impl EnclosureStore {
    pub fn open(path: &Path) -> Result<Self, MintdError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        Self::from_connection(Connection::open(path)?)
    }

    pub fn in_memory() -> Result<Self, MintdError> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(conn: Connection) -> Result<Self, MintdError> {
        conn.execute_batch("PRAGMA journal_mode = WAL;")?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn insert_binding(&self, binding: &Binding) -> Result<(), MintdError> {
        let conn = self.conn();
        let inserted = conn.execute(
            "INSERT INTO bindings (quote_id, operation_id, desk, unit, direction, method, amount, request, release_intent, movement_intent, state, settled_amount, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                binding.quote_id,
                binding.operation_id,
                binding.desk,
                binding.unit,
                binding.direction.as_str(),
                binding.method,
                binding.amount.map(to_i64),
                binding.request,
                binding.release_intent,
                binding.movement_intent,
                binding.state.as_str(),
                to_i64(binding.settled_amount),
                to_i64(binding.created_at),
                to_i64(binding.updated_at),
            ],
        );
        match inserted {
            Ok(_) => Ok(()),
            Err(rusqlite::Error::SqliteFailure(err, _))
                if err.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                Err(MintdError::OperationReused(binding.operation_id.clone()))
            }
            Err(err) => Err(err.into()),
        }
    }

    pub fn binding_by_quote(&self, quote_id: &str) -> Result<Option<Binding>, MintdError> {
        self.query_one("SELECT * FROM bindings WHERE quote_id = ?1", quote_id)
    }

    pub fn binding_by_operation(&self, operation_id: &str) -> Result<Option<Binding>, MintdError> {
        self.query_one(
            "SELECT * FROM bindings WHERE operation_id = ?1",
            operation_id,
        )
    }

    fn query_one(&self, sql: &str, key: &str) -> Result<Option<Binding>, MintdError> {
        let conn = self.conn();
        Ok(conn
            .query_row(sql, params![key], row_to_binding)
            .optional()?)
    }

    pub fn bindings(&self, state: Option<BindingState>) -> Result<Vec<Binding>, MintdError> {
        let conn = self.conn();
        let mut statement = match state {
            Some(_) => conn
                .prepare("SELECT * FROM bindings WHERE state = ?1 ORDER BY created_at, quote_id")?,
            None => conn.prepare("SELECT * FROM bindings ORDER BY created_at, quote_id")?,
        };
        let rows = match state {
            Some(state) => statement.query_map(params![state.as_str()], row_to_binding)?,
            None => statement.query_map([], row_to_binding)?,
        };
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn settle(
        &self,
        quote_id: &str,
        state: BindingState,
        settled_amount: u64,
        at: u64,
    ) -> Result<(), MintdError> {
        self.conn().execute(
            "UPDATE bindings SET state = ?2, settled_amount = settled_amount + ?3, updated_at = ?4 WHERE quote_id = ?1",
            params![quote_id, state.as_str(), to_i64(settled_amount), to_i64(at)],
        )?;
        Ok(())
    }

    pub fn set_inputs(&self, quote_id: &str, inputs_amount: u64) -> Result<(), MintdError> {
        self.conn().execute(
            "UPDATE bindings SET inputs_amount = ?2 WHERE quote_id = ?1",
            params![quote_id, to_i64(inputs_amount)],
        )?;
        Ok(())
    }

    pub fn set_release(&self, quote_id: &str, intent_id: &str) -> Result<(), MintdError> {
        self.conn().execute(
            "UPDATE bindings SET release_intent = ?2 WHERE quote_id = ?1",
            params![quote_id, intent_id],
        )?;
        Ok(())
    }

    pub fn add_halt(&self, halt: &Halt) -> Result<(), MintdError> {
        self.conn().execute(
            "INSERT INTO halts (unit, source, reason, created_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (unit, source) DO UPDATE SET reason = excluded.reason",
            params![halt.unit, halt.source, halt.reason, to_i64(halt.created_at)],
        )?;
        Ok(())
    }

    /// Clears every halt on a unit, manual and automatic alike. Only an
    /// approved issuance-resume intent calls this.
    pub fn clear_halts(&self, unit: &str) -> Result<usize, MintdError> {
        Ok(self
            .conn()
            .execute("DELETE FROM halts WHERE unit = ?1", params![unit])?)
    }

    pub fn halts(&self, unit: &str) -> Result<Vec<Halt>, MintdError> {
        let conn = self.conn();
        let mut statement =
            conn.prepare("SELECT unit, source, reason, created_at FROM halts WHERE unit = ?1 ORDER BY created_at")?;
        let rows = statement.query_map(params![unit], |row| {
            Ok(Halt {
                unit: row.get(0)?,
                source: row.get(1)?,
                reason: row.get(2)?,
                created_at: from_i64(row.get(3)?),
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn is_halted(&self, unit: &str) -> Result<bool, MintdError> {
        Ok(!self.halts(unit)?.is_empty())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn journal(
        &self,
        connector: &str,
        unit: &str,
        direction: &str,
        reference: &str,
        amount: u64,
        fee: u64,
        operation_id: Option<&str>,
        destination: Option<&str>,
        at: u64,
    ) -> Result<(), MintdError> {
        self.conn().execute(
            "INSERT INTO door_events (connector, unit, direction, reference, amount, fee, operation_id, destination, at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                connector,
                unit,
                direction,
                reference,
                to_i64(amount),
                to_i64(fee),
                operation_id,
                destination,
                to_i64(at)
            ],
        )?;
        Ok(())
    }

    pub fn journal_entries(
        &self,
        connector: &str,
        after_seq: u64,
        limit: u32,
    ) -> Result<Vec<JournalEntry>, MintdError> {
        let conn = self.conn();
        let mut statement = conn.prepare(
            "SELECT seq, connector, unit, direction, reference, amount, fee, operation_id, destination, at
             FROM door_events WHERE connector = ?1 AND seq > ?2 ORDER BY seq LIMIT ?3",
        )?;
        let rows = statement.query_map(params![connector, to_i64(after_seq), limit], |row| {
            Ok(JournalEntry {
                seq: from_i64(row.get(0)?),
                connector: row.get(1)?,
                unit: row.get(2)?,
                direction: row.get(3)?,
                reference: row.get(4)?,
                amount: from_i64(row.get(5)?),
                fee: from_i64(row.get(6)?),
                operation_id: row.get(7)?,
                destination: row.get(8)?,
                at: from_i64(row.get(9)?),
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Credits minus debits and fees on one door, per the journal.
    pub fn journal_net(&self, connector: &str) -> Result<u64, MintdError> {
        let conn = self.conn();
        let (credits, debits): (i64, i64) = conn.query_row(
            "SELECT
                COALESCE(SUM(CASE WHEN direction = 'in' THEN amount ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN direction = 'out' THEN amount + fee ELSE 0 END), 0)
             FROM door_events WHERE connector = ?1",
            params![connector],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        Ok(from_i64(credits).saturating_sub(from_i64(debits)))
    }

    pub fn open_slot(&self, slot: &OutgoingSlot) -> Result<bool, MintdError> {
        let inserted = self.conn().execute(
            "INSERT OR IGNORE INTO outgoing_slots (intent_id, connector, destination, unit, amount, state, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                slot.intent_id,
                slot.connector,
                slot.destination,
                slot.unit,
                to_i64(slot.amount),
                slot.state,
                to_i64(slot.created_at)
            ],
        )?;
        Ok(inserted == 1)
    }

    pub fn slot(&self, intent_id: &str) -> Result<Option<OutgoingSlot>, MintdError> {
        let conn = self.conn();
        Ok(conn
            .query_row(
                "SELECT intent_id, connector, destination, unit, amount, state, created_at FROM outgoing_slots WHERE intent_id = ?1",
                params![intent_id],
                |row| {
                    Ok(OutgoingSlot {
                        intent_id: row.get(0)?,
                        connector: row.get(1)?,
                        destination: row.get(2)?,
                        unit: row.get(3)?,
                        amount: from_i64(row.get(4)?),
                        state: row.get(5)?,
                        created_at: from_i64(row.get(6)?),
                    })
                },
            )
            .optional()?)
    }

    pub fn close_slot(&self, intent_id: &str, state: &str) -> Result<(), MintdError> {
        self.conn().execute(
            "UPDATE outgoing_slots SET state = ?2 WHERE intent_id = ?1",
            params![intent_id, state],
        )?;
        Ok(())
    }

    /// Records a notice key once. Returns false if it was already recorded.
    pub fn note_once(&self, key: &str, at: u64) -> Result<bool, MintdError> {
        let inserted = self.conn().execute(
            "INSERT OR IGNORE INTO notices (key, at) VALUES (?1, ?2)",
            params![key, to_i64(at)],
        )?;
        Ok(inserted == 1)
    }

    pub fn last_rotation(&self, unit: &str) -> Result<Option<u64>, MintdError> {
        let conn = self.conn();
        Ok(conn
            .query_row(
                "SELECT rotated_at FROM keyset_rotations WHERE unit = ?1",
                params![unit],
                |row| row.get::<_, i64>(0),
            )
            .optional()?
            .map(from_i64))
    }

    pub fn set_rotation(&self, unit: &str, at: u64) -> Result<(), MintdError> {
        self.conn().execute(
            "INSERT INTO keyset_rotations (unit, rotated_at) VALUES (?1, ?2)
             ON CONFLICT (unit) DO UPDATE SET rotated_at = excluded.rotated_at",
            params![unit, to_i64(at)],
        )?;
        Ok(())
    }
}

fn row_to_binding(row: &rusqlite::Row<'_>) -> rusqlite::Result<Binding> {
    Ok(Binding {
        quote_id: row.get("quote_id")?,
        operation_id: row.get("operation_id")?,
        desk: row.get("desk")?,
        unit: row.get("unit")?,
        direction: BindingDirection::parse(&row.get::<_, String>("direction")?),
        method: row.get("method")?,
        amount: row.get::<_, Option<i64>>("amount")?.map(from_i64),
        request: row.get("request")?,
        release_intent: row.get("release_intent")?,
        movement_intent: row.get("movement_intent")?,
        state: BindingState::parse(&row.get::<_, String>("state")?),
        settled_amount: from_i64(row.get("settled_amount")?),
        inputs_amount: from_i64(row.get("inputs_amount")?),
        created_at: from_i64(row.get("created_at")?),
        updated_at: from_i64(row.get("updated_at")?),
    })
}

fn to_i64(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn from_i64(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding(quote: &str, op: &str) -> Binding {
        Binding {
            quote_id: quote.into(),
            operation_id: op.into(),
            desk: "lightning-ops".into(),
            unit: "sat".into(),
            direction: BindingDirection::In,
            method: "bolt11".into(),
            amount: Some(1_000),
            request: "lnbcrt...".into(),
            release_intent: None,
            movement_intent: None,
            state: BindingState::Open,
            settled_amount: 0,
            inputs_amount: 0,
            created_at: 1,
            updated_at: 1,
        }
    }

    #[test]
    fn one_quote_per_operation() {
        let store = EnclosureStore::in_memory().expect("store");
        store
            .insert_binding(&binding("q1", "op-1"))
            .expect("insert");
        assert!(matches!(
            store.insert_binding(&binding("q2", "op-1")),
            Err(MintdError::OperationReused(_))
        ));
        store
            .settle("q1", BindingState::Issued, 1_000, 2)
            .expect("settle");
        let found = store
            .binding_by_operation("op-1")
            .expect("query")
            .expect("found");
        assert_eq!(found.state, BindingState::Issued);
        assert_eq!(found.settled_amount, 1_000);
        assert_eq!(
            store
                .bindings(Some(BindingState::Open))
                .expect("open")
                .len(),
            0
        );
    }

    #[test]
    fn halts_journal_slots_and_notices() {
        let store = EnclosureStore::in_memory().expect("store");
        store
            .add_halt(&Halt {
                unit: "sat".into(),
                source: "auditor".into(),
                reason: "notes exceed backing".into(),
                created_at: 1,
            })
            .expect("halt");
        assert!(store.is_halted("sat").expect("halted"));
        assert_eq!(store.clear_halts("sat").expect("clear"), 1);
        assert!(!store.is_halted("sat").expect("halted"));

        store
            .journal(
                "ldk-lightning",
                "sat",
                "in",
                "q1",
                5_000,
                0,
                Some("op-1"),
                None,
                1,
            )
            .expect("journal");
        store
            .journal(
                "ldk-lightning",
                "sat",
                "out",
                "q2",
                2_000,
                10,
                Some("op-2"),
                None,
                2,
            )
            .expect("journal");
        assert_eq!(store.journal_net("ldk-lightning").expect("net"), 2_990);
        assert_eq!(
            store
                .journal_entries("ldk-lightning", 1, 10)
                .expect("entries")
                .len(),
            1
        );

        let slot = OutgoingSlot {
            intent_id: "int-3".into(),
            connector: "bdk-onchain".into(),
            destination: "vault-reserve".into(),
            unit: "sat".into(),
            amount: 50_000,
            state: "open".into(),
            created_at: 3,
        };
        assert!(store.open_slot(&slot).expect("slot"));
        assert!(!store.open_slot(&slot).expect("slot again"));
        assert!(store.note_once("hold:op-1", 1).expect("note"));
        assert!(!store.note_once("hold:op-1", 2).expect("note again"));
    }
}
