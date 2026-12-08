use mint_lab::lab::LIGHTNING;
use mint_lab::{Lab, LabOptions};
use quay::{Decision, IntentRequest, Role, ZEUS_LN, actor, is_byo_wallet_connector};
use quay_mintd::store::BindingState;

fn byow_lab_options() -> LabOptions {
    LabOptions {
        profile: "credit-union-mint-byow",
        ..LabOptions::default()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn zeus_ln_member_pays_mint_bolt11() {
    let lab = Lab::start("zeus-byow", byow_lab_options())
        .await
        .expect("lab");
    lab.core.open_member("m-0006", 0).expect("member");

    let before_desk = lab.lightning.balance().await.expect("desk");
    let receive = lab
        .member_receive_with_source("m-0006", 12_500, ZEUS_LN)
        .await
        .expect("receive");
    assert_eq!(lab.core.balance("m-0006").expect("balance"), 12_500);
    assert_eq!(
        lab.lightning.balance().await.expect("desk"),
        before_desk + 12_500
    );

    let binding = lab
        .mint
        .store
        .binding_by_operation(receive.as_str())
        .expect("query")
        .expect("binding");
    assert_eq!(binding.state, BindingState::Issued);
    assert_eq!(binding.desk, LIGHTNING);

    let ledger = lab.read_ledger().expect("ledger");
    let byow = ledger
        .evidence()
        .iter()
        .find(|event| event.kind == "mint.byow_inbound")
        .expect("byow evidence");
    assert!(byow.detail.contains("source=zeus-ln"));
    assert!(byow.detail.contains("quote="));
    assert!(byow.detail.contains("payment_hash="));
    assert_eq!(byow.vendor_decision_id.as_deref(), Some(receive.as_str()));

    let status = lab.mint.status().await.expect("status");
    let door = status
        .doors
        .iter()
        .find(|door| door.connector == "ldk-lightning")
        .expect("mint lightning door unchanged");
    assert!(door.balance.is_some());
    ledger.verify().expect("verify");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn settlement_plugin_cannot_pose_as_byo_source() {
    let lab = Lab::start("byow-refuse-settlement", byow_lab_options())
        .await
        .expect("lab");
    lab.core.open_member("m-0007", 0).expect("member");
    let err = lab
        .member_receive_with_source("m-0007", 1_000, quay::SETTLEMENT_LND)
        .await
        .expect_err("settlement");
    assert!(err.contains("settlement-lnd"));
}

#[test]
fn mint_byow_profile_lists_zeus_ln_only_on_lab_sidecar() {
    let path = mint_lab::lab::repo_profile("credit-union-mint-byow");
    let profile = quay::Profile::load(&path).expect("byow profile");
    assert!(profile.connectors.iter().any(|name| name == ZEUS_LN));

    let shipped = quay::Profile::load(mint_lab::lab::repo_profile("credit-union-mint"))
        .expect("shipped mint");
    assert!(!shipped.connectors.iter().any(|name| name == ZEUS_LN));

    let mut ledger = quay::Ledger::from_profile(profile);
    let id = ledger
        .create_intent(
            &actor("maker-1", Role::Maker),
            IntentRequest::integration(ZEUS_LN, "vd-zeus-lab"),
            "2026-12-08T14:00:00Z",
        )
        .expect("create");
    ledger
        .decide(
            &actor("checker-1", Role::Checker),
            &id,
            Decision::Approve,
            "2026-12-08T14:05:00Z",
        )
        .expect("approve");
    assert!(is_byo_wallet_connector(ZEUS_LN));
}
