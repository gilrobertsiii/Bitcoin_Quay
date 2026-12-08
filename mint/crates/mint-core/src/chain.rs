use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;

use async_trait::async_trait;
use base64::Engine;
use bitcoin::consensus::encode::{deserialize_hex, serialize_hex};
use bitcoin::{Block, OutPoint, ScriptBuf, Transaction, TxOut, Txid};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::ChainError;

/// Where a transaction sits after a desk broadcast.
///
/// Confirmed watchers ([`ScriptWatcher`], the auditor, vault balances) do
/// not use this. Unconfirmed value is never backing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "status")]
pub enum TxPresence {
    /// The chain source has not seen this txid.
    Unknown,
    /// Accepted by the node (or the lab queue), not in a block yet.
    Mempool,
    /// Included in a block at `height`.
    Confirmed { height: u32 },
}

/// Read access to a Bitcoin node, plus broadcast. The mint, the vault gate,
/// and the auditor watch the chain through this; none of them needs keys
/// to do it.
#[async_trait]
pub trait ChainSource: Send + Sync {
    /// The `chain` value from `getblockchaininfo`.
    async fn chain_name(&self) -> Result<String, ChainError>;
    async fn tip_height(&self) -> Result<u32, ChainError>;
    async fn block_at(&self, height: u32) -> Result<Block, ChainError>;
    async fn broadcast(&self, tx: &Transaction) -> Result<Txid, ChainError>;
    /// Look up a txid the desk already broadcast. Does not change balances.
    async fn tx_presence(&self, txid: &Txid) -> Result<TxPresence, ChainError>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum RpcAuth {
    /// The node's `.cookie` file.
    Cookie { path: PathBuf },
    /// A user name and a file holding the password.
    UserPass {
        user: String,
        password_file: PathBuf,
    },
}

/// A Core-compatible JSON-RPC client. BLVM's RPC limits connections per IP,
/// so this keeps one pooled HTTP client for its lifetime.
#[derive(Debug, Clone)]
pub struct RpcChain {
    url: String,
    auth: RpcAuth,
    client: reqwest::Client,
}

#[derive(Deserialize)]
struct RpcReply<T> {
    result: Option<T>,
    error: Option<Value>,
}

impl RpcChain {
    pub fn new(url: impl Into<String>, auth: RpcAuth) -> Result<Self, ChainError> {
        let client = reqwest::Client::builder()
            .pool_max_idle_per_host(4)
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|err| ChainError::Rpc(err.to_string()))?;
        Ok(Self {
            url: url.into(),
            auth,
            client,
        })
    }

    fn credentials(&self) -> Result<String, ChainError> {
        let raw = match &self.auth {
            RpcAuth::Cookie { path } => std::fs::read_to_string(path)
                .map_err(|err| ChainError::Rpc(format!("cookie {}: {err}", path.display())))?,
            RpcAuth::UserPass {
                user,
                password_file,
            } => {
                let password = std::fs::read_to_string(password_file).map_err(|err| {
                    ChainError::Rpc(format!("password file {}: {err}", password_file.display()))
                })?;
                format!("{user}:{}", password.trim())
            }
        };
        Ok(base64::engine::general_purpose::STANDARD.encode(raw.trim()))
    }

    pub async fn call<T: DeserializeOwned>(
        &self,
        method: &str,
        params: Value,
    ) -> Result<T, ChainError> {
        let body = json!({"jsonrpc": "1.0", "id": "mint", "method": method, "params": params});
        let response = self
            .client
            .post(&self.url)
            .header("Authorization", format!("Basic {}", self.credentials()?))
            .json(&body)
            .send()
            .await
            .map_err(|err| ChainError::Rpc(format!("{method}: {err}")))?;
        let reply: RpcReply<T> = response
            .json()
            .await
            .map_err(|err| ChainError::Decode(format!("{method}: {err}")))?;
        if let Some(error) = reply.error
            && !error.is_null()
        {
            let message = error
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("unknown error")
                .to_string();
            return Err(if method == "sendrawtransaction" {
                ChainError::Rejected(message)
            } else {
                ChainError::Rpc(format!("{method}: {message}"))
            });
        }
        reply
            .result
            .ok_or_else(|| ChainError::Decode(format!("{method}: empty result")))
    }

    /// Regtest only: mine blocks to an address.
    pub async fn generate_to_address(
        &self,
        blocks: u32,
        address: &str,
    ) -> Result<Vec<String>, ChainError> {
        self.call("generatetoaddress", json!([blocks, address]))
            .await
    }
}

#[async_trait]
impl ChainSource for RpcChain {
    async fn chain_name(&self) -> Result<String, ChainError> {
        let info: Value = self.call("getblockchaininfo", json!([])).await?;
        info.get("chain")
            .and_then(Value::as_str)
            .map(ToString::to_string)
            .ok_or_else(|| ChainError::Decode("getblockchaininfo has no chain".to_string()))
    }

    async fn tip_height(&self) -> Result<u32, ChainError> {
        self.call("getblockcount", json!([])).await
    }

    async fn block_at(&self, height: u32) -> Result<Block, ChainError> {
        let hash: String = self.call("getblockhash", json!([height])).await?;
        let hex: String = self.call("getblock", json!([hash, 0])).await?;
        deserialize_hex(&hex).map_err(|err| ChainError::Decode(format!("block {height}: {err}")))
    }

    async fn broadcast(&self, tx: &Transaction) -> Result<Txid, ChainError> {
        let txid: String = self
            .call("sendrawtransaction", json!([serialize_hex(tx)]))
            .await?;
        txid.parse()
            .map_err(|err| ChainError::Decode(format!("txid {txid}: {err}")))
    }

    async fn tx_presence(&self, txid: &Txid) -> Result<TxPresence, ChainError> {
        match self
            .call::<Value>("getrawtransaction", json!([txid.to_string(), true]))
            .await
        {
            Ok(value) => presence_from_raw_tx(&value),
            Err(ChainError::Rpc(message)) if is_missing_tx(&message) => Ok(TxPresence::Unknown),
            Err(err) => Err(err),
        }
    }
}

fn presence_from_raw_tx(value: &Value) -> Result<TxPresence, ChainError> {
    if value.is_string() {
        return Err(ChainError::Decode(
            "getrawtransaction returned hex; verbose object required".to_string(),
        ));
    }
    let confirmations = value
        .get("confirmations")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if confirmations == 0 {
        return Ok(TxPresence::Mempool);
    }
    let height = value
        .get("blockheight")
        .and_then(Value::as_u64)
        .or_else(|| value.get("height").and_then(Value::as_u64));
    let height = match height {
        Some(height) => u32::try_from(height).unwrap_or(u32::MAX),
        None => {
            return Err(ChainError::Decode(
                "confirmed getrawtransaction has no blockheight".to_string(),
            ));
        }
    };
    Ok(TxPresence::Confirmed { height })
}

fn is_missing_tx(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("no such") || lower.contains("not found") || lower.contains("missing")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchedUtxo {
    pub outpoint: OutPoint,
    pub txout: TxOut,
    pub height: u32,
    pub label: String,
}

/// Confirmed on-chain inbound with the paying transaction's inputs, not only
/// the received outpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InboundOnchainCredit {
    pub received_outpoint: OutPoint,
    pub paying_vins: Vec<OutPoint>,
}

pub fn inbound_credit_from_tx(tx: &Transaction, received_vout: u32) -> InboundOnchainCredit {
    InboundOnchainCredit {
        received_outpoint: OutPoint {
            txid: tx.compute_txid(),
            vout: received_vout,
        },
        paying_vins: tx
            .input
            .iter()
            .map(|input| input.previous_output)
            .collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchedSpend {
    pub outpoint: OutPoint,
    pub value_sat: u64,
    pub spent_by: Txid,
    pub height: u32,
    pub label: String,
}

/// Follows a set of scripts by scanning blocks from the node. It keeps the
/// confirmed UTXOs and the spends of those scripts. Lab scale: it scans
/// every block once and does not handle reorgs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScriptWatcher {
    tracked: HashMap<ScriptBuf, String>,
    utxos: BTreeMap<OutPoint, WatchedUtxo>,
    spends: Vec<WatchedSpend>,
    next_height: u32,
}

impl ScriptWatcher {
    pub fn new(start_height: u32) -> Self {
        Self {
            next_height: start_height,
            ..Self::default()
        }
    }

    pub fn track(&mut self, script: ScriptBuf, label: impl Into<String>) {
        self.tracked.insert(script, label.into());
    }

    pub fn is_tracked(&self, script: &ScriptBuf) -> bool {
        self.tracked.contains_key(script)
    }

    pub fn scanned_through(&self) -> Option<u32> {
        self.next_height.checked_sub(1)
    }

    pub async fn sync(&mut self, chain: &dyn ChainSource) -> Result<u32, ChainError> {
        let tip = chain.tip_height().await?;
        while self.next_height <= tip {
            let height = self.next_height;
            let block = chain.block_at(height).await?;
            self.apply_block(height, &block);
            self.next_height += 1;
        }
        Ok(tip)
    }

    fn apply_block(&mut self, height: u32, block: &Block) {
        for tx in &block.txdata {
            let txid = tx.compute_txid();
            for input in &tx.input {
                if let Some(utxo) = self.utxos.remove(&input.previous_output) {
                    self.spends.push(WatchedSpend {
                        outpoint: utxo.outpoint,
                        value_sat: utxo.txout.value.to_sat(),
                        spent_by: txid,
                        height,
                        label: utxo.label,
                    });
                }
            }
            for (vout, output) in tx.output.iter().enumerate() {
                if let Some(label) = self.tracked.get(&output.script_pubkey) {
                    let outpoint = OutPoint {
                        txid,
                        vout: u32::try_from(vout).unwrap_or(u32::MAX),
                    };
                    self.utxos.insert(
                        outpoint,
                        WatchedUtxo {
                            outpoint,
                            txout: output.clone(),
                            height,
                            label: label.clone(),
                        },
                    );
                }
            }
        }
    }

    pub fn utxos(&self) -> impl Iterator<Item = &WatchedUtxo> {
        self.utxos.values()
    }

    pub fn spends(&self) -> &[WatchedSpend] {
        &self.spends
    }

    pub fn balance_sat(&self) -> u64 {
        self.utxos
            .values()
            .map(|utxo| utxo.txout.value.to_sat())
            .sum()
    }

    pub fn balance_for(&self, label: &str) -> u64 {
        self.utxos
            .values()
            .filter(|utxo| utxo.label == label)
            .map(|utxo| utxo.txout.value.to_sat())
            .sum()
    }

    /// Scripts that currently have a confirmed unspent output.
    pub fn live_scripts(&self) -> HashSet<ScriptBuf> {
        self.utxos
            .values()
            .map(|utxo| utxo.txout.script_pubkey.clone())
            .collect()
    }

    /// Scripts that have been funded at least once (live or already spent).
    /// PQSB treats these as used: a one-time lock must not be paid again.
    pub fn seen_scripts(&self) -> HashSet<ScriptBuf> {
        let mut scripts = self.live_scripts();
        let spent_labels: HashSet<&str> = self
            .spends
            .iter()
            .map(|spend| spend.label.as_str())
            .collect();
        for (script, label) in &self.tracked {
            if spent_labels.contains(label.as_str()) {
                scripts.insert(script.clone());
            }
        }
        scripts
    }

    /// Labels that have both a spend and a live UTXO: a one-time script was reused.
    pub fn reused_labels(&self) -> Vec<String> {
        let spent_labels: HashSet<&str> = self
            .spends
            .iter()
            .map(|spend| spend.label.as_str())
            .collect();
        let mut labels: Vec<String> = self
            .utxos
            .values()
            .filter(|utxo| spent_labels.contains(utxo.label.as_str()))
            .map(|utxo| utxo.label.clone())
            .collect();
        labels.sort();
        labels.dedup();
        labels
    }

    /// Transactions that spent a watched output, each listed once.
    pub fn spending_txids(&self) -> Vec<Txid> {
        let mut seen = HashSet::new();
        self.spends
            .iter()
            .filter(|spend| seen.insert(spend.spent_by))
            .map(|spend| spend.spent_by)
            .collect()
    }
}

/// An in-process regtest stand-in for tests and the lab harness.
///
/// It enforces what the vault flow depends on: inputs must exist and be
/// unspent, outputs cannot exceed inputs, and a height lock-time keeps a
/// transaction out until the chain reaches it. It does not check scripts;
/// the vault finalizer runs the miniscript interpreter before broadcast.
#[derive(Debug)]
pub struct MemoryChain {
    state: Mutex<MemoryState>,
}

#[derive(Debug)]
struct MemoryState {
    blocks: Vec<Block>,
    utxos: HashMap<OutPoint, TxOut>,
    mempool: Vec<Transaction>,
    chain: String,
}

impl Default for MemoryChain {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryChain {
    pub fn new() -> Self {
        Self::with_chain_name("regtest")
    }

    /// Reports a different chain name, for testing the mainnet guard.
    pub fn with_chain_name(chain: &str) -> Self {
        let genesis = bitcoin::constants::genesis_block(bitcoin::Network::Regtest);
        Self {
            state: Mutex::new(MemoryState {
                blocks: vec![genesis],
                utxos: HashMap::new(),
                mempool: Vec::new(),
                chain: chain.to_string(),
            }),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, MemoryState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn height(&self) -> u32 {
        u32::try_from(self.lock().blocks.len()).unwrap_or(u32::MAX) - 1
    }

    /// Mines one block paying `amount_sat` to `script`, and returns the
    /// new outpoint. Coinbase maturity is not modeled.
    pub fn fund(&self, script: &ScriptBuf, amount_sat: u64) -> OutPoint {
        let mut state = self.lock();
        let txid = Self::mine_block(&mut state, Some((script.clone(), amount_sat)));
        OutPoint { txid, vout: 0 }
    }

    /// Mines `blocks` empty blocks (plus any final mempool transactions).
    pub fn mine(&self, blocks: u32) {
        let mut state = self.lock();
        for _ in 0..blocks {
            Self::mine_block(&mut state, None);
        }
    }

    pub fn mempool_len(&self) -> usize {
        self.lock().mempool.len()
    }

    pub fn is_unspent(&self, outpoint: &OutPoint) -> bool {
        self.lock().utxos.contains_key(outpoint)
    }

    fn mine_block(state: &mut MemoryState, payout: Option<(ScriptBuf, u64)>) -> Txid {
        use bitcoin::block::{Header, Version};
        use bitcoin::hashes::Hash;
        use bitcoin::transaction::Version as TxVersion;
        use bitcoin::{CompactTarget, Sequence, TxIn, TxMerkleNode, Witness, absolute};

        let height = u32::try_from(state.blocks.len()).unwrap_or(u32::MAX);
        let (script, amount) = payout.unwrap_or_else(|| (ScriptBuf::new(), 0));
        let coinbase = Transaction {
            version: TxVersion::TWO,
            lock_time: absolute::LockTime::ZERO,
            input: vec![TxIn {
                previous_output: OutPoint::null(),
                script_sig: bitcoin::script::Builder::new()
                    .push_int(i64::from(height))
                    .into_script(),
                sequence: Sequence::MAX,
                witness: Witness::new(),
            }],
            output: vec![TxOut {
                value: bitcoin::Amount::from_sat(amount),
                script_pubkey: script,
            }],
        };
        let coinbase_txid = coinbase.compute_txid();
        let mut txdata = vec![coinbase];
        let (ready, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut state.mempool)
            .into_iter()
            .partition(|tx| is_final(tx, height));
        state.mempool = waiting;
        txdata.extend(ready);

        for tx in &txdata {
            let txid = tx.compute_txid();
            for input in &tx.input {
                state.utxos.remove(&input.previous_output);
            }
            for (vout, output) in tx.output.iter().enumerate() {
                if output.value.to_sat() > 0 {
                    state.utxos.insert(
                        OutPoint {
                            txid,
                            vout: u32::try_from(vout).unwrap_or(u32::MAX),
                        },
                        output.clone(),
                    );
                }
            }
        }

        let prev = state
            .blocks
            .last()
            .map(Block::block_hash)
            .unwrap_or_else(bitcoin::BlockHash::all_zeros);
        let mut block = Block {
            header: Header {
                version: Version::from_consensus(4),
                prev_blockhash: prev,
                merkle_root: TxMerkleNode::all_zeros(),
                time: 1_796_000_000 + height,
                bits: CompactTarget::from_consensus(0x207f_ffff),
                nonce: 0,
            },
            txdata,
        };
        if let Some(root) = block.compute_merkle_root() {
            block.header.merkle_root = root;
        }
        state.blocks.push(block);
        coinbase_txid
    }
}

fn is_final(tx: &Transaction, block_height: u32) -> bool {
    if !tx.is_lock_time_enabled() {
        return true;
    }
    let lock = tx.lock_time;
    if lock.is_block_height() {
        lock.to_consensus_u32() < block_height
    } else {
        true
    }
}

#[async_trait]
impl ChainSource for MemoryChain {
    async fn chain_name(&self) -> Result<String, ChainError> {
        Ok(self.lock().chain.clone())
    }

    async fn tip_height(&self) -> Result<u32, ChainError> {
        Ok(self.height())
    }

    async fn block_at(&self, height: u32) -> Result<Block, ChainError> {
        let state = self.lock();
        state
            .blocks
            .get(usize::try_from(height).unwrap_or(usize::MAX))
            .cloned()
            .ok_or_else(|| ChainError::Rpc(format!("no block at height {height}")))
    }

    async fn broadcast(&self, tx: &Transaction) -> Result<Txid, ChainError> {
        let mut state = self.lock();
        let next_height = u32::try_from(state.blocks.len()).unwrap_or(u32::MAX);
        if !is_final(tx, next_height) {
            return Err(ChainError::Rejected(
                "non-final: lock time not reached".to_string(),
            ));
        }
        let mut spent_in_mempool = HashSet::new();
        for pending in &state.mempool {
            for input in &pending.input {
                spent_in_mempool.insert(input.previous_output);
            }
        }
        let mut value_in = 0u64;
        for input in &tx.input {
            if spent_in_mempool.contains(&input.previous_output) {
                return Err(ChainError::Rejected(
                    "input already spent in mempool".to_string(),
                ));
            }
            let prevout = state
                .utxos
                .get(&input.previous_output)
                .ok_or_else(|| ChainError::Rejected("missing or spent input".to_string()))?;
            value_in += prevout.value.to_sat();
        }
        let value_out: u64 = tx.output.iter().map(|out| out.value.to_sat()).sum();
        if value_out > value_in {
            return Err(ChainError::Rejected("outputs exceed inputs".to_string()));
        }
        let txid = tx.compute_txid();
        state.mempool.push(tx.clone());
        Ok(txid)
    }

    async fn tx_presence(&self, txid: &Txid) -> Result<TxPresence, ChainError> {
        let state = self.lock();
        if state
            .mempool
            .iter()
            .any(|pending| pending.compute_txid() == *txid)
        {
            return Ok(TxPresence::Mempool);
        }
        for (index, block) in state.blocks.iter().enumerate() {
            if block.txdata.iter().any(|tx| tx.compute_txid() == *txid) {
                return Ok(TxPresence::Confirmed {
                    height: u32::try_from(index).unwrap_or(u32::MAX),
                });
            }
        }
        Ok(TxPresence::Unknown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitcoin::hashes::Hash;
    use bitcoin::transaction::Version;
    use bitcoin::{Amount, Sequence, TxIn, Witness, absolute};

    fn spend(outpoint: OutPoint, to: &ScriptBuf, value: u64, lock: u32) -> Transaction {
        Transaction {
            version: Version::TWO,
            lock_time: absolute::LockTime::from_consensus(lock),
            input: vec![TxIn {
                previous_output: outpoint,
                script_sig: ScriptBuf::new(),
                sequence: Sequence::ENABLE_LOCKTIME_NO_RBF,
                witness: Witness::new(),
            }],
            output: vec![TxOut {
                value: Amount::from_sat(value),
                script_pubkey: to.clone(),
            }],
        }
    }

    #[tokio::test]
    async fn watcher_follows_funding_and_spends() {
        let chain = MemoryChain::new();
        let vault = ScriptBuf::from_bytes(vec![0x51]);
        let till = ScriptBuf::from_bytes(vec![0x52]);
        let mut watcher = ScriptWatcher::new(0);
        watcher.track(vault.clone(), "vault");
        watcher.track(till.clone(), "till");

        let funded = chain.fund(&vault, 100_000);
        watcher.sync(&chain).await.expect("sync");
        assert_eq!(watcher.balance_for("vault"), 100_000);

        let locked_until = chain.height() + 3;
        let tx = spend(funded, &till, 90_000, locked_until);
        assert!(matches!(
            chain.broadcast(&tx).await,
            Err(ChainError::Rejected(_))
        ));
        chain.mine(3);
        let txid = chain.broadcast(&tx).await.expect("final now");
        assert_eq!(
            chain.tx_presence(&txid).await.expect("presence"),
            TxPresence::Mempool
        );
        assert_eq!(chain.mempool_len(), 1);
        watcher.sync(&chain).await.expect("sync before mine");
        assert_eq!(watcher.balance_for("vault"), 100_000);
        assert!(watcher.spending_txids().is_empty());
        assert!(matches!(
            chain.broadcast(&tx).await,
            Err(ChainError::Rejected(_))
        ));
        chain.mine(1);
        assert_eq!(
            chain.tx_presence(&txid).await.expect("presence"),
            TxPresence::Confirmed {
                height: chain.height()
            }
        );
        assert_eq!(chain.mempool_len(), 0);
        watcher.sync(&chain).await.expect("sync");
        assert_eq!(watcher.balance_for("vault"), 0);
        assert_eq!(watcher.balance_for("till"), 90_000);
        assert_eq!(watcher.spending_txids(), vec![txid]);
        assert!(!chain.is_unspent(&funded));
        assert!(watcher.seen_scripts().contains(&vault));
        assert!(watcher.reused_labels().is_empty());
    }

    #[tokio::test]
    async fn watcher_names_a_one_time_script_that_was_funded_again() {
        let chain = MemoryChain::new();
        let lock = ScriptBuf::from_bytes(vec![0x51]);
        let change = ScriptBuf::from_bytes(vec![0x53]);
        let mut watcher = ScriptWatcher::new(0);
        watcher.track(lock.clone(), "vault-pqsb:0");

        let funded = chain.fund(&lock, 50_000);
        watcher.sync(&chain).await.expect("sync");
        let tx = spend(funded, &change, 40_000, 0);
        chain.broadcast(&tx).await.expect("spend");
        chain.mine(1);
        watcher.sync(&chain).await.expect("spent");
        chain.fund(&lock, 10_000);
        watcher.sync(&chain).await.expect("reuse");
        assert_eq!(watcher.reused_labels(), vec!["vault-pqsb:0".to_string()]);
        assert!(watcher.seen_scripts().contains(&lock));
        assert!(watcher.live_scripts().contains(&lock));
    }

    #[test]
    fn inbound_credit_names_paying_vins() {
        let funding = OutPoint::null();
        let tx = Transaction {
            version: Version::TWO,
            lock_time: absolute::LockTime::ZERO,
            input: vec![TxIn {
                previous_output: funding,
                script_sig: ScriptBuf::new(),
                sequence: Sequence::MAX,
                witness: Witness::new(),
            }],
            output: vec![TxOut {
                value: Amount::from_sat(2_000),
                script_pubkey: ScriptBuf::from_bytes(vec![0x52]),
            }],
        };
        let credit = inbound_credit_from_tx(&tx, 0);
        assert_eq!(credit.paying_vins, vec![funding]);
        assert_eq!(credit.received_outpoint.vout, 0);
    }

    #[test]
    fn verbose_raw_tx_maps_mempool_and_confirmed() {
        assert_eq!(
            presence_from_raw_tx(&json!({"confirmations": 0})).expect("mempool"),
            TxPresence::Mempool
        );
        assert_eq!(
            presence_from_raw_tx(&json!({"confirmations": 3, "blockheight": 12})).expect("block"),
            TxPresence::Confirmed { height: 12 }
        );
        assert!(presence_from_raw_tx(&json!("deadbeef")).is_err());
        assert!(presence_from_raw_tx(&json!({"confirmations": 1})).is_err());
        assert!(is_missing_tx(
            "getrawtransaction: No such mempool or blockchain transaction"
        ));
        assert!(is_missing_tx("Transaction not found"));
        assert!(!is_missing_tx("connection refused"));
    }

    #[tokio::test]
    async fn unknown_txid_is_not_in_the_lab_mempool() {
        let chain = MemoryChain::new();
        let missing = Txid::from_byte_array([7; 32]);
        assert_eq!(
            chain.tx_presence(&missing).await.expect("presence"),
            TxPresence::Unknown
        );
    }
}
