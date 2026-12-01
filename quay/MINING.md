# Mining harbor (Quay overlay)

Quay records **dual-controlled integration intents** for desk-scale mining and vendor-hosted operations. This crate does not run a pool, speak Stratum, custody keys, or sell hashrate.

## Lanes

| Connector | Purpose |
|-----------|---------|
| `mining-device` | On-prem Bitaxe-class hardware; caps apply per network |
| `commons-pool` | Membership in Bitcoin Commons Pool (profile limits networks) |
| `datum` | DATUM gateway enrollment for interoperability testing |
| `mining-vendor` | Hosted / MaaS vendor linkage (Quay does not provide the service) |

Non-mining connectors (`core-query`, etc.) are unchanged.

## Device caps (credit-union profile)

| Network | Max approved `mining-device` intents |
|---------|--------------------------------------|
| mainnet | 0 |
| signet | 1 |
| testnet | 1 |
| regtest | 1 |

Only `bitaxe` is allowed as `device_class`. Caps count **approved** intents at create and approve time.

## Coinbase sinks

Mining intents carry a **pointer**, not a wallet:

- `sink_class`: `byo` | `vault` | `till`
- `script_pointer`: payout script or address the operator attests (non-empty string)

`byo` is bring-your-own institutional custody. `vault` and `till` name slow reserve and enclosed mint hot till **scripts** defined elsewhere (BitVault / Cashu CDK sidecar). Quay still refuses `ActionKind::Custody` and does not hold keys.

## Operator paths (upstream, not in this crate)

- **Template sovereignty / solo Bitaxe**: upstream BLVM node RPC and ckpool solo (`getblocktemplate`, `submitblock`) — see BTCDecoded `blvm-node` examples.
- **Commons Pool**: `commonspool.org` / `blvm-commons-pool` on allowed networks (signet-first for this profile).
- **DATUM**: `blvm-datum` for gateway clients; Quay only records enrollment intent here.

## Out of scope

- Profitability or yield dashboards
- Pool protocol clients, `blvm-miningos`, or Quay-operated pool infrastructure
- ACH, PAN, member data, or freeform send