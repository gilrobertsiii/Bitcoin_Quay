use std::sync::Arc;

use mint_core::{MintdConfig, RpcChain};
use quay_mintd::{EnclosedMint, MintdError};
use tracing_subscriber::EnvFilter;

fn config_path() -> Result<String, MintdError> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if let Some(path) = arg.strip_prefix("--config=") {
            return Ok(path.to_string());
        }
        if arg == "--config" {
            return args.next().ok_or_else(|| {
                MintdError::Invalid("usage: quay-mintd --config <mint.toml>".to_string())
            });
        }
    }
    Err(MintdError::Invalid(
        "usage: quay-mintd --config <mint.toml>".to_string(),
    ))
}

async fn run() -> Result<(), MintdError> {
    let config = MintdConfig::load(config_path()?)?;
    let chain = RpcChain::new(config.node.rpc_url.clone(), config.node.auth.clone())?;
    let cashu_addr = config.enclosure.listen;
    let admin_addr = config.enclosure.admin_listen;
    let app = EnclosedMint::start(config, Arc::new(chain)).await?;
    let cashu = tokio::net::TcpListener::bind(cashu_addr).await?;
    let admin = tokio::net::TcpListener::bind(admin_addr).await?;
    tracing::info!("enclosed mint on {cashu_addr}, admin on {admin_addr}");
    quay_mintd::serve(app, cashu, admin).await
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    if let Err(err) = run().await {
        eprintln!("quay-mintd: {err}");
        std::process::exit(2);
    }
}
