use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use ldk_node::lightning::ln::msgs::SocketAddress;
use ldk_node::lightning_invoice::{Bolt11Invoice, Bolt11InvoiceDescription, Description};
use ldk_node::{Builder, Event, Node};

/// The lab's liquidity provider: a second LDK node on the regtest chain.
/// It is a vendor behind the Lightning door. It holds its own channel keys,
/// never a mint or vault key, and it pays and receives on members' behalf
/// only in the sense that it is the rest of the Lightning network.
pub struct LabLp {
    node: Arc<Node>,
}

pub type LpResult<T> = Result<T, String>;

fn err(error: impl std::fmt::Display) -> String {
    error.to_string()
}

impl LabLp {
    pub fn start(dir: &Path, rpc: (&str, u16, &str, &str), listen: &str) -> LpResult<Self> {
        let (host, port, user, password) = rpc;
        let mut builder = Builder::new();
        builder.set_network(bitcoin::Network::Regtest);
        builder.set_chain_source_bitcoind_rpc(
            host.to_string(),
            port,
            user.to_string(),
            password.to_string(),
        );
        builder.set_storage_dir_path(dir.display().to_string());
        builder
            .set_listening_addresses(vec![
                SocketAddress::from_str(listen).map_err(|_| "bad listen address")?,
            ])
            .map_err(err)?;
        let node = builder.build().map_err(err)?;
        node.start().map_err(err)?;
        Ok(Self {
            node: Arc::new(node),
        })
    }

    pub fn node_id(&self) -> String {
        self.node.node_id().to_string()
    }

    pub fn new_address(&self) -> LpResult<String> {
        Ok(self
            .node
            .onchain_payment()
            .new_address()
            .map_err(err)?
            .to_string())
    }

    pub fn sync(&self) -> LpResult<()> {
        self.node.sync_wallets().map_err(err)
    }

    pub fn onchain_balance(&self) -> u64 {
        self.node.list_balances().spendable_onchain_balance_sats
    }

    pub fn open_channel(
        &self,
        peer: &str,
        address: &str,
        sats: u64,
        push_msat: u64,
    ) -> LpResult<()> {
        let peer = ldk_node::bitcoin::secp256k1::PublicKey::from_str(peer).map_err(err)?;
        let address = SocketAddress::from_str(address).map_err(|_| "bad peer address")?;
        self.node
            .open_channel(peer, address, sats, Some(push_msat), None)
            .map_err(err)?;
        Ok(())
    }

    pub fn usable_channels(&self) -> usize {
        self.node
            .list_channels()
            .iter()
            .filter(|channel| channel.is_usable)
            .count()
    }

    /// One line per channel, for diagnosing a channel that will not open.
    pub fn channel_summary(&self) -> Vec<String> {
        self.node
            .list_channels()
            .iter()
            .map(|channel| {
                format!(
                    "funding={:?} confirmations={:?}/{:?} ready={} usable={}",
                    channel.funding_txo,
                    channel.confirmations,
                    channel.confirmations_required,
                    channel.is_channel_ready,
                    channel.is_usable
                )
            })
            .collect()
    }

    pub fn invoice(&self, amount_sat: u64) -> LpResult<String> {
        let description = Bolt11InvoiceDescription::Direct(
            Description::new("lab LP invoice".to_string()).map_err(err)?,
        );
        Ok(self
            .node
            .bolt11_payment()
            .receive(amount_sat * 1_000, &description, 3_600)
            .map_err(err)?
            .to_string())
    }

    pub fn pay(&self, invoice: &str) -> LpResult<()> {
        let invoice = Bolt11Invoice::from_str(invoice).map_err(err)?;
        self.node
            .bolt11_payment()
            .send(&invoice, None)
            .map_err(err)?;
        Ok(())
    }

    /// Handles queued events and reports payments that finished.
    pub fn drain_events(&self) -> Vec<String> {
        let mut seen = Vec::new();
        while let Some(event) = self.node.next_event() {
            let label = match &event {
                Event::PaymentSuccessful { .. } => "payment_successful",
                Event::PaymentFailed { .. } => "payment_failed",
                Event::PaymentReceived { .. } => "payment_received",
                Event::ChannelReady { .. } => "channel_ready",
                Event::ChannelClosed { .. } => "channel_closed",
                _ => "other",
            };
            seen.push(label.to_string());
            if self.node.event_handled().is_err() {
                break;
            }
        }
        seen
    }

    /// Polls until `check` holds, handling events and syncing as it waits.
    pub async fn wait_for(
        &self,
        what: &str,
        timeout: Duration,
        check: impl Fn(&Self) -> bool,
    ) -> LpResult<()> {
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            self.drain_events();
            let _ = self.sync();
            if check(self) {
                return Ok(());
            }
            if tokio::time::Instant::now() > deadline {
                return Err(format!("timed out waiting for {what}"));
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }

    pub fn stop(&self) {
        let _ = self.node.stop();
    }
}
