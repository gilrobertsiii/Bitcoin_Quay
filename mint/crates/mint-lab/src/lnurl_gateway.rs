//! Minimal LUD-06 pay locator for lab tests. Not a CDK door method.

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use tokio::sync::RwLock;

#[derive(Clone)]
struct GatewayState {
    base_url: String,
    callbacks: Arc<RwLock<HashMap<String, CallbackBinding>>>,
}

#[derive(Debug, Clone)]
pub struct CallbackBinding {
    pub invoice: String,
    pub amount_msat: u64,
}

pub struct LnurlGateway {
    state: GatewayState,
}

impl LnurlGateway {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            state: GatewayState {
                base_url: base_url.into(),
                callbacks: Arc::new(RwLock::new(HashMap::new())),
            },
        }
    }

    pub fn router(&self) -> Router {
        let lud06_state = self.state.clone();
        let callback_state = self.state.clone();
        Router::new()
            .route(
                "/.well-known/lnurlp/{username}",
                get(move |Path(username): Path<String>| {
                    let state = lud06_state.clone();
                    async move { lud06(state, username).await }
                }),
            )
            .route(
                "/callback/{nonce}",
                get(
                    move |Path(nonce): Path<String>, query: Query<CallbackQuery>| {
                        let state = callback_state.clone();
                        async move { callback(state, nonce, query).await }
                    },
                ),
            )
            .route("/lnurl/withdraw", get(withdraw_refused))
            .route("/lnurl/auth", get(auth_refused))
    }

    pub async fn bind(&self, nonce: &str, invoice: String, amount_sat: u64) {
        let amount_msat = amount_sat.saturating_mul(1_000);
        self.state.callbacks.write().await.insert(
            nonce.to_string(),
            CallbackBinding {
                invoice,
                amount_msat,
            },
        );
    }

    pub fn lud06_url(&self, username: &str) -> String {
        format!(
            "{}/.well-known/lnurlp/{username}",
            self.state.base_url.trim_end_matches('/')
        )
    }
}

#[derive(Debug, Deserialize)]
struct CallbackQuery {
    amount: u64,
}

async fn lud06(
    state: GatewayState,
    username: String,
) -> Result<Json<serde_json::Value>, GatewayError> {
    let binding = state
        .callbacks
        .read()
        .await
        .get(&username)
        .cloned()
        .ok_or(GatewayError::StaticLocator)?;
    let msat = binding.amount_msat;
    Ok(Json(serde_json::json!({
        "status": "OK",
        "tag": "payRequest",
        "callback": format!("{}/callback/{username}", state.base_url.trim_end_matches('/')),
        "minSendable": msat,
        "maxSendable": msat,
        "metadata": "[[\"text/plain\",\"quay lab receive\"]]",
    })))
}

async fn callback(
    state: GatewayState,
    nonce: String,
    Query(query): Query<CallbackQuery>,
) -> Result<Json<serde_json::Value>, GatewayError> {
    let binding = state
        .callbacks
        .read()
        .await
        .get(&nonce)
        .cloned()
        .ok_or(GatewayError::UnknownNonce)?;
    if binding.amount_msat != query.amount {
        return Err(GatewayError::AmountMismatch);
    }
    Ok(Json(serde_json::json!({
        "pr": binding.invoice,
        "routes": [],
    })))
}

async fn withdraw_refused() -> Response {
    (
        StatusCode::FORBIDDEN,
        Json(serde_json::json!({"status": "ERROR", "reason": "LUD-03 withdraw refused"})),
    )
        .into_response()
}

async fn auth_refused() -> Response {
    (
        StatusCode::FORBIDDEN,
        Json(serde_json::json!({"status": "ERROR", "reason": "LUD-04 auth refused"})),
    )
        .into_response()
}

#[derive(Debug)]
enum GatewayError {
    StaticLocator,
    UnknownNonce,
    AmountMismatch,
}

impl IntoResponse for GatewayError {
    fn into_response(self) -> Response {
        let (status, reason) = match self {
            GatewayError::StaticLocator => (
                StatusCode::NOT_FOUND,
                "static lnurl without operation binding",
            ),
            GatewayError::UnknownNonce => (StatusCode::NOT_FOUND, "unknown callback nonce"),
            GatewayError::AmountMismatch => (StatusCode::BAD_REQUEST, "amount mismatch"),
        };
        (
            status,
            Json(serde_json::json!({"status": "ERROR", "reason": reason})),
        )
            .into_response()
    }
}
