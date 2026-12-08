use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use bitcoin::Address;
use mint_auditor::{AuditReport, Auditor, MintAdmin};
use mint_core::tokens::hash_token;
use mint_core::{ChainSource, LabNetwork, LedgerStore, MemoryChain, MintdConfig, OperationId};
use mint_vault::lab::{LabKey, lab_key};
use mint_vault::{
    BsslTemplate, LabCoSigner, MintAdminResolver, Vault, VaultGate, VaultPolicy, WatchedVault,
    sign_psbt,
};
use quay::{ActionKind, Decision, GovernedRequest, Ledger, Profile, Role, actor};
use quay_mintd::EnclosedMint;
use rand::RngCore;

use crate::byow::{self, format_byow_inbound_detail, refuse_non_byo_source};
use crate::core_bank::CoreBank;
use crate::desk::{Desk, MeltResult};

pub const NET: LabNetwork = LabNetwork::Regtest;
pub const TREASURY: &str = "treasury";
pub const LIGHTNING: &str = "lightning-ops";
pub const VAULT: &str = "vault-reserve";
pub const TILL: &str = "till-onchain";

/// Knobs for one lab run.
#[derive(Debug, Clone)]
pub struct LabOptions {
    /// Quay profile under `quay/profiles/` (without `.toml`).
    pub profile: &'static str,
    /// Adds the fake on-chain door, the till and vault destinations, a
    /// BitVault B-SSL vault on the in-memory chain, and a vault gate.
    pub onchain: bool,
    pub threshold_sat: u64,
    pub vault_delay_blocks: u32,
    pub vault_funding_sat: u64,
}

impl Default for LabOptions {
    fn default() -> Self {
        Self {
            profile: "credit-union-mint",
            onchain: false,
            threshold_sat: 5_000_000,
            vault_delay_blocks: 6,
            vault_funding_sat: 1_000_000,
        }
    }
}

pub struct LabTokens {
    pub admin: String,
    pub auditor: String,
    pub treasury: String,
    pub lightning: String,
}

pub struct LabVault {
    pub key_a: LabKey,
    pub key_b: LabKey,
    pub key_c: LabKey,
    pub vault: Arc<WatchedVault>,
    pub gate: VaultGate,
}

/// A whole enclosed mint on one machine: the core bank, two desks, the mint
/// with CDK's fake backends behind the HTTP enclosure, and optionally a
/// BitVault vault and its gate on an in-memory regtest chain.
pub struct Lab {
    pub dir: PathBuf,
    pub config: MintdConfig,
    pub mint: Arc<EnclosedMint>,
    pub cashu_url: String,
    pub admin_url: String,
    pub ledger: LedgerStore,
    pub chain: Arc<MemoryChain>,
    pub core: CoreBank,
    pub treasury: Desk,
    pub lightning: Desk,
    pub tokens: LabTokens,
    pub vault: Option<LabVault>,
    server: tokio::task::JoinHandle<()>,
}

impl Drop for Lab {
    fn drop(&mut self) {
        self.server.abort();
    }
}

fn token() -> String {
    let mut bytes = [0u8; 24];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn seed() -> [u8; 64] {
    let mut bytes = [0u8; 64];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes
}

pub fn repo_profile(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../quay/profiles")
        .join(format!("{name}.toml"))
}

fn unique_dir(tag: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("quay-lab-{tag}-{stamp}"))
}

pub type LabResult<T> = Result<T, String>;

fn err(error: impl std::fmt::Display) -> String {
    error.to_string()
}

impl Lab {
    pub async fn start(tag: &str, options: LabOptions) -> LabResult<Self> {
        let dir = unique_dir(tag);
        std::fs::create_dir_all(dir.join("secrets")).map_err(err)?;

        let profile_text = std::fs::read_to_string(repo_profile(options.profile))
            .map_err(err)?
            .replace(
                "amount_minor = 5_000_000",
                &format!("amount_minor = {}", options.threshold_sat),
            );
        let profile = Profile::from_toml_str(&profile_text).map_err(err)?;
        let ledger = LedgerStore::open(dir.join("quay-ledger.json"), "lab");
        ledger
            .create_if_missing(&Ledger::from_profile(profile))
            .map_err(err)?;

        let tokens = LabTokens {
            admin: token(),
            auditor: token(),
            treasury: token(),
            lightning: token(),
        };
        std::fs::write(dir.join("secrets/auditor.token"), &tokens.auditor).map_err(err)?;
        let mut entropy = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut entropy);
        let mnemonic = bip39::Mnemonic::from_entropy(&entropy).map_err(err)?;
        std::fs::write(dir.join("secrets/mint.mnemonic"), mnemonic.to_string()).map_err(err)?;

        let chain = Arc::new(MemoryChain::new());
        let keys = if options.onchain {
            Some((
                lab_key(&seed()[..32], NET).map_err(err)?,
                lab_key(&seed()[..32], NET).map_err(err)?,
                lab_key(&seed()[..32], NET).map_err(err)?,
            ))
        } else {
            None
        };
        let policy = keys.as_ref().map(|(a, b, c)| {
            VaultPolicy::Bitvault(BsslTemplate {
                key_a: a.expression.clone(),
                key_b: b.expression.clone(),
                key_c: c.expression.clone(),
                delay_blocks: options.vault_delay_blocks,
                fallback_height: 52_560,
                recovery_height: 157_680,
            })
        });

        let cashu = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .map_err(err)?;
        let admin = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .map_err(err)?;
        let cashu_addr = cashu.local_addr().map_err(err)?;
        let admin_addr = admin.local_addr().map_err(err)?;

        let onchain = match &policy {
            Some(policy) => format!(
                r#"
[onchain]
backend = "fake"

[destinations.{TILL}]
role = "till"

[destinations.{VAULT}]
role = "vault"
descriptor = "{}"
"#,
                policy.descriptor_string()
            ),
            None => String::new(),
        };
        let config_text = format!(
            r#"
network = "regtest"

[node]
rpc_url = "http://127.0.0.1:18443"
auth = {{ kind = "cookie", path = "unused.cookie" }}

[quay]
ledger = "{ledger}"
service_id = "quay-mintd"

[enclosure]
listen = "{cashu_addr}"
admin_listen = "{admin_addr}"
admin_token_sha256 = "{admin_hash}"
auditor_token_sha256 = "{auditor_hash}"

[[desks]]
name = "{TREASURY}"
token_sha256 = "{treasury_hash}"
treasury = true

[[desks]]
name = "{LIGHTNING}"
token_sha256 = "{lightning_hash}"

[mint]
data_dir = "{data}"
units = ["sat"]
reserve_close_after_secs = 3600
sync_interval_secs = 3600

[signatory]
mode = "embedded"
mnemonic_file = "{mnemonic}"

[lightning]
backend = "fake"
{onchain}
"#,
            ledger = dir.join("quay-ledger.json").display(),
            admin_hash = hash_token(&tokens.admin),
            auditor_hash = hash_token(&tokens.auditor),
            treasury_hash = hash_token(&tokens.treasury),
            lightning_hash = hash_token(&tokens.lightning),
            data = dir.join("mint").display(),
            mnemonic = dir.join("secrets/mint.mnemonic").display(),
        );
        std::fs::write(dir.join("mint.toml"), &config_text).map_err(err)?;
        let config = MintdConfig::from_toml_str(&config_text).map_err(err)?;

        let mint = EnclosedMint::start(config.clone(), chain.clone() as Arc<dyn ChainSource>)
            .await
            .map_err(err)?;
        let serving = mint.clone();
        let server = tokio::spawn(async move {
            if let Err(error) = quay_mintd::serve(serving, cashu, admin).await {
                eprintln!("lab mint stopped: {error}");
            }
        });
        let cashu_url = format!("http://{cashu_addr}");
        let admin_url = format!("http://{admin_addr}");

        let treasury = Desk::connect(&cashu_url, TREASURY, &tokens.treasury, seed()).await?;
        let lightning = Desk::connect(&cashu_url, LIGHTNING, &tokens.lightning, seed()).await?;

        let vault = match (keys, policy) {
            (Some((key_a, key_b, key_c)), Some(policy)) => {
                let vault = Arc::new(
                    WatchedVault::new(
                        VAULT.parse().map_err(err)?,
                        policy,
                        NET,
                        20,
                        0,
                        chain.clone() as Arc<dyn ChainSource>,
                    )
                    .map_err(err)?,
                );
                chain.fund(
                    &vault.descriptor().script_pubkey(0).map_err(err)?,
                    options.vault_funding_sat,
                );
                let gate = VaultGate::new(
                    NET,
                    LedgerStore::open(dir.join("quay-ledger.json"), "vault-gate"),
                    vec![vault.clone()],
                    Arc::new(LabCoSigner::new(key_c.master, NET).map_err(err)?),
                    Arc::new(MintAdminResolver::new(
                        admin_url.clone(),
                        tokens.auditor.clone(),
                        NET,
                    )),
                    5_000,
                    dir.join("gate-pending.json"),
                )
                .map_err(err)?;
                Some(LabVault {
                    key_a,
                    key_b,
                    key_c,
                    vault,
                    gate,
                })
            }
            _ => None,
        };

        Ok(Self {
            dir,
            config,
            mint,
            cashu_url,
            admin_url,
            ledger,
            chain,
            core: CoreBank::new(),
            treasury,
            lightning,
            tokens,
            vault,
            server,
        })
    }

    /// A Maker proposes and a Checker (or Compliance, for threshold
    /// releases) approves.
    pub fn approve(&self, request: GovernedRequest) -> LabResult<String> {
        let decider = if request.kind == ActionKind::ThresholdRelease {
            actor("compliance-1", Role::Compliance)
        } else {
            actor("checker-1", Role::Checker)
        };
        self.ledger
            .update_as(|ledger| {
                let id = ledger.create_governed_intent(
                    &actor("maker-1", Role::Maker),
                    request,
                    &mint_core::now_rfc3339(),
                )?;
                ledger.decide(&decider, &id, Decision::Approve, &mint_core::now_rfc3339())?;
                Ok(id)
            })
            .map_err(err)
    }

    pub fn read_ledger(&self) -> LabResult<Ledger> {
        self.ledger.read().map_err(err)
    }

    /// A member receives over Lightning: the core opens the operation, the
    /// Lightning desk takes a quote under it, the payer pays, the desk
    /// issues notes, and the core credits the member.
    pub async fn member_receive(&self, member: &str, amount: u64) -> LabResult<OperationId> {
        let operation = self.core.begin_receive(member, amount).map_err(err)?;
        self.receive_for(&operation, amount, None).await?;
        self.core.credit(&operation).map_err(err)?;
        Ok(operation)
    }

    /// Member receives over Lightning with a catalogued BYO source wallet id.
    /// The Lightning desk still binds `X-Quay-Operation-Id`; CDK's fake wallet
    /// stands in for the member pay. Quay records attribution only.
    pub async fn member_receive_with_source(
        &self,
        member: &str,
        amount: u64,
        source_wallet: &str,
    ) -> LabResult<OperationId> {
        self.member_receive_with_source_evidence(member, amount, source_wallet, None)
            .await
    }

    /// Same as [`member_receive_with_source`], with optional last-hop evidence
    /// (routing hint only — not member identity).
    pub async fn member_receive_with_source_evidence(
        &self,
        member: &str,
        amount: u64,
        source_wallet: &str,
        last_hop_pubkey: Option<&str>,
    ) -> LabResult<OperationId> {
        refuse_non_byo_source(source_wallet)?;
        let operation = self.core.begin_receive(member, amount).map_err(err)?;
        self.receive_for_evidence(&operation, amount, Some(source_wallet), last_hop_pubkey)
            .await?;
        self.core.credit(&operation).map_err(err)?;
        Ok(operation)
    }

    /// The desk half of a receive, for an operation the core already opened.
    pub async fn receive_for(
        &self,
        operation: &OperationId,
        amount: u64,
        source_wallet: Option<&str>,
    ) -> LabResult<String> {
        self.receive_for_evidence(operation, amount, source_wallet, None)
            .await
    }

    pub async fn receive_for_evidence(
        &self,
        operation: &OperationId,
        amount: u64,
        source_wallet: Option<&str>,
        last_hop_pubkey: Option<&str>,
    ) -> LabResult<String> {
        let (quote, invoice) = self.lightning.receive_lightning(operation, amount).await?;
        if let Some(source) = source_wallet {
            let payment_hash = byow::bolt11_payment_hash(&invoice)?;
            self.record_byow_inbound(
                operation,
                source,
                &quote,
                &payment_hash,
                last_hop_pubkey,
            )?;
        }
        self.lightning
            .wait_paid(&quote, Duration::from_secs(15))
            .await?;
        self.lightning.issue(&quote).await?;
        Ok(quote)
    }

    fn record_byow_inbound(
        &self,
        operation: &OperationId,
        source_wallet: &str,
        quote_id: &str,
        payment_hash: &str,
        last_hop_pubkey: Option<&str>,
    ) -> LabResult<()> {
        let mut detail = format_byow_inbound_detail(source_wallet, quote_id, payment_hash);
        if let Some(pubkey) = last_hop_pubkey {
            detail.push_str(&format!(" last_hop={pubkey}"));
        }
        self.ledger
            .record_observation(
                "mint.byow_inbound",
                &detail,
                Some(operation.as_str()),
                &mint_core::now_rfc3339(),
            )
            .map_err(err)
    }

    /// A member pays a Lightning invoice: the core debits, the Lightning
    /// desk melts under the operation id, and the core settles or reverses.
    pub async fn member_pay(
        &self,
        member: &str,
        amount: u64,
        invoice: &str,
    ) -> LabResult<(OperationId, MeltResult)> {
        let operation = self.core.begin_pay(member, amount).map_err(err)?;
        match self.lightning.pay_lightning(&operation, invoice).await {
            Ok(result) if result.paid => {
                self.core.settle(&operation).map_err(err)?;
                Ok((operation, result))
            }
            Ok(result) => {
                self.core.reverse(&operation).map_err(err)?;
                Ok((operation, result))
            }
            Err(error) => {
                self.core.reverse(&operation).map_err(err)?;
                Err(error)
            }
        }
    }

    pub fn invoice(amount_sat: u64) -> String {
        cdk_fake_wallet::create_fake_invoice(amount_sat * 1_000, "lab payment".to_string())
            .to_string()
    }

    /// An invoice CDK's fake backend will fail to pay.
    pub fn failing_invoice(amount_sat: u64) -> String {
        let description = serde_json::json!({
            "pay_invoice_state": "FAILED",
            "check_payment_state": "FAILED",
            "pay_err": true,
            "check_err": false,
        });
        cdk_fake_wallet::create_fake_invoice(amount_sat * 1_000, description.to_string())
            .to_string()
    }

    fn vault(&self) -> LabResult<&LabVault> {
        self.vault
            .as_ref()
            .ok_or_else(|| "this lab was started without the on-chain door".to_string())
    }

    /// The full refill: an approved rebalance, the treasury's on-chain quote
    /// under its id, key A's signature, the gate's co-signature and delay,
    /// release on chain, then issuance to the treasury desk.
    pub async fn refill_from_vault(&self, amount: u64) -> LabResult<(String, bitcoin::Txid)> {
        let lab_vault = self.vault()?;
        let intent = self.approve(GovernedRequest::movement(
            ActionKind::VaultRebalance,
            mint_core::connectors::BITVAULT,
            TILL,
            "sat",
            amount,
            "treasury-ticket",
        ))?;
        let intent_op: OperationId = intent.parse().map_err(err)?;
        let (quote, address) = self.treasury.receive_onchain(&intent_op).await?;
        let address: Address = address
            .parse::<Address<bitcoin::address::NetworkUnchecked>>()
            .map_err(err)?
            .require_network(NET.bitcoin())
            .map_err(err)?;
        let mut psbt = lab_vault
            .vault
            .propose_spend(amount, &address.script_pubkey(), 1_000)
            .await
            .map_err(err)?;
        sign_psbt(&mut psbt, &lab_vault.key_a.master).map_err(err)?;
        let spend = lab_vault.gate.cosign(&intent, psbt).await.map_err(err)?;
        self.chain.mine(self.config_delay(lab_vault));
        let released = lab_vault.gate.release_due().await.map_err(err)?;
        if released != vec![spend.txid] {
            return Err(format!(
                "expected {} to release, got {released:?}",
                spend.txid
            ));
        }
        self.chain.mine(1);
        self.treasury
            .wait_paid(&quote, Duration::from_secs(15))
            .await?;
        self.treasury.issue(&quote).await?;
        Ok((intent, spend.txid))
    }

    fn config_delay(&self, lab_vault: &LabVault) -> u32 {
        lab_vault.vault.policy().min_delay_blocks()
    }

    /// Runs the auditor once against this lab.
    pub async fn audit(&self, with_core: bool) -> LabResult<AuditReport> {
        let auditor = Auditor::new(
            self.config.clone(),
            "mint-auditor",
            MintAdmin::new(self.admin_url.clone(), self.tokens.auditor.clone()),
            self.chain.clone() as Arc<dyn ChainSource>,
            0,
        )
        .map_err(err)?;
        let pending: Vec<String> = match &self.vault {
            Some(vault) => vault
                .gate
                .pending()
                .await
                .iter()
                .map(|spend| spend.txid.to_string())
                .collect(),
            None => Vec::new(),
        };
        let core = self.core.totals("sat");
        let reports = auditor
            .run(with_core.then_some(&core), &pending)
            .await
            .map_err(err)?;
        reports
            .into_iter()
            .next()
            .ok_or_else(|| "the auditor returned no report".to_string())
    }
}
