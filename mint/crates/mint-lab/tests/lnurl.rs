use mint_lab::lnurl_gateway::LnurlGateway;
use mint_lab::{Lab, LabOptions};
use quay::LNURL_GATEWAY;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn lnurl_callback_returns_bound_invoice() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    let base = format!("http://{addr}");
    let gateway = LnurlGateway::new(&base);
    let router = gateway.router();
    let server = tokio::spawn(async move {
        axum::serve(listener, router).await.expect("serve");
    });

    let lab = Lab::start(
        "lnurl-bind",
        LabOptions {
            profile: "credit-union-mint-byow",
            ..LabOptions::default()
        },
    )
    .await
    .expect("lab");
    lab.core.open_member("m-0010", 0).expect("member");
    let operation = lab.core.begin_receive("m-0010", 2_000).expect("op");
    let (quote, invoice) = lab
        .lightning
        .receive_lightning(&operation, 2_000)
        .await
        .expect("quote");
    gateway.bind("op-0010", invoice.clone(), 2_000).await;

    let client = reqwest::Client::new();
    let meta: serde_json::Value = client
        .get(gateway.lud06_url("op-0010"))
        .send()
        .await
        .expect("lud06")
        .json()
        .await
        .expect("json");
    assert_eq!(meta["minSendable"], meta["maxSendable"]);
    let callback_url = meta["callback"].as_str().expect("callback");
    let paid: serde_json::Value = client
        .get(format!("{callback_url}?amount={}", 2_000_u64 * 1_000))
        .send()
        .await
        .expect("callback")
        .json()
        .await
        .expect("json");
    assert_eq!(paid["pr"].as_str(), Some(invoice.as_str()));

    lab.lightning
        .wait_paid(&quote, std::time::Duration::from_secs(15))
        .await
        .expect("paid");
    lab.lightning.issue(&quote).await.expect("issue");
    lab.core.credit(&operation).expect("credit");

    let ledger = lab.read_ledger().expect("ledger");
    let _ = LNURL_GATEWAY;
    ledger.verify().expect("verify");
    server.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn static_lnurl_without_binding_is_refused() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    let gateway = LnurlGateway::new(format!("http://{addr}"));
    let unbound = gateway.lud06_url("unbound-user");
    let server = tokio::spawn(async move {
        axum::serve(listener, gateway.router())
            .await
            .expect("serve");
    });
    let client = reqwest::Client::new();
    let response = client.get(unbound).send().await.expect("send");
    assert_eq!(response.status(), 404);
    server.abort();
}
