use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use bitcoin::consensus::encode::{deserialize_hex, serialize_hex};
use bitcoin::{Address, Psbt, Transaction, Txid};
use mint_core::{LabNetwork, LedgerStore, now_rfc3339, unix_now};
use quay::{ActionKind, Intent, Outcome, Status};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::Mutex;

use crate::cosigner::CoSigner;
use crate::error::GateError;
use crate::signer::finalize;
use crate::vault::{Vault, WatchedVault};

/// Finds the till address an approved vault rebalance must pay: the
/// on-chain mint quote the treasury desk opened under the intent's id.
#[async_trait]
pub trait TillResolver: Send + Sync {
    async fn till_address(&self, intent_id: &str) -> Result<Address, GateError>;
}

/// Asks the mint's admin API, with the read-only service token.
pub struct MintAdminResolver {
    admin_url: String,
    token: String,
    network: LabNetwork,
    client: reqwest::Client,
}

impl MintAdminResolver {
    pub fn new(
        admin_url: impl Into<String>,
        token: impl Into<String>,
        network: LabNetwork,
    ) -> Self {
        Self {
            admin_url: admin_url.into(),
            token: token.into(),
            network,
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl TillResolver for MintAdminResolver {
    async fn till_address(&self, intent_id: &str) -> Result<Address, GateError> {
        let till = |reason: String| GateError::Till {
            intent: intent_id.to_string(),
            reason,
        };
        let url = format!(
            "{}/quay/v1/operations/{intent_id}",
            self.admin_url.trim_end_matches('/')
        );
        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.token)
            .send()
            .await
            .map_err(|err| till(err.to_string()))?;
        if !response.status().is_success() {
            return Err(till(format!("mint answered {}", response.status())));
        }
        let binding: Value = response.json().await.map_err(|err| till(err.to_string()))?;
        let field = |key: &str| binding.get(key).and_then(Value::as_str).unwrap_or_default();
        if field("direction") != "in"
            || field("method") != "onchain"
            || field("movement_intent") != intent_id
        {
            return Err(till(
                "the operation is not an on-chain refill for this intent".to_string(),
            ));
        }
        if field("state") != "open" {
            return Err(till(format!("the refill quote is {}", field("state"))));
        }
        field("request")
            .parse::<Address<bitcoin::address::NetworkUnchecked>>()
            .map_err(|err| till(err.to_string()))?
            .require_network(self.network.bitcoin())
            .map_err(|err| till(err.to_string()))
    }
}

/// A co-signed spend the gate holds until its lock time passes. Cancelling
/// before then drops it; the co-signature never leaves the gate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingSpend {
    pub intent_id: String,
    pub vault: String,
    pub txid: Txid,
    pub tx_hex: String,
    pub amount: u64,
    pub fee: u64,
    pub release_height: u32,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckedSpend {
    pub txid: Txid,
    pub fee: u64,
    pub lock_height: u32,
}

/// The gate. It holds no key. It verifies the Quay ledger, checks the PSBT
/// against the approved intent and the vault, asks the co-signer to sign,
/// finalizes (which runs the miniscript interpreter), and holds the result
/// until the delay has passed.
pub struct VaultGate {
    network: LabNetwork,
    ledger: LedgerStore,
    vaults: Vec<Arc<WatchedVault>>,
    cosigner: Arc<dyn CoSigner>,
    till: Arc<dyn TillResolver>,
    max_fee_sat: u64,
    pending_path: PathBuf,
    pending: Mutex<Vec<PendingSpend>>,
}

impl VaultGate {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        network: LabNetwork,
        ledger: LedgerStore,
        vaults: Vec<Arc<WatchedVault>>,
        cosigner: Arc<dyn CoSigner>,
        till: Arc<dyn TillResolver>,
        max_fee_sat: u64,
        pending_path: PathBuf,
    ) -> Result<Self, GateError> {
        let mut connectors = HashSet::new();
        for vault in &vaults {
            if !connectors.insert(vault.connector()) {
                return Err(GateError::Refused(format!(
                    "two vaults answer to `{}`; give each vault its own connector",
                    vault.connector()
                )));
            }
        }
        let pending = match std::fs::read_to_string(&pending_path) {
            Ok(text) => {
                serde_json::from_str(&text).map_err(|err| GateError::Store(err.to_string()))?
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(err) => return Err(GateError::Store(err.to_string())),
        };
        Ok(Self {
            network,
            ledger,
            vaults,
            cosigner,
            till,
            max_fee_sat,
            pending_path,
            pending: Mutex::new(pending),
        })
    }

    pub fn vaults(&self) -> &[Arc<WatchedVault>] {
        &self.vaults
    }

    pub fn vault_for(&self, connector: &str) -> Result<&Arc<WatchedVault>, GateError> {
        self.vaults
            .iter()
            .find(|vault| vault.connector() == connector)
            .ok_or_else(|| GateError::UnknownVault(connector.to_string()))
    }

    fn approved_rebalance(&self, intent_id: &str) -> Result<Intent, GateError> {
        let ledger = self.ledger.read()?;
        mint_core::controls::approved_movement(&ledger, intent_id, ActionKind::VaultRebalance)
            .cloned()
            .ok_or_else(|| GateError::NotApproved(intent_id.to_string()))
    }

    /// Checks a PSBT against the approved intent without signing it.
    pub async fn check(&self, intent_id: &str, psbt: &Psbt) -> Result<CheckedSpend, GateError> {
        let intent = self.approved_rebalance(intent_id)?;
        let connector = intent.connector.as_deref().unwrap_or_default();
        let vault = self.vault_for(connector)?;
        let amount = intent
            .amount_minor
            .ok_or_else(|| GateError::Refused("the intent has no amount".to_string()))?;
        let till = self.till.till_address(intent_id).await?;
        let tip = vault.sync().await?;
        let utxos = vault.utxos().await?;
        check_spend(psbt, vault, &utxos, amount, &till, tip, self.max_fee_sat)
    }

    /// Checks, co-signs, finalizes, and holds a spend for an approved vault
    /// rebalance. The maker's signature (key A) must already be on the PSBT.
    pub async fn cosign(&self, intent_id: &str, psbt: Psbt) -> Result<PendingSpend, GateError> {
        {
            let pending = self.pending.lock().await;
            if pending.iter().any(|spend| spend.intent_id == intent_id) {
                return Err(GateError::AlreadyPending(intent_id.to_string()));
            }
        }
        let checked = self.check(intent_id, &psbt).await?;
        let intent = self.approved_rebalance(intent_id)?;
        let vault = self.vault_for(intent.connector.as_deref().unwrap_or_default())?;
        let signed = self.cosigner.sign(psbt).await?;
        let tx = finalize(signed).map_err(|err| {
            GateError::Refused(format!(
                "the spend does not finalize with the co-signature; is key A's signature on it? {err}"
            ))
        })?;
        if tx.compute_txid() != checked.txid {
            return Err(GateError::Refused(
                "the co-signer changed the transaction".to_string(),
            ));
        }
        let spend = PendingSpend {
            intent_id: intent_id.to_string(),
            vault: vault.name().to_string(),
            txid: checked.txid,
            tx_hex: serialize_hex(&tx),
            amount: intent.amount_minor.unwrap_or(0),
            fee: checked.fee,
            release_height: checked.lock_height,
            created_at: unix_now(),
        };
        {
            let mut pending = self.pending.lock().await;
            pending.push(spend.clone());
            self.save(&pending)?;
        }
        self.ledger.record_observation(
            "vault.cosigned",
            &format!(
                "{} co-signed {} sat to the till; releases at height {}",
                vault.name(),
                spend.amount,
                spend.release_height
            ),
            Some(intent_id),
            &now_rfc3339(),
        )?;
        Ok(spend)
    }

    /// Drops a held spend before release and marks the intent failed.
    pub async fn cancel(&self, intent_id: &str, reason: &str) -> Result<PendingSpend, GateError> {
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
            .is_some_and(|intent| intent.status == Status::Approved)
        {
            self.ledger
                .record_outcome(intent_id, Outcome::Failed, None, &at)?;
        }
        Ok(spend)
    }

    pub async fn pending(&self) -> Vec<PendingSpend> {
        self.pending.lock().await.clone()
    }

    /// Broadcasts every held spend whose lock time has passed and records
    /// the intent as executed with its txid.
    pub async fn release_due(&self) -> Result<Vec<Txid>, GateError> {
        let Some(vault) = self.vaults.first() else {
            return Ok(Vec::new());
        };
        let tip = vault.chain().tip_height().await?;
        let due: Vec<PendingSpend> = self
            .pending
            .lock()
            .await
            .iter()
            .filter(|spend| spend.release_height <= tip)
            .cloned()
            .collect();
        let mut released = Vec::new();
        for spend in due {
            let tx: Transaction =
                deserialize_hex(&spend.tx_hex).map_err(|err| GateError::Store(err.to_string()))?;
            match vault.chain().broadcast(&tx).await {
                Ok(txid) => {
                    {
                        let mut pending = self.pending.lock().await;
                        pending.retain(|held| held.intent_id != spend.intent_id);
                        self.save(&pending)?;
                    }
                    self.ledger.record_outcome(
                        &spend.intent_id,
                        Outcome::Executed,
                        Some(&txid.to_string()),
                        &now_rfc3339(),
                    )?;
                    released.push(txid);
                }
                Err(err) => {
                    tracing::warn!("release of {} failed: {err}", spend.intent_id);
                }
            }
        }
        Ok(released)
    }

    fn save(&self, pending: &[PendingSpend]) -> Result<(), GateError> {
        if let Some(parent) = self.pending_path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| GateError::Store(err.to_string()))?;
        }
        let tmp = self.pending_path.with_extension("tmp");
        let text = serde_json::to_string_pretty(pending)
            .map_err(|err| GateError::Store(err.to_string()))?;
        mint_core::write_secret_file(&tmp, text.as_bytes())
            .map_err(|err| GateError::Store(err.to_string()))?;
        std::fs::rename(&tmp, &self.pending_path)
            .map_err(|err| GateError::Store(err.to_string()))?;
        mint_core::restrict_secret_path(&self.pending_path)
            .map_err(|err| GateError::Store(err.to_string()))
    }

    pub fn network(&self) -> LabNetwork {
        self.network
    }
}

/// The policy check, with no network access, so it can be tested on its
/// own. A spend passes only if:
/// - every input is a confirmed, unspent output of this vault
/// - exactly one output pays the till address the approved amount
/// - every other output returns change to this vault
/// - the fee is within the cap
/// - the lock time is a block height at least the policy's delay past the
///   tip, and an input sequence enables it
pub fn check_spend(
    psbt: &Psbt,
    vault: &WatchedVault,
    utxos: &[mint_core::WatchedUtxo],
    amount: u64,
    till: &Address,
    tip: u32,
    max_fee_sat: u64,
) -> Result<CheckedSpend, GateError> {
    let refuse = |why: String| Err(GateError::Refused(why));
    let tx = &psbt.unsigned_tx;
    if tx.input.is_empty() {
        return refuse("the spend has no inputs".to_string());
    }
    let mut value_in = 0u64;
    for (index, input) in tx.input.iter().enumerate() {
        let Some(utxo) = utxos
            .iter()
            .find(|utxo| utxo.outpoint == input.previous_output)
        else {
            return refuse(format!(
                "input {index} is not a confirmed, unspent vault output"
            ));
        };
        if psbt
            .inputs
            .get(index)
            .and_then(|input| input.witness_utxo.as_ref())
            != Some(&utxo.txout)
        {
            return refuse(format!("input {index} carries the wrong witness_utxo"));
        }
        value_in += utxo.txout.value.to_sat();
    }

    let till_script = till.script_pubkey();
    let mut paid = 0usize;
    let mut value_out = 0u64;
    for (index, output) in tx.output.iter().enumerate() {
        value_out += output.value.to_sat();
        if output.script_pubkey == till_script {
            if output.value.to_sat() != amount {
                return refuse(format!(
                    "output {index} pays the till {} sat; the approved amount is {amount}",
                    output.value.to_sat()
                ));
            }
            paid += 1;
        } else if vault.index_of(&output.script_pubkey).is_none() {
            return refuse(format!(
                "output {index} pays neither the till nor this vault"
            ));
        }
    }
    if paid != 1 {
        return refuse(format!(
            "the spend pays the till {paid} times; it must pay once"
        ));
    }
    let fee = value_in.saturating_sub(value_out);
    if value_out > value_in {
        return refuse("outputs exceed inputs".to_string());
    }
    if fee > max_fee_sat {
        return refuse(format!("fee {fee} sat is over the {max_fee_sat} cap"));
    }

    let delay = vault.policy().min_delay_blocks();
    let lock = tx.lock_time;
    let lock_height = if lock.is_block_height() {
        lock.to_consensus_u32()
    } else {
        return refuse("the lock time must be a block height".to_string());
    };
    if delay > 0 {
        if lock_height < tip.saturating_add(delay) {
            return refuse(format!(
                "lock time {lock_height} is under the {delay}-block delay past tip {tip}"
            ));
        }
        if !tx.is_lock_time_enabled() {
            return refuse("no input sequence enables the lock time".to_string());
        }
    }
    Ok(CheckedSpend {
        txid: tx.compute_txid(),
        fee,
        lock_height,
    })
}
