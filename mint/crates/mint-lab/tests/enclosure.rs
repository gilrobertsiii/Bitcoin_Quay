use mint_lab::lab::LIGHTNING;
use mint_lab::{Lab, LabOptions};
use quay::{ActionKind, Decision, GovernedRequest, QuayError, Role, Status, actor};
use quay_mintd::store::BindingState;

fn sat_control(kind: ActionKind) -> GovernedRequest {
    GovernedRequest::unit_control(kind, "cdk-mint", "sat", "change-ticket")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn member_receive_and_pay_through_the_enclosure() {
    let lab = Lab::start("receive-pay", LabOptions::default())
        .await
        .expect("lab");
    lab.core.open_member("m-0001", 0).expect("member");

    let receive = lab.member_receive("m-0001", 10_000).await.expect("receive");
    assert_eq!(lab.core.balance("m-0001").expect("balance"), 10_000);
    assert_eq!(lab.lightning.balance().await.expect("desk"), 10_000);

    let (pay, result) = lab
        .member_pay("m-0001", 4_000, &Lab::invoice(4_000))
        .await
        .expect("pay");
    assert!(result.paid, "{result:?}");
    assert_eq!(lab.core.balance("m-0001").expect("balance"), 6_000);

    let received = lab
        .mint
        .store
        .binding_by_operation(receive.as_str())
        .expect("query")
        .expect("binding");
    assert_eq!(received.state, BindingState::Issued);
    assert_eq!(received.desk, LIGHTNING);
    assert_eq!(received.settled_amount, 10_000);
    let paid = lab
        .mint
        .store
        .binding_by_operation(pay.as_str())
        .expect("query")
        .expect("binding");
    assert_eq!(paid.state, BindingState::Paid);

    let status = lab.mint.status().await.expect("status");
    let door = status
        .doors
        .iter()
        .find(|door| door.connector == "ldk-lightning")
        .expect("door");
    let notes = lab.lightning.balance().await.expect("desk");
    assert_eq!(
        door.balance,
        Some(notes),
        "the door backs exactly the notes after fees"
    );
    assert!(notes < 6_000, "the melt paid a routing fee");
    lab.read_ledger().expect("ledger verifies");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn requests_need_a_desk_token_an_operation_id_and_their_own_quotes() {
    let lab = Lab::start("enclosure", LabOptions::default())
        .await
        .expect("lab");
    let client = reqwest::Client::new();
    let quote_url = format!("{}/v1/mint/quote/bolt11", lab.cashu_url);
    let body = serde_json::json!({"amount": 1000, "unit": "sat"});

    let anonymous = client
        .post(&quote_url)
        .json(&body)
        .send()
        .await
        .expect("send");
    assert_eq!(anonymous.status(), 401);
    let info = client
        .get(format!("{}/v1/info", lab.cashu_url))
        .send()
        .await
        .expect("send");
    assert_eq!(info.status(), 401, "even reads need a desk token");

    let no_operation = client
        .post(&quote_url)
        .bearer_auth(&lab.tokens.lightning)
        .json(&body)
        .send()
        .await
        .expect("send");
    assert_eq!(no_operation.status(), 400);
    assert!(
        no_operation
            .text()
            .await
            .expect("text")
            .contains("missing_operation_id")
    );

    let first = client
        .post(&quote_url)
        .bearer_auth(&lab.tokens.lightning)
        .header("x-quay-operation-id", "op-777")
        .json(&body)
        .send()
        .await
        .expect("send");
    assert_eq!(first.status(), 200);
    let quote: serde_json::Value = first.json().await.expect("json");
    let reused = client
        .post(&quote_url)
        .bearer_auth(&lab.tokens.lightning)
        .header("x-quay-operation-id", "op-777")
        .json(&body)
        .send()
        .await
        .expect("send");
    assert_eq!(reused.status(), 409);

    let other_desk = client
        .get(format!(
            "{}/v1/mint/quote/bolt11/{}",
            lab.cashu_url,
            quote["quote"].as_str().expect("id")
        ))
        .bearer_auth(&lab.tokens.treasury)
        .send()
        .await
        .expect("send");
    assert_eq!(other_desk.status(), 403);

    let onchain_by_ops = client
        .post(format!("{}/v1/mint/quote/onchain", lab.cashu_url))
        .bearer_auth(&lab.tokens.lightning)
        .header("x-quay-operation-id", "op-778")
        .json(&serde_json::json!({"unit": "sat"}))
        .send()
        .await
        .expect("send");
    assert!(!onchain_by_ops.status().is_success());

    let admin = client
        .post(format!("{}/quay/v1/sync", lab.admin_url))
        .bearer_auth(&lab.tokens.auditor)
        .send()
        .await
        .expect("send");
    assert_eq!(admin.status(), 403, "the read-only token cannot sync");
    let status = client
        .get(format!("{}/quay/v1/status", lab.admin_url))
        .bearer_auth(&lab.tokens.auditor)
        .send()
        .await
        .expect("send");
    assert_eq!(status.status(), 200);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn threshold_holds_until_compliance_releases() {
    let lab = Lab::start(
        "threshold",
        LabOptions {
            threshold_sat: 50_000,
            ..LabOptions::default()
        },
    )
    .await
    .expect("lab");
    lab.core.open_member("m-0002", 0).expect("member");
    let operation = lab.core.begin_receive("m-0002", 60_000).expect("operation");

    let held = lab
        .receive_for(&operation, 60_000, None)
        .await
        .expect_err("held");
    assert!(held.contains("threshold_hold"), "{held}");
    let ledger = lab.read_ledger().expect("ledger");
    assert!(
        ledger
            .evidence()
            .iter()
            .any(|event| event.kind == "mint.threshold_hold"
                && event.vendor_decision_id.as_deref() == Some(operation.as_str()))
    );

    let release = GovernedRequest::threshold_release(
        "cdk-mint",
        "sat",
        60_000,
        operation.as_str(),
        "aml-case-12",
    );
    let pending = lab
        .ledger
        .update_as(|ledger| {
            ledger.create_governed_intent(&actor("maker-1", Role::Maker), release, "t0")
        })
        .expect("propose");
    let refused = lab.ledger.update_as(|ledger| {
        ledger.decide(
            &actor("checker-1", Role::Checker),
            &pending,
            Decision::Approve,
            "t1",
        )
    });
    assert!(matches!(
        refused,
        Err(mint_core::LedgerStoreError::Quay(
            QuayError::ComplianceDecides(_)
        ))
    ));
    lab.ledger
        .update_as(|ledger| {
            ledger.decide(
                &actor("compliance-1", Role::Compliance),
                &pending,
                Decision::Approve,
                "t2",
            )
        })
        .expect("compliance release");

    let quote = lab
        .receive_for(&operation, 60_000, None)
        .await
        .expect("released");
    lab.core.credit(&operation).expect("credit");
    let ledger = lab.read_ledger().expect("ledger");
    let release = ledger.intent(&pending).expect("intent");
    assert_eq!(release.status, Status::Executed);
    assert_eq!(release.outcome_ref.as_deref(), Some(quote.as_str()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn halt_blocks_issuance_until_an_approved_resume() {
    let lab = Lab::start("halt", LabOptions::default())
        .await
        .expect("lab");
    lab.core.open_member("m-0003", 0).expect("member");
    lab.member_receive("m-0003", 8_000).await.expect("receive");

    let halt = lab
        .approve(sat_control(ActionKind::IssuanceHalt))
        .expect("halt");
    lab.mint.sync_controls().await.expect("sync");
    let refused = lab
        .member_receive("m-0003", 1_000)
        .await
        .expect_err("halted");
    assert!(refused.contains("issuance_halted"), "{refused}");

    let refused_pay = lab
        .member_pay("m-0003", 2_000, &Lab::invoice(2_000))
        .await
        .expect_err("melts blocked while halted");
    assert!(
        refused_pay.contains("halt") || refused_pay.contains("issuance_halted"),
        "{refused_pay}"
    );

    let resume = lab
        .approve(sat_control(ActionKind::IssuanceResume))
        .expect("resume");
    lab.mint.sync_controls().await.expect("sync");
    lab.member_receive("m-0003", 1_000)
        .await
        .expect("issuing again");

    let ledger = lab.read_ledger().expect("ledger");
    for (intent, reference) in [(&halt, "halted:sat"), (&resume, "resumed:sat")] {
        let intent = ledger.intent(intent).expect("intent");
        assert_eq!(intent.status, Status::Executed);
        assert_eq!(intent.outcome_ref.as_deref(), Some(reference));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn keysets_rotate_only_under_an_approved_intent() {
    let lab = Lab::start("rotation", LabOptions::default())
        .await
        .expect("lab");
    lab.core.open_member("m-0004", 0).expect("member");
    lab.member_receive("m-0004", 5_000).await.expect("receive");
    let before = lab.mint.status().await.expect("status").units[0]
        .active_keyset
        .clone()
        .expect("active");

    lab.mint
        .sync_controls()
        .await
        .expect("sync with nothing approved");
    let unchanged = lab.mint.status().await.expect("status").units[0]
        .active_keyset
        .clone();
    assert_eq!(unchanged.as_deref(), Some(before.as_str()));

    let rotation = lab
        .approve(sat_control(ActionKind::KeysetRotation))
        .expect("rotation");
    lab.mint.sync_controls().await.expect("sync");
    let unit = lab.mint.status().await.expect("status").units[0].clone();
    let after = unit.active_keyset.clone().expect("active");
    assert_ne!(after, before);
    assert!(unit.inactive_keysets.contains(&before));

    let ledger = lab.read_ledger().expect("ledger");
    let recorded = ledger.intent(&rotation).expect("intent");
    assert_eq!(recorded.status, Status::Executed);
    assert_eq!(recorded.outcome_ref.as_deref(), Some(after.as_str()));

    assert_eq!(
        lab.lightning.keysets_held().await.expect("held"),
        vec![before.clone()]
    );
    let balance = lab
        .lightning
        .refresh()
        .await
        .expect("swap into the new keyset");
    assert_eq!(balance, 5_000);
    assert_eq!(
        lab.lightning.keysets_held().await.expect("held"),
        vec![after.clone()]
    );
    lab.member_receive("m-0004", 1_000)
        .await
        .expect("issue on the new keyset");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn sweeper_closes_paid_quotes_that_never_issued_and_returns_failed_melts() {
    let lab = Lab::start("sweeper", LabOptions::default())
        .await
        .expect("lab");
    lab.core.open_member("m-0005", 0).expect("member");
    lab.member_receive("m-0005", 20_000).await.expect("funding");

    let stranded = lab.core.begin_receive("m-0005", 3_000).expect("operation");
    let (quote, _) = lab
        .lightning
        .receive_lightning(&stranded, 3_000)
        .await
        .expect("quote");
    lab.lightning
        .wait_paid(&quote, std::time::Duration::from_secs(15))
        .await
        .expect("paid");

    let failed = lab
        .member_pay("m-0005", 1_000, &Lab::failing_invoice(1_000))
        .await;
    let failed_op = match failed {
        Ok((operation, result)) => {
            assert!(!result.paid);
            operation
        }
        Err(_) => lab
            .mint
            .store
            .bindings(Some(BindingState::Open))
            .expect("open")
            .into_iter()
            .find(|binding| binding.direction == quay_mintd::store::BindingDirection::Out)
            .map(|binding| binding.operation_id.parse().expect("op"))
            .expect("open melt"),
    };

    let report = lab.mint.sweep_older_than(0).await.expect("sweep");
    assert!(report.closed.contains(&stranded.to_string()), "{report:?}");
    lab.core
        .close(&stranded)
        .expect("core closes the operation");

    let late = lab
        .lightning
        .issue(&quote)
        .await
        .expect_err("closed quotes never issue");
    assert!(late.contains("quote_settled"), "{late}");

    let melt = lab
        .mint
        .store
        .binding_by_operation(failed_op.as_str())
        .expect("query")
        .expect("binding");
    assert_eq!(melt.state, BindingState::Returned, "{report:?}");

    let ledger = lab.read_ledger().expect("ledger");
    assert!(
        ledger
            .evidence()
            .iter()
            .any(|event| event.kind == "mint.reserve_closed")
    );
    assert!(
        ledger
            .evidence()
            .iter()
            .any(|event| event.kind == "mint.melt_returned")
    );
    assert_eq!(lab.core.balance("m-0005").expect("balance"), 23_000);
}
