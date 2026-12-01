use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use std::sync::Arc;

use cdk::mint::{Mint, MintBuilder, MintMeltLimits};
use cdk::nuts::{CurrencyUnit, PaymentMethod};
use cdk::types::{FeeReserve, QuoteTTL};
use cdk_common::nut00::KnownMethod;
use cdk_fake_wallet::FakeWallet;
use cdk_sqlite::MintSqliteDatabase;
use mint_core::config::{LightningConfig, OnchainConfig, SignatoryConfig};
use mint_core::{MintdConfig, RpcAuth};

use crate::error::MintdError;

/// The mint and the backend handles the doors read balances from.
pub struct BuiltMint {
    pub mint: Arc<Mint>,
    pub database: Arc<MintSqliteDatabase>,
    #[cfg(feature = "ldk")]
    pub ldk: Option<Arc<cdk_ldk_node::CdkLdkNode>>,
}

fn fee_reserve() -> FeeReserve {
    FeeReserve {
        min_fee_reserve: 1.into(),
        percent_fee_reserve: 0.02,
    }
}

fn read_secret(path: &std::path::Path) -> Result<String, MintdError> {
    let text = std::fs::read_to_string(path).map_err(|err| {
        MintdError::Invalid(format!(
            "secret file {} could not be read: {err}",
            path.display()
        ))
    })?;
    Ok(text.trim().to_string())
}

fn mnemonic(path: &std::path::Path) -> Result<bip39::Mnemonic, MintdError> {
    bip39::Mnemonic::from_str(&read_secret(path)?)
        .map_err(|err| MintdError::Invalid(format!("mnemonic in {}: {err}", path.display())))
}

/// The node RPC host, port, user, and password, for backends that take them
/// separately.
#[allow(dead_code)]
fn rpc_parts(config: &MintdConfig) -> Result<(String, u16, String, String), MintdError> {
    let url = config
        .node
        .rpc_url
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .trim_end_matches('/');
    let (host, port) = url
        .rsplit_once(':')
        .ok_or_else(|| MintdError::Invalid(format!("node.rpc_url `{url}` needs a port")))?;
    let port = port
        .parse()
        .map_err(|_| MintdError::Invalid(format!("node.rpc_url port `{port}` is not a number")))?;
    let credentials = match &config.node.auth {
        RpcAuth::Cookie { path } => read_secret(path)?,
        RpcAuth::UserPass {
            user,
            password_file,
        } => format!("{user}:{}", read_secret(password_file)?),
    };
    let (user, password) = credentials
        .split_once(':')
        .ok_or_else(|| MintdError::Invalid("node credentials must be user:password".to_string()))?;
    Ok((
        host.to_string(),
        port,
        user.to_string(),
        password.to_string(),
    ))
}

/// Builds and starts the CDK mint from the config. The config has already
/// refused mainnet, and refused fake backends and an embedded signatory
/// anywhere but regtest.
pub async fn build_mint(config: &MintdConfig) -> Result<BuiltMint, MintdError> {
    std::fs::create_dir_all(&config.mint.data_dir)?;
    let database = Arc::new(MintSqliteDatabase::new(config.mint_db_path()).await?);
    let mut builder = MintBuilder::new(database.clone());
    builder.init_from_db_if_present().await?;
    let limits = MintMeltLimits::new(1, config.mint.max_amount);

    #[cfg(feature = "ldk")]
    let mut ldk_handle = None;

    for unit in &config.mint.units {
        if unit.is_alpha_reserved() {
            // The reserved unit has no payment backend until the Stable
            // Channels door is activated.
            continue;
        }
        let currency = CurrencyUnit::from_str(unit.as_str())
            .map_err(|err| MintdError::Invalid(format!("unit {unit}: {err}")))?;

        match &config.lightning {
            LightningConfig::Fake => {
                let fake = FakeWallet::new(
                    fee_reserve(),
                    HashMap::new(),
                    HashSet::new(),
                    1,
                    currency.clone(),
                );
                builder
                    .add_payment_processor(
                        currency.clone(),
                        PaymentMethod::Known(KnownMethod::Bolt11),
                        limits,
                        Arc::new(fake),
                    )
                    .await?;
            }
            #[cfg(feature = "ldk")]
            LightningConfig::Ldk {
                storage_dir,
                listen,
                mnemonic_file,
            } => {
                let (host, port, user, password) = rpc_parts(config)?;
                let addresses = listen
                    .iter()
                    .map(|addr| {
                        ldk_node::lightning::ln::msgs::SocketAddress::from_str(addr).map_err(|_| {
                            MintdError::Invalid(format!(
                                "lightning.listen `{addr}` is not an address"
                            ))
                        })
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let node = cdk_ldk_node::CdkLdkNodeBuilder::new(
                    config.network.bitcoin(),
                    cdk_ldk_node::ChainSource::BitcoinRpc(cdk_ldk_node::BitcoinRpcConfig {
                        host,
                        port,
                        user,
                        password,
                    }),
                    cdk_ldk_node::GossipSource::P2P,
                    storage_dir.display().to_string(),
                    fee_reserve(),
                    addresses,
                    database.clone(),
                )
                .with_seed(mnemonic(mnemonic_file)?)
                .build()
                .map_err(|err| MintdError::Cdk(format!("LDK node: {err}")))?;
                let node = Arc::new(node);
                builder
                    .add_payment_processor(
                        currency.clone(),
                        PaymentMethod::Known(KnownMethod::Bolt11),
                        limits,
                        node.clone(),
                    )
                    .await?;
                ldk_handle = Some(node);
            }
            #[cfg(not(feature = "ldk"))]
            LightningConfig::Ldk { .. } => {
                return Err(MintdError::Invalid(
                    "this build has no LDK backend; rebuild with --features ldk".to_string(),
                ));
            }
        }

        match &config.onchain {
            None => {}
            Some(OnchainConfig::Fake) => {
                let fake = FakeWallet::new(
                    fee_reserve(),
                    HashMap::new(),
                    HashSet::new(),
                    1,
                    currency.clone(),
                );
                builder
                    .add_payment_processor(
                        currency.clone(),
                        PaymentMethod::Known(KnownMethod::Onchain),
                        limits,
                        Arc::new(fake),
                    )
                    .await?;
            }
            #[cfg(feature = "bdk")]
            Some(OnchainConfig::Bdk {
                storage_dir,
                mnemonic_file,
                num_confs,
                ..
            }) => {
                let (host, port, user, password) = rpc_parts(config)?;
                let bdk = cdk_bdk::CdkBdk::new(
                    mnemonic(mnemonic_file)?,
                    config.network.bitcoin(),
                    cdk_bdk::ChainSource::BitcoinRpc(cdk_bdk::BitcoinRpcConfig {
                        host,
                        port,
                        user,
                        password,
                        wallet_rescan_from_height: None,
                    }),
                    storage_dir.display().to_string(),
                    fee_reserve(),
                    database.clone(),
                    None,
                    *num_confs,
                    1_000,
                    1_000,
                    10,
                    None,
                    None,
                )
                .map_err(|err| MintdError::Cdk(format!("BDK: {err}")))?;
                builder
                    .add_payment_processor(
                        currency.clone(),
                        PaymentMethod::Known(KnownMethod::Onchain),
                        limits,
                        Arc::new(bdk),
                    )
                    .await?;
            }
            #[cfg(not(feature = "bdk"))]
            Some(OnchainConfig::Bdk { .. }) => {
                return Err(MintdError::Invalid(
                    "this build has no BDK backend; rebuild with --features bdk".to_string(),
                ));
            }
        }
    }

    builder = builder
        .with_name("Quay enclosed mint (lab)".to_string())
        .with_description(format!(
            "Enclosed mint on {}. Desk wallets only. Not for member data.",
            config.network
        ))
        .with_urls(vec![format!("http://{}", config.enclosure.listen)]);

    let mint = match &config.signatory {
        SignatoryConfig::Embedded { mnemonic_file } => {
            let seed = mnemonic(mnemonic_file)?.to_seed_normalized("");
            builder.build_with_seed(database.clone(), &seed).await?
        }
        SignatoryConfig::Remote {
            host,
            port,
            tls_dir,
        } => {
            let client = cdk_signatory::SignatoryRpcClient::new(host, *port, tls_dir.clone())
                .await
                .map_err(|err| MintdError::Cdk(format!("remote signatory: {err}")))?;
            builder.build_with_signatory(Arc::new(client)).await?
        }
    };
    let ttl = config.mint.quote_ttl_secs;
    mint.set_quote_ttl(QuoteTTL::new(ttl, ttl)).await?;
    mint.start().await?;

    Ok(BuiltMint {
        mint: Arc::new(mint),
        database,
        #[cfg(feature = "ldk")]
        ldk: ldk_handle,
    })
}
