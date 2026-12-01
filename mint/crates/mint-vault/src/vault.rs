use std::sync::Arc;

use async_trait::async_trait;
use bitcoin::transaction::Version;
use bitcoin::{
    Address, Amount, OutPoint, Psbt, ScriptBuf, Sequence, Transaction, TxIn, TxOut, Witness,
    absolute,
};
use miniscript::psbt::PsbtExt;
use mint_core::{
    ChainSource, DestinationName, LabNetwork, ScriptWatcher, WatchedDescriptor, WatchedUtxo,
};
use serde::Serialize;
use tokio::sync::Mutex;

use crate::error::VaultError;
use crate::policy::{RecoveryInfo, VaultPolicy};

/// Dust floor for change outputs.
const DUST_SAT: u64 = 546;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum SpendStatus {
    /// Not seen on chain.
    Unseen,
    /// Spent a vault output in a confirmed block.
    Confirmed { height: u32 },
}

/// A vault the mint, the gate, and the auditor can all see. Watching needs
/// only the public descriptor; signing happens elsewhere.
#[async_trait]
pub trait Vault: Send + Sync {
    fn name(&self) -> &DestinationName;
    fn connector(&self) -> &'static str;
    fn policy(&self) -> &VaultPolicy;
    fn descriptor(&self) -> &WatchedDescriptor;
    async fn watch_balance(&self) -> Result<u64, VaultError>;
    /// Builds an unsigned spend of `amount` to `pay_to`, change back to the
    /// vault, with the policy's delay carried in the lock time.
    async fn propose_spend(
        &self,
        amount: u64,
        pay_to: &ScriptBuf,
        fee_sat: u64,
    ) -> Result<Psbt, VaultError>;
    async fn status(&self, txid: &bitcoin::Txid) -> Result<SpendStatus, VaultError>;
    fn recovery_info(&self) -> RecoveryInfo;
}

/// The one vault implementation. The policy decides whether it is a
/// BitVault B-SSL vault or a generic descriptor vault.
pub struct WatchedVault {
    name: DestinationName,
    policy: VaultPolicy,
    descriptor: WatchedDescriptor,
    lookahead: u32,
    watcher: Mutex<ScriptWatcher>,
    chain: Arc<dyn ChainSource>,
}

impl WatchedVault {
    pub fn new(
        name: DestinationName,
        policy: VaultPolicy,
        network: LabNetwork,
        lookahead: u32,
        from_height: u32,
        chain: Arc<dyn ChainSource>,
    ) -> Result<Self, VaultError> {
        let descriptor = policy.descriptor(network)?;
        let mut watcher = ScriptWatcher::new(from_height);
        for (index, script) in descriptor.scripts(lookahead)? {
            watcher.track(script, format!("{name}:{index}"));
        }
        Ok(Self {
            name,
            policy,
            descriptor,
            lookahead,
            watcher: Mutex::new(watcher),
            chain,
        })
    }

    pub fn lookahead(&self) -> u32 {
        self.lookahead
    }

    pub fn chain(&self) -> &Arc<dyn ChainSource> {
        &self.chain
    }

    pub fn address(&self, index: u32) -> Result<Address, VaultError> {
        Ok(self.descriptor.address(index)?)
    }

    /// The vault index whose script is `script`, if it is one of ours.
    pub fn index_of(&self, script: &ScriptBuf) -> Option<u32> {
        self.descriptor.index_of(script, self.lookahead)
    }

    pub async fn sync(&self) -> Result<u32, VaultError> {
        Ok(self.watcher.lock().await.sync(self.chain.as_ref()).await?)
    }

    pub async fn utxos(&self) -> Result<Vec<WatchedUtxo>, VaultError> {
        let mut watcher = self.watcher.lock().await;
        watcher.sync(self.chain.as_ref()).await?;
        Ok(watcher.utxos().cloned().collect())
    }

    pub async fn spending_txids(&self) -> Result<Vec<bitcoin::Txid>, VaultError> {
        let mut watcher = self.watcher.lock().await;
        watcher.sync(self.chain.as_ref()).await?;
        Ok(watcher.spending_txids())
    }

    pub async fn is_unspent(&self, outpoint: &OutPoint) -> Result<bool, VaultError> {
        Ok(self
            .utxos()
            .await?
            .iter()
            .any(|utxo| &utxo.outpoint == outpoint))
    }

    /// The first index with no confirmed history, for change.
    async fn fresh_index(&self) -> Result<u32, VaultError> {
        let watcher = self.watcher.lock().await;
        let used: std::collections::BTreeSet<String> = watcher
            .utxos()
            .map(|utxo| utxo.label.clone())
            .chain(watcher.spends().iter().map(|spend| spend.label.clone()))
            .collect();
        (0..self.lookahead)
            .find(|index| !used.contains(&format!("{}:{index}", self.name)))
            .ok_or_else(|| VaultError::Policy("every lookahead address is used".to_string()))
    }

    fn label_index(&self, label: &str) -> Option<u32> {
        label
            .strip_prefix(&format!("{}:", self.name))
            .and_then(|index| index.parse().ok())
    }
}

#[async_trait]
impl Vault for WatchedVault {
    fn name(&self) -> &DestinationName {
        &self.name
    }

    fn connector(&self) -> &'static str {
        self.policy.connector()
    }

    fn policy(&self) -> &VaultPolicy {
        &self.policy
    }

    fn descriptor(&self) -> &WatchedDescriptor {
        &self.descriptor
    }

    async fn watch_balance(&self) -> Result<u64, VaultError> {
        let mut watcher = self.watcher.lock().await;
        watcher.sync(self.chain.as_ref()).await?;
        Ok(watcher.balance_sat())
    }

    async fn propose_spend(
        &self,
        amount: u64,
        pay_to: &ScriptBuf,
        fee_sat: u64,
    ) -> Result<Psbt, VaultError> {
        let tip = self.sync().await?;
        let mut utxos = self.utxos().await?;
        utxos.sort_by(|a, b| b.txout.value.cmp(&a.txout.value));
        let needed = amount.saturating_add(fee_sat);
        let mut selected = Vec::new();
        let mut total = 0u64;
        for utxo in utxos {
            if total >= needed {
                break;
            }
            total += utxo.txout.value.to_sat();
            selected.push(utxo);
        }
        if total < needed {
            return Err(VaultError::InsufficientFunds {
                available: total,
                needed,
            });
        }

        let mut outputs = vec![TxOut {
            value: Amount::from_sat(amount),
            script_pubkey: pay_to.clone(),
        }];
        let change = total - needed;
        let change_index = if change > DUST_SAT {
            let index = self.fresh_index().await?;
            outputs.push(TxOut {
                value: Amount::from_sat(change),
                script_pubkey: self.descriptor.script_pubkey(index)?,
            });
            Some(index)
        } else {
            None
        };

        let lock_height = tip.saturating_add(self.policy.min_delay_blocks());
        let tx = Transaction {
            version: Version::TWO,
            lock_time: absolute::LockTime::from_height(lock_height)
                .map_err(|err| VaultError::Psbt(err.to_string()))?,
            input: selected
                .iter()
                .map(|utxo| TxIn {
                    previous_output: utxo.outpoint,
                    script_sig: ScriptBuf::new(),
                    sequence: Sequence::ENABLE_LOCKTIME_NO_RBF,
                    witness: Witness::new(),
                })
                .collect(),
            output: outputs,
        };
        let mut psbt =
            Psbt::from_unsigned_tx(tx).map_err(|err| VaultError::Psbt(err.to_string()))?;
        for (position, utxo) in selected.iter().enumerate() {
            let index = self.label_index(&utxo.label).ok_or_else(|| {
                VaultError::Psbt(format!("{} is not a vault output", utxo.outpoint))
            })?;
            psbt.inputs[position].witness_utxo = Some(utxo.txout.clone());
            psbt.update_input_with_descriptor(position, &self.descriptor.derive(index)?)
                .map_err(|err| VaultError::Psbt(err.to_string()))?;
        }
        if let Some(index) = change_index {
            psbt.update_output_with_descriptor(1, &self.descriptor.derive(index)?)
                .map_err(|err| VaultError::Psbt(err.to_string()))?;
        }
        Ok(psbt)
    }

    async fn status(&self, txid: &bitcoin::Txid) -> Result<SpendStatus, VaultError> {
        let mut watcher = self.watcher.lock().await;
        watcher.sync(self.chain.as_ref()).await?;
        Ok(watcher
            .spends()
            .iter()
            .find(|spend| &spend.spent_by == txid)
            .map(|spend| SpendStatus::Confirmed {
                height: spend.height,
            })
            .unwrap_or(SpendStatus::Unseen))
    }

    fn recovery_info(&self) -> RecoveryInfo {
        self.policy.recovery_info()
    }
}
