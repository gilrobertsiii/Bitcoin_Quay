// Handlers return a ready axum Response as their error type.
#![allow(clippy::result_large_err)]

use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use bitcoin::Psbt;
use mint_core::tokens::{bearer, constant_time_eq, hash_token};
use mint_core::{ChainSource, LedgerStore, RpcChain};
use mint_vault::config::{CoSignerConfig, GateConfig};
use mint_vault::{
    CoSigner, ExternalCoSigner, LabCoSigner, MintAdminResolver, Vault, VaultGate, WatchedVault,
};
use serde::Deserialize;
use serde_json::json;
use tracing_subscriber::EnvFilter;

struct App {
    gate: VaultGate,
    operator_hash: String,
    auditor_hash: String,
}

fn caller(app: &App, headers: &HeaderMap, allow_auditor: bool) -> Result<(), Response> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(bearer)
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "service token required").into_response())?;
    let presented = hash_token(token);
    if constant_time_eq(&presented, &app.operator_hash)
        || (allow_auditor && constant_time_eq(&presented, &app.auditor_hash))
    {
        Ok(())
    } else {
        Err((StatusCode::UNAUTHORIZED, "service token required").into_response())
    }
}

#[derive(Deserialize)]
struct CosignRequest {
    intent_id: String,
    psbt: String,
}

async fn cosign(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    Json(body): Json<CosignRequest>,
) -> Response {
    if let Err(response) = caller(&app, &headers, false) {
        return response;
    }
    let psbt = match base64::engine::general_purpose::STANDARD
        .decode(&body.psbt)
        .ok()
        .and_then(|bytes| Psbt::deserialize(&bytes).ok())
    {
        Some(psbt) => psbt,
        None => return (StatusCode::BAD_REQUEST, "psbt must be base64").into_response(),
    };
    match app.gate.cosign(&body.intent_id, psbt).await {
        Ok(spend) => Json(json!({
            "intent_id": spend.intent_id,
            "txid": spend.txid.to_string(),
            "release_height": spend.release_height,
        }))
        .into_response(),
        Err(err) => (StatusCode::FORBIDDEN, err.to_string()).into_response(),
    }
}

#[derive(Deserialize)]
struct CancelRequest {
    intent_id: String,
    reason: String,
}

async fn cancel(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    Json(body): Json<CancelRequest>,
) -> Response {
    if let Err(response) = caller(&app, &headers, false) {
        return response;
    }
    match app.gate.cancel(&body.intent_id, &body.reason).await {
        Ok(spend) => Json(json!({"cancelled": spend.intent_id, "txid": spend.txid.to_string()}))
            .into_response(),
        Err(err) => (StatusCode::BAD_REQUEST, err.to_string()).into_response(),
    }
}

async fn pending(State(app): State<Arc<App>>, headers: HeaderMap) -> Response {
    if let Err(response) = caller(&app, &headers, true) {
        return response;
    }
    Json(app.gate.pending().await).into_response()
}

async fn list_vaults(State(app): State<Arc<App>>, headers: HeaderMap) -> Response {
    if let Err(response) = caller(&app, &headers, true) {
        return response;
    }
    let mut out = Vec::new();
    for vault in app.gate.vaults() {
        let balance = vault.watch_balance().await.ok();
        out.push(json!({
            "name": vault.name().to_string(),
            "connector": vault.connector(),
            "balance_sat": balance,
            "recovery": vault.recovery_info(),
        }));
    }
    Json(out).into_response()
}

async fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut path = None;
    while let Some(arg) = args.next() {
        if arg == "--config" {
            path = args.next();
        } else if let Some(value) = arg.strip_prefix("--config=") {
            path = Some(value.to_string());
        }
    }
    let path = path.ok_or("usage: vault-gate --config <gate.toml>")?;
    let config = GateConfig::load(&path).map_err(|err| err.to_string())?;
    let chain: Arc<dyn ChainSource> = Arc::new(
        RpcChain::new(config.node.rpc_url.clone(), config.node.auth.clone())
            .map_err(|err| err.to_string())?,
    );
    let reported = chain.chain_name().await.map_err(|err| err.to_string())?;
    config
        .network
        .check_node_chain(&reported)
        .map_err(|err| err.to_string())?;

    let mut vaults = Vec::new();
    for vault in &config.vaults {
        vaults.push(Arc::new(
            WatchedVault::new(
                vault.name.clone(),
                vault.policy.clone(),
                config.network,
                vault.lookahead,
                vault.watch_from_height,
                chain.clone(),
            )
            .map_err(|err| err.to_string())?,
        ));
    }
    let cosigner: Arc<dyn CoSigner> = match &config.cosigner {
        CoSignerConfig::Lab { xprv_file } => Arc::new(
            LabCoSigner::from_file(xprv_file, config.network).map_err(|err| err.to_string())?,
        ),
        CoSignerConfig::External { url } => Arc::new(ExternalCoSigner::new(url.clone())),
    };
    let token = std::fs::read_to_string(&config.mint.token_file).map_err(|err| err.to_string())?;
    let resolver = Arc::new(MintAdminResolver::new(
        config.mint.admin_url.clone(),
        token.trim().to_string(),
        config.network,
    ));
    let gate = VaultGate::new(
        config.network,
        LedgerStore::open(&config.quay.ledger, config.quay.service_id.clone()),
        vaults,
        cosigner,
        resolver,
        config.max_fee_sat,
        config.pending_file.clone(),
    )
    .map_err(|err| err.to_string())?;
    let app = Arc::new(App {
        gate,
        operator_hash: config.operator_token_sha256.clone(),
        auditor_hash: config.auditor_token_sha256.clone(),
    });

    let releaser = app.clone();
    let interval = Duration::from_secs(config.release_interval_secs.max(1));
    tokio::spawn(async move {
        loop {
            if let Err(err) = releaser.gate.release_due().await {
                tracing::warn!("release loop: {err}");
            }
            tokio::time::sleep(interval).await;
        }
    });

    let router = Router::new()
        .route("/v1/cosign", post(cosign))
        .route("/v1/cancel", post(cancel))
        .route("/v1/pending", get(pending))
        .route("/v1/vaults", get(list_vaults))
        .with_state(app);
    let listener = tokio::net::TcpListener::bind(config.listen)
        .await
        .map_err(|err| err.to_string())?;
    tracing::info!("vault-gate on {}", config.listen);
    axum::serve(listener, router)
        .await
        .map_err(|err| err.to_string())
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    if let Err(err) = run().await {
        eprintln!("vault-gate: {err}");
        std::process::exit(2);
    }
}
