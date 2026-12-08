use crate::error::QuayError;
use crate::profile::MiningLimits;
use crate::types::{Intent, IntentRequest, MiningNetwork, Status};

pub const MINING_DEVICE: &str = "mining-device";
pub const COMMONS_POOL: &str = "commons-pool";
pub const DATUM: &str = "datum";
pub const MINING_VENDOR: &str = "mining-vendor";

pub const MINING_CONNECTORS: &[&str] = &[MINING_DEVICE, COMMONS_POOL, DATUM, MINING_VENDOR];

pub fn is_mining_connector(connector: &str) -> bool {
    MINING_CONNECTORS.contains(&connector)
}

pub fn profile_lists_mining_connector(connectors: &[String]) -> bool {
    connectors.iter().any(|name| is_mining_connector(name))
}

pub fn max_devices_for_network(limits: &MiningLimits, network: MiningNetwork) -> u32 {
    match network {
        MiningNetwork::Mainnet => limits.max_mainnet_devices,
        MiningNetwork::Signet => limits.max_signet_devices,
        MiningNetwork::Testnet => limits.max_testnet_devices,
        MiningNetwork::Regtest => limits.max_regtest_devices,
    }
}

/// Slots stay consumed after approval, execution, or failure. Only a rejected
/// enrollment frees the cap.
pub fn count_enrolled_devices(intents: &[Intent], network: MiningNetwork) -> u32 {
    intents
        .iter()
        .filter(|intent| {
            intent.status != Status::Rejected
                && intent.connector.as_deref() == Some(MINING_DEVICE)
                && intent.network == Some(network)
        })
        .count() as u32
}

pub fn validate_mining_request(
    connector: &str,
    request: &IntentRequest,
    limits: &MiningLimits,
    intents: &[Intent],
    approving_intent_id: Option<&str>,
) -> Result<(), QuayError> {
    let network = request.network.ok_or(QuayError::MissingMiningNetwork)?;
    let sink_class = request.sink_class.ok_or(QuayError::MissingSinkClass)?;
    let script = request
        .script_pointer
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(QuayError::MissingScriptPointer)?;

    let _ = script;
    let _ = sink_class;

    match connector {
        MINING_DEVICE => {
            let class = request
                .device_class
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or(QuayError::MissingDeviceClass)?;
            if class != limits.device_class {
                return Err(QuayError::DeviceClassRefused(class.to_string()));
            }
            let enrolled = count_enrolled_devices(intents, network);
            let max = max_devices_for_network(limits, network);
            if approving_intent_id.is_some() {
                if enrolled > max {
                    return Err(QuayError::MiningCapExceeded {
                        network: network.to_string(),
                        max,
                    });
                }
            } else if enrolled >= max {
                return Err(QuayError::MiningCapExceeded {
                    network: network.to_string(),
                    max,
                });
            }
        }
        COMMONS_POOL => {
            if !limits
                .commons_pool_networks
                .iter()
                .any(|name| name == network.as_str())
            {
                return Err(QuayError::CommonsPoolNetworkRefused {
                    network: network.to_string(),
                });
            }
        }
        DATUM | MINING_VENDOR => {}
        _ => {}
    }

    Ok(())
}

pub fn mining_detail(request: &IntentRequest, connector: &str) -> String {
    let network = request.network.map(|n| n.to_string()).unwrap_or_default();
    let sink = request
        .sink_class
        .map(|s| s.to_string())
        .unwrap_or_default();
    let script = request.script_pointer.as_deref().unwrap_or("");
    let device = request.device_class.as_deref().unwrap_or("");
    if connector == MINING_DEVICE {
        format!(
            "connector={connector} network={network} class={device} sink={sink} script={script}"
        )
    } else {
        format!("connector={connector} network={network} sink={sink} script={script}")
    }
}
