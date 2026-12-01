// Handlers return a ready axum Response as their error type.
#![allow(clippy::result_large_err)]

use std::collections::HashMap;
use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use mint_core::config::DeskConfig;
use mint_core::tokens::{bearer, constant_time_eq, hash_token};
use mint_core::{OperationId, unix_now};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::error::MintdError;
use crate::gatekeeper::{QuoteAdmission, Refusal};
use crate::service::EnclosedMint;
use crate::store::{Binding, BindingDirection, BindingState};

pub const OPERATION_HEADER: &str = "x-quay-operation-id";
const BODY_LIMIT: usize = 1 << 20;
/// Cashu error codes stop below 30000; enclosure refusals use this one so a
/// CDK wallet surfaces the detail text, which starts with `[quay:<code>]`.
const REFUSAL_CODE: u32 = 30_000;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Route {
    MintQuote(String),
    Mint(String),
    MeltQuote(String),
    Melt(String),
    QuoteStatus(BindingDirection, String),
    Batch,
    Other,
}

fn classify(method: &Method, path: &str) -> Route {
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    match (method, parts.as_slice()) {
        (&Method::POST, ["v1", "mint", "quote", m]) => Route::MintQuote((*m).to_string()),
        (&Method::POST, ["v1", "mint", "quote", _, "check"]) => Route::Other,
        (&Method::POST, ["v1", "mint", "batch"]) | (&Method::POST, ["v1", "mint", _, "batch"]) => {
            Route::Batch
        }
        (&Method::POST, ["v1", "mint", m]) => Route::Mint((*m).to_string()),
        (&Method::POST, ["v1", "melt", "quote", m]) => Route::MeltQuote((*m).to_string()),
        (&Method::POST, ["v1", "melt", m]) => Route::Melt((*m).to_string()),
        (&Method::GET, ["v1", "mint", "quote", _, id]) => {
            Route::QuoteStatus(BindingDirection::In, (*id).to_string())
        }
        (&Method::GET, ["v1", "melt", "quote", _, id]) => {
            Route::QuoteStatus(BindingDirection::Out, (*id).to_string())
        }
        _ => Route::Other,
    }
}

fn refusal(refusal: &Refusal) -> Response {
    let body = json!({
        "code": REFUSAL_CODE,
        "detail": format!("[quay:{}] {}", refusal.code(), refusal.detail()),
        "quay": refusal,
    });
    (refusal.status(), Json(body)).into_response()
}

fn internal(err: impl std::fmt::Display) -> Response {
    refusal(&Refusal::Internal {
        detail: err.to_string(),
    })
}

async fn split(request: Request) -> Result<(axum::http::request::Parts, Bytes, Value), Response> {
    let (parts, body) = request.into_parts();
    let bytes = to_bytes(body, BODY_LIMIT).await.map_err(|err| {
        refusal(&Refusal::BadRequest {
            detail: err.to_string(),
        })
    })?;
    let value = serde_json::from_slice(&bytes).map_err(|err| {
        refusal(&Refusal::BadRequest {
            detail: format!("body is not JSON: {err}"),
        })
    })?;
    Ok((parts, bytes, value))
}

async fn forward(
    parts: axum::http::request::Parts,
    bytes: Bytes,
    next: Next,
) -> Result<(axum::http::response::Parts, Bytes), Response> {
    let response = next
        .run(Request::from_parts(parts, Body::from(bytes)))
        .await;
    let (parts, body) = response.into_parts();
    let bytes = to_bytes(body, BODY_LIMIT).await.map_err(internal)?;
    Ok((parts, bytes))
}

fn rebuild(parts: axum::http::response::Parts, bytes: Bytes) -> Response {
    Response::from_parts(parts, Body::from(bytes))
}

fn str_field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn u64_field(value: &Value, key: &str) -> Option<u64> {
    value.get(key).and_then(Value::as_u64)
}

fn desk_for(app: &EnclosedMint, headers: &HeaderMap) -> Option<DeskConfig> {
    let header = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let token = bearer(header)?;
    app.gate.authorize(token).cloned()
}

fn operation_header(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(OPERATION_HEADER)
        .and_then(|value| value.to_str().ok())
}

/// Every Cashu request passes through here. Desks authenticate with a
/// service token; quote requests carry the core operation id; issuance and
/// melts are checked against halts, thresholds, and approved intents.
async fn enclosure(State(app): State<Arc<EnclosedMint>>, request: Request, next: Next) -> Response {
    let Some(desk) = desk_for(&app, request.headers()) else {
        return refusal(&Refusal::Unauthorized);
    };
    match classify(request.method(), request.uri().path()) {
        Route::Other => next.run(request).await,
        Route::Batch => refusal(&Refusal::BatchRefused),
        Route::QuoteStatus(direction, quote_id) => match app.store.binding_by_quote(&quote_id) {
            Ok(Some(binding))
                if binding.direction == direction && binding.desk == desk.name.as_str() =>
            {
                if direction == BindingDirection::Out {
                    melt_status(&app, binding, request, next)
                        .await
                        .unwrap_or_else(|response| response)
                } else {
                    next.run(request).await
                }
            }
            Ok(Some(binding)) if binding.direction == direction => refusal(&Refusal::WrongDesk),
            Ok(_) => refusal(&Refusal::UnknownQuote),
            Err(err) => internal(err),
        },
        Route::MintQuote(method) => mint_quote(&app, &desk, &method, request, next)
            .await
            .unwrap_or_else(|response| response),
        Route::Mint(method) => mint(&app, &desk, &method, request, next)
            .await
            .unwrap_or_else(|response| response),
        Route::MeltQuote(method) => melt_quote(&app, &desk, &method, request, next)
            .await
            .unwrap_or_else(|response| response),
        Route::Melt(method) => melt(&app, &desk, &method, request, next)
            .await
            .unwrap_or_else(|response| response),
    }
}

fn operation(app: &EnclosedMint, headers: &HeaderMap) -> Result<OperationId, Response> {
    app.gate
        .operation_id(operation_header(headers))
        .map_err(|err| refusal(&err))
}

#[allow(clippy::too_many_arguments)]
fn bind(
    app: &EnclosedMint,
    desk: &DeskConfig,
    operation_id: &OperationId,
    direction: BindingDirection,
    method: &str,
    unit: &str,
    response: &Value,
    admission: QuoteAdmission,
    request_text: Option<&str>,
) -> Result<(), MintdError> {
    let quote_id = str_field(response, "quote")
        .ok_or_else(|| MintdError::Cdk("quote response has no quote id".to_string()))?;
    let now = unix_now();
    let amount = match direction {
        BindingDirection::In => admission
            .expected_amount
            .or_else(|| u64_field(response, "amount")),
        BindingDirection::Out => u64_field(response, "amount").or(admission.expected_amount),
    };
    app.store.insert_binding(&Binding {
        quote_id: quote_id.to_string(),
        operation_id: operation_id.to_string(),
        desk: desk.name.to_string(),
        unit: unit.to_string(),
        direction,
        method: method.to_string(),
        amount,
        request: str_field(response, "request")
            .or(request_text)
            .unwrap_or_default()
            .to_string(),
        release_intent: admission.release_intent,
        movement_intent: admission.movement_intent,
        state: BindingState::Open,
        settled_amount: 0,
        inputs_amount: 0,
        created_at: now,
        updated_at: now,
    })
}

async fn mint_quote(
    app: &EnclosedMint,
    desk: &DeskConfig,
    method: &str,
    request: Request,
    next: Next,
) -> Result<Response, Response> {
    let operation_id = operation(app, request.headers())?;
    let (parts, bytes, body) = split(request).await?;
    let unit = str_field(&body, "unit").unwrap_or("sat").to_string();
    let admission = app
        .gate
        .admit_mint_quote(
            desk,
            &operation_id,
            method,
            &unit,
            u64_field(&body, "amount"),
        )
        .map_err(|err| refusal(&err))?;
    let (parts, bytes) = forward(parts, bytes, next).await?;
    if parts.status.is_success() {
        let response: Value = serde_json::from_slice(&bytes).map_err(internal)?;
        bind(
            app,
            desk,
            &operation_id,
            BindingDirection::In,
            method,
            &unit,
            &response,
            admission,
            None,
        )
        .map_err(internal)?;
    }
    Ok(rebuild(parts, bytes))
}

async fn mint(
    app: &EnclosedMint,
    desk: &DeskConfig,
    _method: &str,
    request: Request,
    next: Next,
) -> Result<Response, Response> {
    let (parts, bytes, body) = split(request).await?;
    let quote_id = str_field(&body, "quote")
        .ok_or_else(|| {
            refusal(&Refusal::BadRequest {
                detail: "mint request has no quote".to_string(),
            })
        })?
        .to_string();
    let amount = sum_amounts(&body, "outputs");
    let binding = app
        .gate
        .admit_mint(desk, &quote_id, amount)
        .map_err(|err| refusal(&err))?;
    let (parts, bytes) = forward(parts, bytes, next).await?;
    if parts.status.is_success() {
        app.settle_issue(&binding, amount).map_err(internal)?;
    }
    Ok(rebuild(parts, bytes))
}

async fn melt_quote(
    app: &EnclosedMint,
    desk: &DeskConfig,
    method: &str,
    request: Request,
    next: Next,
) -> Result<Response, Response> {
    let operation_id = operation(app, request.headers())?;
    let (parts, bytes, body) = split(request).await?;
    let unit = str_field(&body, "unit").unwrap_or("sat").to_string();
    let request_text = str_field(&body, "request").unwrap_or_default().to_string();
    let admission = app
        .gate
        .admit_melt_quote(
            desk,
            &operation_id,
            method,
            &unit,
            &request_text,
            u64_field(&body, "amount"),
        )
        .map_err(|err| refusal(&err))?;
    let (parts, bytes) = forward(parts, bytes, next).await?;
    if parts.status.is_success() {
        let response: Value = serde_json::from_slice(&bytes).map_err(internal)?;
        if let (Some(expected), Some(quoted)) =
            (admission.expected_amount, u64_field(&response, "amount"))
            && admission.movement_intent.is_some()
            && expected != quoted
        {
            return Err(refusal(&Refusal::AmountMismatch {
                expected,
                got: quoted,
            }));
        }
        bind(
            app,
            desk,
            &operation_id,
            BindingDirection::Out,
            method,
            &unit,
            &response,
            admission,
            Some(&request_text),
        )
        .map_err(internal)?;
    }
    Ok(rebuild(parts, bytes))
}

async fn melt(
    app: &EnclosedMint,
    desk: &DeskConfig,
    _method: &str,
    request: Request,
    next: Next,
) -> Result<Response, Response> {
    let (parts, bytes, body) = split(request).await?;
    let quote_id = str_field(&body, "quote")
        .ok_or_else(|| {
            refusal(&Refusal::BadRequest {
                detail: "melt request has no quote".to_string(),
            })
        })?
        .to_string();
    let mut binding = app
        .gate
        .admit_melt(desk, &quote_id)
        .map_err(|err| refusal(&err))?;
    binding.inputs_amount = sum_amounts(&body, "inputs");
    app.store
        .set_inputs(&quote_id, binding.inputs_amount)
        .map_err(internal)?;
    let (parts, bytes) = forward(parts, bytes, next).await?;
    if parts.status.is_success() {
        settle_if_paid(app, &binding, &bytes)?;
    }
    Ok(rebuild(parts, bytes))
}

/// Melts often answer PENDING and finish later; the desk's status poll and
/// the sweeper both settle them once CDK reports PAID.
fn settle_if_paid(app: &EnclosedMint, binding: &Binding, bytes: &[u8]) -> Result<(), Response> {
    let response: Value = serde_json::from_slice(bytes).map_err(internal)?;
    if str_field(&response, "state") != Some("PAID") || binding.state != BindingState::Open {
        return Ok(());
    }
    let amount = u64_field(&response, "amount")
        .or(binding.amount)
        .unwrap_or(0);
    let fee = binding
        .inputs_amount
        .saturating_sub(amount)
        .saturating_sub(sum_amounts(&response, "change"));
    let proof =
        str_field(&response, "payment_preimage").or_else(|| str_field(&response, "payment_proof"));
    app.settle_paid_melt(binding, amount, fee, proof)
        .map_err(internal)
}

fn sum_amounts(value: &Value, key: &str) -> u64 {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| u64_field(item, "amount"))
                .sum()
        })
        .unwrap_or(0)
}

async fn melt_status(
    app: &EnclosedMint,
    binding: Binding,
    request: Request,
    next: Next,
) -> Result<Response, Response> {
    let response = next.run(request).await;
    let (parts, body) = response.into_parts();
    let bytes = to_bytes(body, BODY_LIMIT).await.map_err(internal)?;
    if parts.status.is_success() {
        settle_if_paid(app, &binding, &bytes)?;
    }
    Ok(rebuild(parts, bytes))
}

/// The Cashu API wrapped in the enclosure.
pub async fn cashu_router(app: Arc<EnclosedMint>) -> Result<Router, MintdError> {
    let mut methods = vec![crate::gatekeeper::METHOD_BOLT11.to_string()];
    if app.config.onchain.is_some() {
        methods.push(crate::gatekeeper::METHOD_ONCHAIN.to_string());
    }
    let router = cdk_axum::create_mint_router(app.mint.clone(), methods)
        .await
        .map_err(|err| MintdError::Cdk(err.to_string()))?;
    Ok(router.layer(middleware::from_fn_with_state(app, enclosure)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Caller {
    Admin,
    Auditor,
}

fn caller(app: &EnclosedMint, headers: &HeaderMap) -> Option<Caller> {
    let token = bearer(headers.get(header::AUTHORIZATION)?.to_str().ok()?)?;
    let presented = hash_token(token);
    if constant_time_eq(&presented, &app.config.enclosure.admin_token_sha256) {
        Some(Caller::Admin)
    } else if constant_time_eq(&presented, &app.config.enclosure.auditor_token_sha256) {
        Some(Caller::Auditor)
    } else {
        None
    }
}

fn require(
    app: &EnclosedMint,
    headers: &HeaderMap,
    allow_auditor: bool,
) -> Result<Caller, Response> {
    match caller(app, headers) {
        Some(Caller::Admin) => Ok(Caller::Admin),
        Some(Caller::Auditor) if allow_auditor => Ok(Caller::Auditor),
        Some(Caller::Auditor) => {
            Err((StatusCode::FORBIDDEN, "admin token required").into_response())
        }
        None => Err((StatusCode::UNAUTHORIZED, "service token required").into_response()),
    }
}

async fn status(State(app): State<Arc<EnclosedMint>>, headers: HeaderMap) -> Response {
    if let Err(response) = require(&app, &headers, true) {
        return response;
    }
    match app.status().await {
        Ok(status) => Json(status).into_response(),
        Err(err) => internal(err),
    }
}

async fn operations(
    State(app): State<Arc<EnclosedMint>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if let Err(response) = require(&app, &headers, true) {
        return response;
    }
    let state = query.get("state").and_then(|value| {
        serde_json::from_value::<BindingState>(Value::String(value.clone())).ok()
    });
    match app.store.bindings(state) {
        Ok(bindings) => Json(bindings).into_response(),
        Err(err) => internal(err),
    }
}

async fn operation_by_id(
    State(app): State<Arc<EnclosedMint>>,
    headers: HeaderMap,
    Path(operation_id): Path<String>,
) -> Response {
    if let Err(response) = require(&app, &headers, true) {
        return response;
    }
    match app.store.binding_by_operation(&operation_id) {
        Ok(Some(binding)) => Json(binding).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "no binding for this operation").into_response(),
        Err(err) => internal(err),
    }
}

#[derive(Debug, Deserialize)]
struct AutoHalt {
    unit: String,
    reason: String,
    #[serde(default)]
    reference: Option<String>,
}

async fn auto_halt(
    State(app): State<Arc<EnclosedMint>>,
    headers: HeaderMap,
    Json(body): Json<AutoHalt>,
) -> Response {
    if let Err(response) = require(&app, &headers, true) {
        return response;
    }
    match app.auto_halt(&body.unit, &body.reason, body.reference.as_deref()) {
        Ok(()) => Json(json!({"halted": body.unit})).into_response(),
        Err(err) => (StatusCode::BAD_REQUEST, err.to_string()).into_response(),
    }
}

async fn sync(State(app): State<Arc<EnclosedMint>>, headers: HeaderMap) -> Response {
    if let Err(response) = require(&app, &headers, false) {
        return response;
    }
    match app.sync_controls().await {
        Ok(done) => Json(json!({"done": done})).into_response(),
        Err(err) => internal(err),
    }
}

#[derive(Debug, Deserialize)]
struct SweepQuery {
    #[serde(default)]
    older_than_secs: Option<u64>,
}

async fn sweep(
    State(app): State<Arc<EnclosedMint>>,
    headers: HeaderMap,
    Query(query): Query<SweepQuery>,
) -> Response {
    if let Err(response) = require(&app, &headers, false) {
        return response;
    }
    let result = match query.older_than_secs {
        Some(age) => app.sweep_older_than(age).await,
        None => app.sweep().await,
    };
    match result {
        Ok(report) => Json(report).into_response(),
        Err(err) => internal(err),
    }
}

/// Status, operations, sync, sweep, and auto-halt. The auditor token can
/// read and halt; only the admin token can sync or sweep.
pub fn admin_router(app: Arc<EnclosedMint>) -> Router {
    Router::new()
        .route("/quay/v1/status", get(status))
        .route("/quay/v1/operations", get(operations))
        .route("/quay/v1/operations/{operation_id}", get(operation_by_id))
        .route("/quay/v1/auto-halt", post(auto_halt))
        .route("/quay/v1/sync", post(sync))
        .route("/quay/v1/sweep", post(sweep))
        .with_state(app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_classify() {
        assert_eq!(
            classify(&Method::POST, "/v1/mint/quote/bolt11"),
            Route::MintQuote("bolt11".into())
        );
        assert_eq!(
            classify(&Method::POST, "/v1/mint/bolt11"),
            Route::Mint("bolt11".into())
        );
        assert_eq!(
            classify(&Method::POST, "/v1/mint/bolt11/batch"),
            Route::Batch
        );
        assert_eq!(
            classify(&Method::POST, "/v1/mint/quote/bolt11/check"),
            Route::Other
        );
        assert_eq!(
            classify(&Method::POST, "/v1/melt/quote/onchain"),
            Route::MeltQuote("onchain".into())
        );
        assert_eq!(
            classify(&Method::POST, "/v1/melt/bolt11"),
            Route::Melt("bolt11".into())
        );
        assert_eq!(
            classify(&Method::GET, "/v1/mint/quote/bolt11/abc"),
            Route::QuoteStatus(BindingDirection::In, "abc".into())
        );
        assert_eq!(classify(&Method::POST, "/v1/swap"), Route::Other);
        assert_eq!(classify(&Method::GET, "/v1/keys"), Route::Other);
    }
}
