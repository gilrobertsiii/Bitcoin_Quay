//! Public PQSB lock inventory.
//!
//! Espresso PQSB locks are one-time P2WSH scripts. This module holds the
//! **public** side: scriptPubKeys, addresses, level, and layout. Private
//! material never belongs in mint-core. SegWit pins only; PQSB-legacy is
//! refused.

use std::collections::HashSet;
use std::path::Path;
use std::str::FromStr;

use bitcoin::hashes::Hash;
use bitcoin::{Address, ScriptBuf, Transaction, Txid};
use serde::{Deserialize, Serialize};

use crate::chain::WatchedUtxo;
use crate::error::PqsbError;
use crate::network::LabNetwork;

/// Lab default classical security for PQSB-SegWit with pins.
pub const DEFAULT_LEVEL: u8 = 80;
/// Spike level used to probe BLVM relay before the lab default.
pub const SPIKE_LEVEL: u8 = 64;
/// Standard P2WSH PQSB spends are about 1,060 vB. Cap above that, below
/// anything that would need a miner side-channel.
pub const MAX_SEGWIT_VBYTES: u64 = 2_000;

/// The only layout Quay will fund or watch.
pub const LAYOUT_SEGWIT_PINS: &str = "segwit-p2wsh-pins";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum PqsbLayout {
    SegwitP2wshPins,
}

impl PqsbLayout {
    pub fn as_str(self) -> &'static str {
        LAYOUT_SEGWIT_PINS
    }
}

impl From<PqsbLayout> for String {
    fn from(value: PqsbLayout) -> Self {
        value.as_str().to_string()
    }
}

impl TryFrom<String> for PqsbLayout {
    type Error = PqsbError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl FromStr for PqsbLayout {
    type Err = PqsbError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim() {
            LAYOUT_SEGWIT_PINS => Ok(Self::SegwitP2wshPins),
            other => Err(PqsbError::Invalid(format!(
                "pqsb layout `{other}` is refused; only `{LAYOUT_SEGWIT_PINS}` (PQSB-SegWit) is supported. PQSB-legacy is a miner side-channel."
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PqsbLock {
    /// Consensus scriptPubKey, hex (P2WSH: `0020` + 32-byte hash).
    pub script_pubkey: String,
    pub address: String,
    pub level: u8,
    pub layout: PqsbLayout,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub funding_txid: Option<String>,
}

impl PqsbLock {
    pub fn script(&self) -> Result<ScriptBuf, PqsbError> {
        parse_script_hex(&self.script_pubkey)
    }

    pub fn address(&self, network: LabNetwork) -> Result<Address, PqsbError> {
        parse_address(&self.address, network).ok_or_else(|| {
            PqsbError::Invalid(format!(
                "lock address `{}` is not valid on {}",
                self.address,
                network.chain_name()
            ))
        })
    }

    pub fn matches_network(&self, network: LabNetwork) -> Result<(), PqsbError> {
        let script = self.script()?;
        if !script.is_p2wsh() {
            return Err(PqsbError::Invalid(format!(
                "lock `{}` is not P2WSH",
                self.address
            )));
        }
        let from_script = Address::from_script(&script, network.bitcoin()).map_err(|err| {
            PqsbError::Invalid(format!("lock `{}` is not an address: {err}", self.address))
        })?;
        let listed = self.address(network)?;
        if from_script != listed {
            return Err(PqsbError::Invalid(format!(
                "lock address `{}` does not match script_pubkey",
                self.address
            )));
        }
        Ok(())
    }
}

/// Public inventory of one-time PQSB locks for one named destination.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PqsbLockIndex {
    pub layout: PqsbLayout,
    pub level: u8,
    pub locks: Vec<PqsbLock>,
}

impl PqsbLockIndex {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, PqsbError> {
        let text =
            std::fs::read_to_string(path.as_ref()).map_err(|err| PqsbError::Io(err.to_string()))?;
        Self::from_json(&text)
    }

    pub fn from_json(text: &str) -> Result<Self, PqsbError> {
        serde_json::from_str(text).map_err(|err| PqsbError::Parse(err.to_string()))
    }

    pub fn validate(&self, network: LabNetwork) -> Result<(), PqsbError> {
        if !matches!(self.level, SPIKE_LEVEL | DEFAULT_LEVEL) {
            return Err(PqsbError::Invalid(format!(
                "pqsb level {} is refused in the lab; use {SPIKE_LEVEL} or {DEFAULT_LEVEL}",
                self.level
            )));
        }
        if self.locks.is_empty() {
            return Err(PqsbError::Invalid(
                "pqsb lock index has no locks".to_string(),
            ));
        }
        let mut seen = HashSet::new();
        for lock in &self.locks {
            if lock.level != self.level {
                return Err(PqsbError::Invalid(format!(
                    "lock `{}` is level {}; the index is {}",
                    lock.address, lock.level, self.level
                )));
            }
            if lock.layout != self.layout {
                return Err(PqsbError::Invalid(format!(
                    "lock `{}` is not {}",
                    lock.address,
                    self.layout.as_str()
                )));
            }
            lock.matches_network(network)?;
            let script = lock.script()?;
            if !seen.insert(script) {
                return Err(PqsbError::Invalid(format!(
                    "lock `{}` appears twice; PQSB locks are one-time",
                    lock.address
                )));
            }
        }
        Ok(())
    }

    pub fn scripts(&self) -> Result<Vec<(usize, ScriptBuf)>, PqsbError> {
        self.locks
            .iter()
            .enumerate()
            .map(|(index, lock)| Ok((index, lock.script()?)))
            .collect()
    }

    pub fn next_unused<'a>(&'a self, spent: &HashSet<ScriptBuf>) -> Option<&'a PqsbLock> {
        self.locks.iter().find(|lock| {
            lock.script()
                .ok()
                .is_some_and(|script| !spent.contains(&script))
        })
    }

    pub fn lock_index_of(&self, script: &ScriptBuf) -> Option<usize> {
        self.locks
            .iter()
            .position(|lock| lock.script().ok().as_ref() == Some(script))
    }

    pub fn is_lock_script(&self, script: &ScriptBuf) -> bool {
        self.lock_index_of(script).is_some()
    }

    /// Locks that already record a funding txid in the public index.
    pub fn funded_scripts(&self) -> HashSet<ScriptBuf> {
        self.locks
            .iter()
            .filter(|lock| lock.funding_txid.is_some())
            .filter_map(|lock| lock.script().ok())
            .collect()
    }
}

/// True when `request` is the address of the next unused lock.
pub fn pays_pqsb(
    index: &PqsbLockIndex,
    spent: &HashSet<ScriptBuf>,
    request: &str,
    network: LabNetwork,
) -> bool {
    let Some(lock) = index.next_unused(spent) else {
        return false;
    };
    let Ok(expected) = lock.address(network) else {
        return false;
    };
    parse_address(request, network).is_some_and(|got| got == expected)
}

/// Result of a keyless policy check on a raw PQSB-SegWit spend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PqsbSpendCheck {
    pub txid: Txid,
    pub fee: u64,
    pub spent_lock: usize,
    pub change_lock: Option<usize>,
}

/// Policy for a PQSB vault rebalance. Script validity is **not** decided
/// here; a sidecar must have already run Bitcoin Core's consensus library.
/// This checks one-time inventory, till amount, change, fee, and vsize.
pub fn check_pqsb_spend(
    tx: &Transaction,
    inventory: &PqsbLockIndex,
    utxos: &[WatchedUtxo],
    amount: u64,
    till: &ScriptBuf,
    max_fee_sat: u64,
) -> Result<PqsbSpendCheck, PqsbError> {
    let refuse = |why: String| Err(PqsbError::Invalid(why));
    if tx.input.len() != 1 {
        return refuse("a pqsb spend must consume exactly one lock".to_string());
    }
    let vbytes = u64::from(tx.vsize().try_into().unwrap_or(u32::MAX));
    if vbytes > MAX_SEGWIT_VBYTES {
        return refuse(format!(
            "pqsb spend is {vbytes} vB; SegWit pins must stay at or under {MAX_SEGWIT_VBYTES} vB"
        ));
    }

    let input = &tx.input[0];
    let Some(utxo) = utxos
        .iter()
        .find(|utxo| utxo.outpoint == input.previous_output)
    else {
        return refuse("the input is not a confirmed, unspent pqsb lock".to_string());
    };
    let spent_script = &utxo.txout.script_pubkey;
    let Some(spent_lock) = inventory.lock_index_of(spent_script) else {
        return refuse("the input is not in the pqsb lock inventory".to_string());
    };

    let mut till_paid = 0u64;
    let mut change_lock = None;
    for (index, output) in tx.output.iter().enumerate() {
        if output.script_pubkey == *till {
            if till_paid > 0 {
                return refuse("the spend pays the till more than once".to_string());
            }
            till_paid = output.value.to_sat();
            continue;
        }
        match inventory.lock_index_of(&output.script_pubkey) {
            Some(lock_index) if lock_index == spent_lock => {
                return refuse(
                    "change returns to the spent lock; pqsb locks are one-time".to_string(),
                );
            }
            Some(lock_index) => {
                if change_lock.is_some() {
                    return refuse("the spend has more than one change lock".to_string());
                }
                change_lock = Some(lock_index);
            }
            None => {
                return refuse(format!(
                    "output {index} is neither the till nor a fresh unused lock"
                ));
            }
        }
    }
    if till_paid != amount {
        return refuse(format!("the till is paid {till_paid} sat, not {amount}"));
    }
    if let Some(change) = change_lock {
        let change_script = inventory.locks[change].script()?;
        if utxos
            .iter()
            .any(|utxo| utxo.txout.script_pubkey == change_script)
        {
            return refuse("change pays a lock that is already funded".to_string());
        }
    }

    let value_in = utxo.txout.value.to_sat();
    let value_out: u64 = tx.output.iter().map(|out| out.value.to_sat()).sum();
    if value_out > value_in {
        return refuse("outputs exceed the lock".to_string());
    }
    let fee = value_in - value_out;
    if fee > max_fee_sat {
        return refuse(format!("fee {fee} sat is above the cap {max_fee_sat}"));
    }

    Ok(PqsbSpendCheck {
        txid: tx.compute_txid(),
        fee,
        spent_lock,
        change_lock,
    })
}

pub fn parse_address(request: &str, network: LabNetwork) -> Option<Address> {
    request
        .trim()
        .parse::<bitcoin::Address<bitcoin::address::NetworkUnchecked>>()
        .ok()?
        .require_network(network.bitcoin())
        .ok()
}

fn parse_script_hex(hex: &str) -> Result<ScriptBuf, PqsbError> {
    let hex = hex.trim();
    if hex.is_empty() || !hex.len().is_multiple_of(2) {
        return Err(PqsbError::Invalid(format!(
            "script_pubkey `{hex}` is not even-length hex"
        )));
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    let chars: Vec<char> = hex.chars().collect();
    for pair in chars.chunks(2) {
        let octet = format!("{}{}", pair[0], pair[1]);
        let byte = u8::from_str_radix(&octet, 16)
            .map_err(|_| PqsbError::Invalid(format!("script_pubkey `{hex}` is not hex")))?;
        bytes.push(byte);
    }
    Ok(ScriptBuf::from_bytes(bytes))
}

/// Builds a public lock row for tests and lab inventories.
pub fn lock_from_hash(
    hash: [u8; 32],
    level: u8,
    network: LabNetwork,
) -> Result<PqsbLock, PqsbError> {
    let script = ScriptBuf::new_p2wsh(&bitcoin::WScriptHash::from_byte_array(hash));
    let address = Address::from_script(&script, network.bitcoin())
        .map_err(|err| PqsbError::Invalid(format!("could not encode p2wsh address: {err}")))?;
    Ok(PqsbLock {
        script_pubkey: hex_encode(script.as_bytes()),
        address: address.to_string(),
        level,
        layout: PqsbLayout::SegwitP2wshPins,
        funding_txid: None,
    })
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitcoin::absolute::LockTime;
    use bitcoin::hashes::Hash;
    use bitcoin::transaction::Version;
    use bitcoin::{Amount, Network, OutPoint, Sequence, TxIn, TxOut, Witness};

    const NET: LabNetwork = LabNetwork::Regtest;

    fn index(hashes: &[[u8; 32]]) -> PqsbLockIndex {
        let locks = hashes
            .iter()
            .map(|hash| lock_from_hash(*hash, DEFAULT_LEVEL, NET).expect("lock"))
            .collect();
        let index = PqsbLockIndex {
            layout: PqsbLayout::SegwitP2wshPins,
            level: DEFAULT_LEVEL,
            locks,
        };
        index.validate(NET).expect("valid");
        index
    }

    fn utxo(lock: &PqsbLock, value: u64) -> WatchedUtxo {
        WatchedUtxo {
            outpoint: OutPoint {
                txid: Txid::from_byte_array([1u8; 32]),
                vout: 0,
            },
            txout: TxOut {
                value: Amount::from_sat(value),
                script_pubkey: lock.script().expect("script"),
            },
            height: 1,
            label: "vault-pqsb:0".into(),
        }
    }

    fn spend(from: &WatchedUtxo, outputs: Vec<(ScriptBuf, u64)>) -> Transaction {
        Transaction {
            version: Version::TWO,
            lock_time: LockTime::ZERO,
            input: vec![TxIn {
                previous_output: from.outpoint,
                script_sig: ScriptBuf::new(),
                sequence: Sequence::MAX,
                witness: Witness::new(),
            }],
            output: outputs
                .into_iter()
                .map(|(script_pubkey, value)| TxOut {
                    value: Amount::from_sat(value),
                    script_pubkey,
                })
                .collect(),
        }
    }

    #[test]
    fn legacy_layout_is_refused() {
        let err = "legacy".parse::<PqsbLayout>().expect_err("legacy");
        assert!(err.to_string().contains("PQSB-legacy"), "{err}");
    }

    #[test]
    fn next_unused_skips_spent_locks() {
        let inventory = index(&[[0x11; 32], [0x22; 32]]);
        let first = inventory.locks[0].script().expect("script");
        let mut spent = HashSet::new();
        assert_eq!(
            inventory
                .next_unused(&spent)
                .map(|lock| lock.address.as_str()),
            Some(inventory.locks[0].address.as_str())
        );
        spent.insert(first);
        assert_eq!(
            inventory
                .next_unused(&spent)
                .map(|lock| lock.address.as_str()),
            Some(inventory.locks[1].address.as_str())
        );
        assert!(pays_pqsb(
            &inventory,
            &spent,
            &inventory.locks[1].address,
            NET
        ));
        assert!(!pays_pqsb(
            &inventory,
            &spent,
            &inventory.locks[0].address,
            NET
        ));
        let stranger = Address::from_script(
            &ScriptBuf::new_p2wsh(&bitcoin::WScriptHash::from_byte_array([0x99; 32])),
            Network::Regtest,
        )
        .expect("addr")
        .to_string();
        assert!(!pays_pqsb(&inventory, &spent, &stranger, NET));
        assert!(!pays_pqsb(
            &inventory,
            &spent,
            "bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080",
            NET
        ));
    }

    #[test]
    fn duplicate_locks_are_refused() {
        let lock = lock_from_hash([0x33; 32], DEFAULT_LEVEL, NET).expect("lock");
        let index = PqsbLockIndex {
            layout: PqsbLayout::SegwitP2wshPins,
            level: DEFAULT_LEVEL,
            locks: vec![lock.clone(), lock],
        };
        let err = index.validate(NET).expect_err("dup");
        assert!(err.to_string().contains("one-time"), "{err}");
    }

    #[test]
    fn spend_policy_pays_the_till_and_change_to_a_fresh_lock() {
        let inventory = index(&[[0x11; 32], [0x22; 32]]);
        let funded = utxo(&inventory.locks[0], 100_000);
        let till = ScriptBuf::new_p2wsh(&bitcoin::WScriptHash::from_byte_array([0xaa; 32]));
        let change = inventory.locks[1].script().expect("change");
        let tx = spend(&funded, vec![(till.clone(), 80_000), (change, 19_000)]);
        let checked = check_pqsb_spend(
            &tx,
            &inventory,
            std::slice::from_ref(&funded),
            80_000,
            &till,
            5_000,
        )
        .expect("ok");
        assert_eq!(checked.spent_lock, 0);
        assert_eq!(checked.change_lock, Some(1));
        assert_eq!(checked.fee, 1_000);
    }

    #[test]
    fn spend_policy_refuses_reuse_and_a_raw_stranger() {
        let inventory = index(&[[0x11; 32], [0x22; 32]]);
        let funded = utxo(&inventory.locks[0], 100_000);
        let till = ScriptBuf::new_p2wsh(&bitcoin::WScriptHash::from_byte_array([0xaa; 32]));
        let reuse = spend(
            &funded,
            vec![
                (till.clone(), 80_000),
                (inventory.locks[0].script().expect("same"), 19_000),
            ],
        );
        let err = check_pqsb_spend(
            &reuse,
            &inventory,
            std::slice::from_ref(&funded),
            80_000,
            &till,
            5_000,
        )
        .expect_err("reuse");
        assert!(err.to_string().contains("one-time"), "{err}");

        let stranger = ScriptBuf::new_p2wsh(&bitcoin::WScriptHash::from_byte_array([0xee; 32]));
        let stray = spend(&funded, vec![(till.clone(), 80_000), (stranger, 19_000)]);
        let err = check_pqsb_spend(&stray, &inventory, &[funded], 80_000, &till, 5_000)
            .expect_err("stranger");
        assert!(err.to_string().contains("neither the till"), "{err}");
    }

    #[test]
    fn not_active_is_the_spend_path_until_activation() {
        assert_eq!(
            PqsbError::NotActive.to_string(),
            "alpha feature `pqsb` is armed but not active in this release"
        );
    }
}
