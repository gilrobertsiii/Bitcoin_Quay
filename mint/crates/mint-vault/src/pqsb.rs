//! PQSB vault gate. It holds no key.
//!
//! Dual control stays on the Quay ledger. A spend is a raw SegWit
//! transaction found by an external solver, then checked against the
//! public lock inventory and the approved intent. Miniscript finalize
//! does not apply.
//!
//! This release compiles the types and refuses every spend. Activation
//! is a later commit that sets [`SPEND_ACTIVE`].

use std::path::PathBuf;
use std::sync::Arc;

use bitcoin::consensus::encode::{deserialize_hex, serialize_hex};
use bitcoin::{ScriptBuf, Transaction};
use mint_core::{
    DestinationName, LabNetwork, LedgerStore, PqsbError, PqsbLockIndex, PqsbSpendCheck,
    check_pqsb_spend, now_rfc3339,
};
use quay::{ActionKind, Outcome};
use tokio::sync::Mutex;

use crate::error::GateError;
use crate::gate::{PendingSpend, TillResolver};

/// Spends stay refused until a later release sets this.
pub const SPEND_ACTIVE: bool = false;
pub const FEATURE: &str = quay::ALPHA_PQSB;

/// External PQSB solver. It is never invoked in this release.
#[derive(Debug, Clone, Default)]
pub struct PqsbSidecar {
    pub tool: Option<PathBuf>,
}

impl PqsbSidecar {
    /// Would shell out to a separately cloned PQSB tree. Secrets would be
    /// mode-600 files under the mint data dir, regtest only. This release
    /// returns [`PqsbError::NotActive`] before starting a process.
    pub fn solve(
        &self,
        _lock: &mint_core::PqsbLock,
        _tx_template: &Transaction,
    ) -> Result<Transaction, GateError> {
        let _ = self.tool.as_ref();
        Err(GateError::Refused(PqsbError::NotActive.to_string()))
    }
}

/// Keyless policy gate for `pqsb-vault`. One inventory, one till resolver.
pub struct PqsbGate {
    network: LabNetwork,
    ledger: LedgerStore,
    name: DestinationName,
    inventory: PqsbLockIndex,
    sidecar: PqsbSidecar,
    till: Arc<dyn TillResolver>,
    max_fee_sat: u64,
    pending_path: PathBuf,
    pending: Mutex<Vec<PendingSpend>>,
}

impl PqsbGate {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        network: LabNetwork,
        ledger: LedgerStore,
        name: DestinationName,
        inventory: PqsbLockIndex,
        sidecar: PqsbSidecar,
        till: Arc<dyn TillResolver>,
        max_fee_sat: u64,
        pending_path: PathBuf,
    ) -> Result<Self, GateError> {
        inventory
            .validate(network)
            .map_err(|err| GateError::Refused(err.to_string()))?;
        Ok(Self {
            network,
            ledger,
            name,
            inventory,
            sidecar,
            till,
            max_fee_sat,
            pending_path,
            pending: Mutex::new(Vec::new()),
        })
    }

    pub fn name(&self) -> &DestinationName {
        &self.name
    }

    pub fn inventory(&self) -> &PqsbLockIndex {
        &self.inventory
    }

    pub fn network(&self) -> LabNetwork {
        self.network
    }

    fn refuse_until_active() -> GateError {
        GateError::Refused(PqsbError::NotActive.to_string())
    }

    /// Checks a raw spend against the approved intent. Still refuses until
    /// [`SPEND_ACTIVE`].
    pub async fn check(
        &self,
        intent_id: &str,
        tx: &Transaction,
        utxos: &[mint_core::WatchedUtxo],
    ) -> Result<PqsbSpendCheck, GateError> {
        let _ = (intent_id, tx, utxos);
        Err(Self::refuse_until_active())
    }

    /// Policy path used after activation. Compiled now so the checks stay in
    /// review; unreachable while [`SPEND_ACTIVE`] is false.
    #[allow(dead_code)]
    async fn check_active(
        &self,
        intent_id: &str,
        tx: &Transaction,
        utxos: &[mint_core::WatchedUtxo],
    ) -> Result<PqsbSpendCheck, GateError> {
        let ledger = self.ledger.read()?;
        let intent =
            mint_core::controls::approved_movement(&ledger, intent_id, ActionKind::VaultRebalance)
                .cloned()
                .ok_or_else(|| GateError::NotApproved(intent_id.to_string()))?;
        if intent.connector.as_deref() != Some(mint_core::connectors::PQSB) {
            return Err(GateError::UnknownVault(
                intent.connector.unwrap_or_default(),
            ));
        }
        let amount = intent
            .amount_minor
            .ok_or_else(|| GateError::Refused("the intent has no amount".to_string()))?;
        let till = self.till.till_address(intent_id).await?;
        let till_script: ScriptBuf = till.script_pubkey();
        check_pqsb_spend(
            tx,
            &self.inventory,
            utxos,
            amount,
            &till_script,
            self.max_fee_sat,
        )
        .map_err(|err| GateError::Refused(err.to_string()))
    }

    /// The sidecar would solve here. This release refuses before it runs.
    pub async fn submit(
        &self,
        intent_id: &str,
        tx_hex: &str,
        utxos: &[mint_core::WatchedUtxo],
    ) -> Result<PendingSpend, GateError> {
        let _ = (intent_id, tx_hex, utxos);
        Err(Self::refuse_until_active())
    }

    #[allow(dead_code)]
    async fn submit_active(
        &self,
        intent_id: &str,
        tx_hex: &str,
        utxos: &[mint_core::WatchedUtxo],
    ) -> Result<PendingSpend, GateError> {
        {
            let pending = self.pending.lock().await;
            if pending.iter().any(|spend| spend.intent_id == intent_id) {
                return Err(GateError::AlreadyPending(intent_id.to_string()));
            }
        }
        let tx: Transaction = deserialize_hex(tx_hex)
            .map_err(|err| GateError::Refused(format!("transaction hex: {err}")))?;
        let checked = self.check_active(intent_id, &tx, utxos).await?;
        let _ = self
            .sidecar
            .solve(&self.inventory.locks[checked.spent_lock], &tx)?;
        if tx.compute_txid() != checked.txid {
            return Err(GateError::Refused(
                "the sidecar changed the transaction".to_string(),
            ));
        }
        let intent = {
            let ledger = self.ledger.read()?;
            mint_core::controls::approved_movement(&ledger, intent_id, ActionKind::VaultRebalance)
                .cloned()
                .ok_or_else(|| GateError::NotApproved(intent_id.to_string()))?
        };
        let spend = PendingSpend {
            intent_id: intent_id.to_string(),
            vault: self.name.to_string(),
            txid: checked.txid,
            tx_hex: serialize_hex(&tx),
            amount: intent.amount_minor.unwrap_or(0),
            fee: checked.fee,
            release_height: 0,
            created_at: mint_core::unix_now(),
        };
        {
            let mut pending = self.pending.lock().await;
            pending.push(spend.clone());
            self.save(&pending)?;
        }
        self.ledger.record_observation(
            "vault.pqsb_signed",
            &format!(
                "{} solved {} sat to the till; one-time lock {}",
                self.name, spend.amount, checked.spent_lock
            ),
            Some(intent_id),
            &now_rfc3339(),
        )?;
        Ok(spend)
    }

    pub async fn cancel(&self, intent_id: &str, reason: &str) -> Result<PendingSpend, GateError> {
        let _ = (intent_id, reason);
        Err(Self::refuse_until_active())
    }

    #[allow(dead_code)]
    async fn cancel_active(
        &self,
        intent_id: &str,
        reason: &str,
    ) -> Result<PendingSpend, GateError> {
        let spend = {
            let mut pending = self.pending.lock().await;
            let position = pending
                .iter()
                .position(|spend| spend.intent_id == intent_id)
                .ok_or_else(|| GateError::NoPending(intent_id.to_string()))?;
            let spend = pending.remove(position);
            self.save(&pending)?;
            spend
        };
        let at = now_rfc3339();
        self.ledger
            .record_observation("vault.cancelled", reason, Some(intent_id), &at)?;
        let ledger = self.ledger.read()?;
        if ledger
            .intent(intent_id)
            .is_some_and(|intent| intent.status == quay::Status::Approved)
        {
            self.ledger
                .record_outcome(intent_id, Outcome::Failed, None, &at)?;
        }
        Ok(spend)
    }

    pub async fn pending(&self) -> Vec<PendingSpend> {
        self.pending.lock().await.clone()
    }

    fn save(&self, pending: &[PendingSpend]) -> Result<(), GateError> {
        if let Some(parent) = self.pending_path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| GateError::Store(err.to_string()))?;
        }
        let tmp = self.pending_path.with_extension("tmp");
        let text = serde_json::to_string_pretty(pending)
            .map_err(|err| GateError::Store(err.to_string()))?;
        std::fs::write(&tmp, text).map_err(|err| GateError::Store(err.to_string()))?;
        std::fs::rename(&tmp, &self.pending_path).map_err(|err| GateError::Store(err.to_string()))
    }
}

pub fn refuse_second_spend_of_lock(
    inventory: &PqsbLockIndex,
    spent_lock: usize,
    candidate: &Transaction,
    utxos: &[mint_core::WatchedUtxo],
) -> Result<(), GateError> {
    if candidate.input.len() != 1 {
        return Err(GateError::Refused(
            "a pqsb spend must consume exactly one lock".to_string(),
        ));
    }
    let Some(utxo) = utxos
        .iter()
        .find(|utxo| utxo.outpoint == candidate.input[0].previous_output)
    else {
        return Err(GateError::Refused(
            "the input is not a confirmed, unspent pqsb lock".to_string(),
        ));
    };
    if inventory.lock_index_of(&utxo.txout.script_pubkey) == Some(spent_lock) {
        return Err(GateError::Refused(
            "tools refuse a second spend of the same pqsb lock".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use mint_core::{DEFAULT_LEVEL, PqsbLayout, lock_from_hash};

    #[test]
    fn spend_path_is_compiled_and_inactive() {
        assert!(!SPEND_ACTIVE);
        assert_eq!(FEATURE, "pqsb");
        let sidecar = PqsbSidecar { tool: None };
        let lock = lock_from_hash([0x11; 32], DEFAULT_LEVEL, LabNetwork::Regtest).expect("lock");
        let tx = Transaction {
            version: bitcoin::transaction::Version::TWO,
            lock_time: bitcoin::absolute::LockTime::ZERO,
            input: vec![],
            output: vec![],
        };
        let err = sidecar.solve(&lock, &tx).expect_err("inactive");
        assert!(err.to_string().contains("not active"), "{err}");
        let _ = PqsbLayout::SegwitP2wshPins;
    }
}
