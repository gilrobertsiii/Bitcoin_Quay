//! HTTP front for the PQSB vault gate. Holds no key. This release refuses
//! to start: spends are not active.

#![allow(clippy::result_large_err)]

use axum::Router;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use mint_core::PqsbError;
use mint_vault::PQSB_SPEND_ACTIVE;

fn inactive() -> Response {
    (StatusCode::FORBIDDEN, PqsbError::NotActive.to_string()).into_response()
}

async fn submit() -> Response {
    inactive()
}

async fn cancel() -> Response {
    inactive()
}

async fn pending() -> Response {
    inactive()
}

async fn locks() -> Response {
    inactive()
}

#[allow(dead_code)]
fn router() -> Router {
    Router::new()
        .route("/v1/submit", post(submit))
        .route("/v1/cancel", post(cancel))
        .route("/v1/pending", get(pending))
        .route("/v1/locks", get(locks))
}

#[tokio::main]
async fn main() {
    let _ = PQSB_SPEND_ACTIVE;
    let _ = router();
    eprintln!("{}", PqsbError::NotActive);
    eprintln!(
        "pqsb-gate compiles with --features alpha-pqsb and refuses every call until a later activation."
    );
    std::process::exit(1);
}
