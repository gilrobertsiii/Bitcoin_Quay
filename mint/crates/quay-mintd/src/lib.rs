//! The enclosed mint. CDK runs behind an enclosure that only desk wallets can
//! reach. Every quote is bound to one core-banking operation id, issuance
//! honors halts and threshold holds, and treasury moves need approved Quay
//! intents. Regtest and signet only.

pub mod build;
pub mod doors;
pub mod error;
pub mod gatekeeper;
pub mod http;
pub mod service;
pub mod store;

use std::sync::Arc;
use std::time::Duration;

pub use error::MintdError;
pub use gatekeeper::{Gatekeeper, Refusal};
pub use http::OPERATION_HEADER;
pub use service::{EnclosedMint, MintStatus, SweepReport};

/// Serves the Cashu API and the admin API on the given listeners, and runs
/// the control-sync and sweep loop until the process stops.
pub async fn serve(
    app: Arc<EnclosedMint>,
    cashu: tokio::net::TcpListener,
    admin: tokio::net::TcpListener,
) -> Result<(), MintdError> {
    let cashu_router = http::cashu_router(app.clone()).await?;
    let admin_router = http::admin_router(app.clone());
    let background = app.clone();
    let interval = Duration::from_secs(app.config.mint.sync_interval_secs.max(1));
    let loop_task = tokio::spawn(async move {
        loop {
            if let Err(err) = background.sync_controls().await {
                tracing::warn!("control sync failed: {err}");
            }
            if let Err(err) = background.sweep().await {
                tracing::warn!("sweep failed: {err}");
            }
            tokio::time::sleep(interval).await;
        }
    });
    let cashu_task = tokio::spawn(async move { axum::serve(cashu, cashu_router).await });
    let admin_task = tokio::spawn(async move { axum::serve(admin, admin_router).await });
    let result = tokio::select! {
        result = cashu_task => result,
        result = admin_task => result,
    };
    loop_task.abort();
    match result {
        Ok(Ok(())) => Ok(()),
        Ok(Err(err)) => Err(MintdError::Io(err)),
        Err(err) => Err(MintdError::Invalid(format!("server task: {err}"))),
    }
}
