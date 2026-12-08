use std::path::{Path, PathBuf};
use std::sync::Arc;

use mint_core::config::DeskConfig;
use mint_core::tokens::hash_token;
use mint_core::{AlphaStatus, ChainSource, LedgerStore, MemoryChain, MintdConfig, NetworkError};
use quay::{Ledger, Profile};
use quay_mintd::{EnclosedMint, MintdError, Refusal};

const HASH: &str = "abababababababababababababababababababababababababababababababab";
const AUDITOR_HASH: &str = "cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd";

fn dir(tag: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("quay-mintd-{tag}-{stamp}"));
    std::fs::create_dir_all(&dir).expect("dir");
    dir
}

fn profile(alpha: bool) -> Profile {
    let (units, features) = if alpha {
        ("[\"sat\", \"usd\"]", "[\"stable-channels\"]")
    } else {
        ("[\"sat\"]", "[]")
    };
    Profile::from_toml_str(&format!(
        r#"
name = "startup"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["issuance_halt"]
connectors = ["cdk-mint"]
units = {units}
alpha_features = {features}
"#
    ))
    .expect("profile")
}

fn config(
    dir: &Path,
    network: &str,
    runtime_alpha: bool,
    usd: bool,
) -> Result<MintdConfig, mint_core::ConfigError> {
    std::fs::write(
        dir.join("mint.mnemonic"),
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    )
    .expect("mnemonic");
    let units = if usd {
        "[\"sat\", \"usd\"]"
    } else {
        "[\"sat\"]"
    };
    MintdConfig::from_toml_str(&format!(
        r#"
network = "{network}"

[node]
rpc_url = "http://127.0.0.1:18443"
auth = {{ kind = "cookie", path = "unused" }}

[quay]
ledger = "{ledger}"
service_id = "quay-mintd"

[enclosure]
listen = "127.0.0.1:0"
admin_listen = "127.0.0.1:1"
admin_token_sha256 = "{HASH}"
auditor_token_sha256 = "{AUDITOR_HASH}"

[[desks]]
name = "treasury"
token_sha256 = "{desk}"
treasury = true

[mint]
data_dir = "{data}"
units = {units}

[signatory]
mode = "embedded"
mnemonic_file = "{mnemonic}"

[lightning]
backend = "fake"

[alpha]
stable_channels = {runtime_alpha}
"#,
        ledger = dir.join("ledger.json").display(),
        desk = hash_token("desk"),
        data = dir.join("mint").display(),
        mnemonic = dir.join("mint.mnemonic").display(),
    ))
}

fn ledger(dir: &Path, alpha: bool) {
    LedgerStore::open(dir.join("ledger.json"), "test")
        .create_if_missing(&Ledger::from_profile(profile(alpha)))
        .expect("ledger");
}

fn regtest() -> Arc<dyn ChainSource> {
    Arc::new(MemoryChain::new())
}

async fn start(
    config: MintdConfig,
    chain: Arc<dyn ChainSource>,
) -> Result<Arc<EnclosedMint>, MintdError> {
    EnclosedMint::start(config, chain).await
}

#[tokio::test]
async fn mainnet_is_refused_in_config_and_at_the_node() {
    let dir = dir("mainnet");
    ledger(&dir, false);
    let err = config(&dir, "mainnet", false, false).expect_err("config");
    assert!(err.to_string().contains("mainnet"), "{err}");

    let regtest_config = config(&dir, "regtest", false, false).expect("config");
    let err = start(
        regtest_config.clone(),
        Arc::new(MemoryChain::with_chain_name("main")),
    )
    .await
    .err()
    .expect("node on main");
    assert!(
        matches!(err, MintdError::Network(NetworkError::MainnetRefused)),
        "{err}"
    );

    let err = start(
        regtest_config,
        Arc::new(MemoryChain::with_chain_name("signet")),
    )
    .await
    .err()
    .expect("wrong chain");
    assert!(
        matches!(err, MintdError::Network(NetworkError::ChainMismatch { .. })),
        "{err}"
    );
}

#[tokio::test]
async fn alpha_is_off_by_default_and_the_usd_unit_is_refused() {
    let dir = dir("alpha-off");
    ledger(&dir, false);
    let app = start(
        config(&dir, "regtest", false, false).expect("config"),
        regtest(),
    )
    .await
    .expect("start");
    assert_eq!(app.alpha, AlphaStatus::Off);
    assert_eq!(
        app.status().await.expect("status").alpha_stable_channels,
        "off"
    );
    let desk = DeskConfig {
        name: "treasury".parse().expect("desk"),
        token_sha256: hash_token("desk"),
        treasury: true,
    };
    let refusal = app
        .gate
        .admit_mint_quote(
            &desk,
            &"op-1".parse().expect("op"),
            "bolt11",
            "usd",
            Some(100),
        )
        .expect_err("usd");
    assert!(
        matches!(refusal, Refusal::AlphaInactive { .. }),
        "{refusal:?}"
    );
}

#[tokio::test]
async fn requesting_alpha_names_the_missing_lock() {
    let compiled = cfg!(feature = "alpha-stable-channels");

    let dir_a = dir("alpha-profile-only");
    ledger(&dir_a, true);
    let err = start(
        config(&dir_a, "regtest", false, false).expect("config"),
        regtest(),
    )
    .await
    .err()
    .expect("profile asks, runtime off");
    let expected = if compiled {
        "the runtime [alpha] switch"
    } else {
        "the compile-time Cargo feature"
    };
    assert!(err.to_string().contains(expected), "{err}");

    let dir_b = dir("alpha-runtime-only");
    ledger(&dir_b, false);
    let err = start(
        config(&dir_b, "regtest", true, false).expect("config"),
        regtest(),
    )
    .await
    .err()
    .expect("runtime asks, profile off");
    let expected = if compiled {
        "the Quay profile's alpha_features entry"
    } else {
        "the compile-time Cargo feature"
    };
    assert!(err.to_string().contains(expected), "{err}");

    assert!(
        config(&dir_b, "regtest", false, true).is_err(),
        "the usd unit needs the runtime switch"
    );
}

#[cfg(feature = "alpha-stable-channels")]
#[tokio::test]
async fn all_three_locks_arm_the_door_but_it_stays_inactive() {
    use mint_core::{Door, DoorError};

    let dir = dir("alpha-armed");
    ledger(&dir, true);
    let app = start(
        config(&dir, "regtest", true, true).expect("config"),
        regtest(),
    )
    .await
    .expect("start");
    assert_eq!(app.alpha, AlphaStatus::Armed);
    assert_eq!(
        app.status().await.expect("status").alpha_stable_channels,
        "armed (inactive)"
    );
    let door = app.stable_door.clone().expect("door");
    assert!(matches!(
        door.balance().await,
        Err(DoorError::AlphaDisabled(_))
    ));
    let desk = DeskConfig {
        name: "treasury".parse().expect("desk"),
        token_sha256: hash_token("desk"),
        treasury: true,
    };
    let refusal = app
        .gate
        .admit_mint_quote(
            &desk,
            &"op-2".parse().expect("op"),
            "bolt11",
            "usd",
            Some(100),
        )
        .expect_err("usd");
    assert!(
        matches!(refusal, Refusal::AlphaInactive { .. }),
        "{refusal:?}"
    );
}

fn pqsb_profile(enabled: bool) -> Profile {
    let features = if enabled { "[\"pqsb\"]" } else { "[]" };
    Profile::from_toml_str(&format!(
        r#"
name = "startup-pqsb"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["issuance_halt"]
connectors = ["cdk-mint"]
units = ["sat"]
alpha_features = {features}
"#
    ))
    .expect("profile")
}

fn pqsb_config(dir: &Path, runtime: bool) -> Result<MintdConfig, mint_core::ConfigError> {
    std::fs::write(
        dir.join("mint.mnemonic"),
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    )
    .expect("mnemonic");
    MintdConfig::from_toml_str(&format!(
        r#"
network = "regtest"

[node]
rpc_url = "http://127.0.0.1:18443"
auth = {{ kind = "cookie", path = "unused" }}

[quay]
ledger = "{ledger}"
service_id = "quay-mintd"

[enclosure]
listen = "127.0.0.1:0"
admin_listen = "127.0.0.1:1"
admin_token_sha256 = "{HASH}"
auditor_token_sha256 = "{AUDITOR_HASH}"

[[desks]]
name = "treasury"
token_sha256 = "{desk}"
treasury = true

[mint]
data_dir = "{data}"
units = ["sat"]

[signatory]
mode = "embedded"
mnemonic_file = "{mnemonic}"

[lightning]
backend = "fake"

[alpha]
pqsb = {runtime}
"#,
        ledger = dir.join("ledger.json").display(),
        desk = hash_token("desk"),
        data = dir.join("mint").display(),
        mnemonic = dir.join("mint.mnemonic").display(),
    ))
}

fn pqsb_ledger(dir: &Path, enabled: bool) {
    LedgerStore::open(dir.join("ledger.json"), "test")
        .create_if_missing(&Ledger::from_profile(pqsb_profile(enabled)))
        .expect("ledger");
}

#[tokio::test]
async fn pqsb_is_off_by_default() {
    let dir = dir("pqsb-off");
    pqsb_ledger(&dir, false);
    let app = start(pqsb_config(&dir, false).expect("config"), regtest())
        .await
        .expect("start");
    assert_eq!(app.alpha_pqsb, AlphaStatus::Off);
    assert_eq!(app.status().await.expect("status").alpha_pqsb, "off");
}

#[tokio::test]
async fn requesting_pqsb_names_the_missing_lock() {
    let compiled = cfg!(feature = "alpha-pqsb");

    let dir_a = dir("pqsb-profile-only");
    pqsb_ledger(&dir_a, true);
    let err = start(pqsb_config(&dir_a, false).expect("config"), regtest())
        .await
        .err()
        .expect("profile asks, runtime off");
    let expected = if compiled {
        "the runtime [alpha] switch"
    } else {
        "the compile-time Cargo feature"
    };
    assert!(err.to_string().contains(expected), "{err}");

    let dir_b = dir("pqsb-runtime-only");
    pqsb_ledger(&dir_b, false);
    let err = start(pqsb_config(&dir_b, true).expect("config"), regtest())
        .await
        .err()
        .expect("runtime asks, profile off");
    let expected = if compiled {
        "the Quay profile's alpha_features entry"
    } else {
        "the compile-time Cargo feature"
    };
    assert!(err.to_string().contains(expected), "{err}");
}

#[cfg(feature = "alpha-pqsb")]
#[tokio::test]
async fn all_three_pqsb_locks_arm_the_lane_but_spends_stay_inactive() {
    let dir = dir("pqsb-armed");
    pqsb_ledger(&dir, true);
    let app = start(pqsb_config(&dir, true).expect("config"), regtest())
        .await
        .expect("start");
    assert_eq!(app.alpha_pqsb, AlphaStatus::Armed);
    assert_eq!(
        app.status().await.expect("status").alpha_pqsb,
        "armed (inactive)"
    );
}
