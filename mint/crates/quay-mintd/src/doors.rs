use std::sync::Arc;

use async_trait::async_trait;
use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;
use mint_core::door::{Credit, Direction, Range};
use mint_core::{
    ChainSource, Cursor, DestinationName, Door, DoorError, DoorEvent, DoorRef, LabNetwork,
    LedgerStore, ScriptWatcher, Unit, WatchedDescriptor, connectors, unix_now,
};
use quay::ActionKind;
use tokio::sync::Mutex;

use crate::store::{EnclosureStore, OutgoingSlot};

/// Where a door reads its balance from.
pub enum BalanceSource {
    /// The enclosure journal. Used with CDK's fake backends on regtest.
    Journal,
    /// The LDK node's Lightning balance.
    #[cfg(feature = "ldk")]
    Ldk(Arc<cdk_ldk_node::CdkLdkNode>),
    /// A watch-only view of the till's on-chain addresses, built from the
    /// node through the block scanner.
    Watched {
        watcher: Arc<Mutex<ScriptWatcher>>,
        chain: Arc<dyn ChainSource>,
    },
}

/// A door backed by the enclosure journal, with a pluggable balance source.
pub struct JournalDoor {
    connector: String,
    unit: Unit,
    store: Arc<EnclosureStore>,
    ledger: LedgerStore,
    /// Destinations this door can open an outgoing slot toward.
    destinations: Vec<DestinationName>,
    balance: BalanceSource,
}

impl JournalDoor {
    pub fn new(
        connector: &str,
        unit: Unit,
        store: Arc<EnclosureStore>,
        ledger: LedgerStore,
        destinations: Vec<DestinationName>,
        balance: BalanceSource,
    ) -> Self {
        Self {
            connector: connector.to_string(),
            unit,
            store,
            ledger,
            destinations,
            balance,
        }
    }

    /// What the journal says the door should hold.
    pub fn expected_balance(&self) -> Result<u64, DoorError> {
        self.store
            .journal_net(&self.connector)
            .map_err(|err| DoorError::Backend(err.to_string()))
    }
}

#[async_trait]
impl Door for JournalDoor {
    fn connector(&self) -> &str {
        &self.connector
    }

    fn unit(&self) -> &Unit {
        &self.unit
    }

    async fn incoming(&self, since: Cursor) -> Result<Vec<Credit>, DoorError> {
        let entries = self
            .store
            .journal_entries(&self.connector, since.0, 1_000)
            .map_err(|err| DoorError::Backend(err.to_string()))?;
        Ok(entries
            .into_iter()
            .filter(|entry| entry.direction == "in")
            .map(|entry| Credit {
                cursor: Cursor(entry.seq),
                reference: entry.reference,
                amount: entry.amount,
                operation_id: entry.operation_id,
                at: entry.at,
            })
            .collect())
    }

    async fn request_outgoing(
        &self,
        destination: &DestinationName,
        amount: u64,
        intent_id: &str,
    ) -> Result<DoorRef, DoorError> {
        if self.connector != connectors::ONCHAIN {
            return Err(DoorError::Unsupported {
                door: self.connector.clone(),
                operation: "treasury moves",
            });
        }
        if !self.destinations.contains(destination) {
            return Err(DoorError::UnknownDestination(destination.to_string()));
        }
        let ledger = self
            .ledger
            .read()
            .map_err(|err| DoorError::Backend(err.to_string()))?;
        let intent =
            mint_core::controls::approved_movement(&ledger, intent_id, ActionKind::TillSweep)
                .ok_or_else(|| DoorError::NotApproved(intent_id.to_string()))?;
        if intent.destination.as_deref() != Some(destination.as_str())
            || intent.amount_minor != Some(amount)
            || intent.unit.as_deref() != Some(self.unit.as_str())
        {
            return Err(DoorError::NotApproved(intent_id.to_string()));
        }
        self.store
            .open_slot(&OutgoingSlot {
                intent_id: intent_id.to_string(),
                connector: self.connector.clone(),
                destination: destination.to_string(),
                unit: self.unit.to_string(),
                amount,
                state: "open".to_string(),
                created_at: unix_now(),
            })
            .map_err(|err| DoorError::Backend(err.to_string()))?;
        Ok(DoorRef(intent_id.to_string()))
    }

    async fn history(&self, range: Range) -> Result<Vec<DoorEvent>, DoorError> {
        let entries = self
            .store
            .journal_entries(&self.connector, range.from.0, range.limit)
            .map_err(|err| DoorError::Backend(err.to_string()))?;
        Ok(entries
            .into_iter()
            .map(|entry| DoorEvent {
                cursor: Cursor(entry.seq),
                direction: if entry.direction == "out" {
                    Direction::Out
                } else {
                    Direction::In
                },
                reference: entry.reference,
                amount: entry.amount,
                fee: entry.fee,
                operation_id: entry.operation_id,
                destination: entry.destination.and_then(|name| name.parse().ok()),
                at: entry.at,
            })
            .collect())
    }

    async fn balance(&self) -> Result<u64, DoorError> {
        match &self.balance {
            BalanceSource::Journal => self.expected_balance(),
            #[cfg(feature = "ldk")]
            BalanceSource::Ldk(node) => {
                Ok(node.node().list_balances().total_lightning_balance_sats)
            }
            BalanceSource::Watched { watcher, chain } => {
                let mut watcher = watcher.lock().await;
                watcher
                    .sync(chain.as_ref())
                    .await
                    .map_err(|err| DoorError::Backend(err.to_string()))?;
                Ok(watcher.balance_sat())
            }
        }
    }
}

/// The till's BIP84 receive and change descriptors, public half only. CDK's
/// BDK backend derives its wallet the same way from the same mnemonic.
pub fn till_descriptors(
    mnemonic: &bip39::Mnemonic,
    network: LabNetwork,
) -> Result<(WatchedDescriptor, WatchedDescriptor), crate::error::MintdError> {
    let secp = Secp256k1::new();
    let seed = mnemonic.to_seed_normalized("");
    let master = Xpriv::new_master(network.bitcoin(), &seed)
        .map_err(|err| crate::error::MintdError::Invalid(err.to_string()))?;
    let path: DerivationPath = "m/84'/1'/0'"
        .parse()
        .map_err(|err: bitcoin::bip32::Error| crate::error::MintdError::Invalid(err.to_string()))?;
    let account = master
        .derive_priv(&secp, &path)
        .map_err(|err| crate::error::MintdError::Invalid(err.to_string()))?;
    let xpub = Xpub::from_priv(&secp, &account);
    let origin = format!("[{}/84'/1'/0']", master.fingerprint(&secp));
    let receive = WatchedDescriptor::parse(&format!("wpkh({origin}{xpub}/0/*)"), network)?;
    let change = WatchedDescriptor::parse(&format!("wpkh({origin}{xpub}/1/*)"), network)?;
    Ok((receive, change))
}

/// A watcher over the first `lookahead` receive and change addresses.
pub fn till_watcher(
    receive: &WatchedDescriptor,
    change: &WatchedDescriptor,
    lookahead: u32,
    from_height: u32,
) -> Result<ScriptWatcher, crate::error::MintdError> {
    let mut watcher = ScriptWatcher::new(from_height);
    for (_, script) in receive.scripts(lookahead)? {
        watcher.track(script, "till");
    }
    for (_, script) in change.scripts(lookahead)? {
        watcher.track(script, "till");
    }
    Ok(watcher)
}

/// The door a payment method crosses.
pub fn connector_for_method(method: &str) -> &'static str {
    if method == crate::gatekeeper::METHOD_ONCHAIN {
        connectors::ONCHAIN
    } else {
        connectors::LIGHTNING
    }
}

#[cfg(feature = "alpha-stable-channels")]
pub mod stable_channels;
#[cfg(feature = "alpha-liquid")]
pub mod liquid_beachhead;
#[cfg(feature = "alpha-ark")]
pub mod ark_beachhead;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn till_descriptors_are_public_bip84() {
        let mnemonic = bip39::Mnemonic::parse(
            "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
        )
        .expect("mnemonic");
        let (receive, change) =
            till_descriptors(&mnemonic, LabNetwork::Regtest).expect("descriptors");
        assert!(
            receive
                .to_string()
                .starts_with("wpkh([73c5da0a/84'/1'/0']tpub")
        );
        assert!(change.to_string().contains("/1/*"));
        assert!(
            receive
                .address(0)
                .expect("address")
                .to_string()
                .starts_with("bcrt1q")
        );
        let watcher = till_watcher(&receive, &change, 5, 0).expect("watcher");
        assert!(watcher.is_tracked(&receive.script_pubkey(4).expect("script")));
    }
}
