use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};

use quay::{Actor, Ledger, Outcome, QuayError, Role};

use crate::error::LedgerStoreError;

/// The Quay ledger file shared by the mint, the vault gate, and the auditor.
///
/// Every read verifies the hash chain. Every write holds an exclusive lock on
/// a sidecar lock file, reloads and verifies, applies one change, and replaces
/// the ledger with an atomic rename.
#[derive(Debug, Clone)]
pub struct LedgerStore {
    path: PathBuf,
    actor: Actor,
}

impl LedgerStore {
    /// Opens the ledger as a Service actor with the given id.
    pub fn open(path: impl Into<PathBuf>, service_id: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            actor: Actor {
                id: service_id.into(),
                role: Role::Service,
            },
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn actor(&self) -> &Actor {
        &self.actor
    }

    /// Writes a fresh ledger if none exists yet. Used by lab setup.
    pub fn create_if_missing(&self, ledger: &Ledger) -> Result<(), LedgerStoreError> {
        let mut lock = fd_lock::RwLock::new(self.lock_file()?);
        let _guard = lock.write().map_err(|source| self.io(source))?;
        if self.path.exists() {
            return Ok(());
        }
        self.write(ledger)
    }

    pub fn read(&self) -> Result<Ledger, LedgerStoreError> {
        let lock = fd_lock::RwLock::new(self.lock_file()?);
        let _guard = lock.read().map_err(|source| self.io(source))?;
        let ledger = Ledger::load(&self.path)?;
        ledger.verify()?;
        Ok(ledger)
    }

    /// Applies one change under the exclusive lock. The closure gets the
    /// verified ledger and this store's Service actor.
    pub fn update<T>(
        &self,
        change: impl FnOnce(&mut Ledger, &Actor) -> Result<T, QuayError>,
    ) -> Result<T, LedgerStoreError> {
        let mut lock = fd_lock::RwLock::new(self.lock_file()?);
        let _guard = lock.write().map_err(|source| self.io(source))?;
        let mut ledger = Ledger::load(&self.path)?;
        ledger.verify()?;
        let value = change(&mut ledger, &self.actor)?;
        self.write(&ledger)?;
        Ok(value)
    }

    /// Applies a change made by a person (Maker, Checker, Compliance) rather
    /// than this store's Service actor. Lab harnesses use this; production
    /// intents come from an operator console.
    pub fn update_as<T>(
        &self,
        change: impl FnOnce(&mut Ledger) -> Result<T, QuayError>,
    ) -> Result<T, LedgerStoreError> {
        self.update(|ledger, _| change(ledger))
    }

    pub fn record_outcome(
        &self,
        intent_id: &str,
        outcome: Outcome,
        outcome_ref: Option<&str>,
        at: &str,
    ) -> Result<(), LedgerStoreError> {
        self.update(|ledger, actor| {
            ledger.record_outcome(actor, intent_id, outcome, outcome_ref, at)
        })
    }

    pub fn record_observation(
        &self,
        kind: &str,
        detail: &str,
        reference: Option<&str>,
        at: &str,
    ) -> Result<(), LedgerStoreError> {
        self.update(|ledger, actor| ledger.record_observation(actor, kind, detail, reference, at))
    }

    fn lock_file(&self) -> Result<File, LedgerStoreError> {
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|source| self.io(source))?;
        }
        let mut lock_path = self.path.clone().into_os_string();
        lock_path.push(".lock");
        OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .read(true)
            .open(PathBuf::from(lock_path))
            .map_err(|source| self.io(source))
    }

    fn write(&self, ledger: &Ledger) -> Result<(), LedgerStoreError> {
        let mut tmp = self.path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        ledger.save(&tmp)?;
        fs::rename(&tmp, &self.path).map_err(|source| self.io(source))
    }

    fn io(&self, source: std::io::Error) -> LedgerStoreError {
        LedgerStoreError::Io {
            path: self.path.display().to_string(),
            source,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quay::{ActionKind, Decision, GovernedRequest, Profile, actor};

    fn temp_dir(tag: &str) -> PathBuf {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mint-core-{tag}-{stamp}"));
        fs::create_dir_all(&dir).expect("dir");
        dir
    }

    fn profile() -> Profile {
        Profile::from_toml_str(
            r#"
name = "store-test"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["issuance_halt"]
connectors = ["cdk-mint"]
units = ["sat"]
"#,
        )
        .expect("profile")
    }

    #[test]
    fn service_updates_verify_and_persist() {
        let dir = temp_dir("store");
        let store = LedgerStore::open(dir.join("ledger.json"), "quay-mintd");
        store
            .create_if_missing(&Ledger::from_profile(profile()))
            .expect("create");
        let id = store
            .update_as(|ledger| {
                let id = ledger.create_governed_intent(
                    &actor("maker", Role::Maker),
                    GovernedRequest::unit_control(ActionKind::IssuanceHalt, "cdk-mint", "sat", "t"),
                    "t0",
                )?;
                ledger.decide(
                    &actor("checker", Role::Checker),
                    &id,
                    Decision::Approve,
                    "t1",
                )?;
                Ok(id)
            })
            .expect("intent");
        store
            .record_outcome(&id, Outcome::Executed, Some("halted:sat"), "t2")
            .expect("outcome");
        store
            .record_observation("mint.auto_halt", "sat", None, "t3")
            .expect("observation");
        let ledger = store.read().expect("read");
        assert_eq!(ledger.evidence().len(), 4);
        assert_eq!(ledger.evidence()[2].actor_id, "quay-mintd");

        let mut text = fs::read_to_string(store.path()).expect("text");
        text = text.replace("halted:sat", "halted:usd");
        fs::write(store.path(), text).expect("tamper");
        assert!(matches!(
            store.read(),
            Err(LedgerStoreError::Quay(QuayError::Tampered(_)))
        ));
        let _ = fs::remove_dir_all(dir);
    }
}
