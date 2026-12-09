# Enclosed mint (`mint/`)

A credit union's enclosed ecash mint, as lab software. It runs on regtest for development and CI, and on signet for a shared lab. Configuration and startup refuse mainnet. It is not for production member data, and nothing here is a certification.

Members never touch the mint. Their balances live in the core banking system. The mint's notes are held by a few institutional desks: treasury, Lightning ops, and settlement. The mint sees amounts and masked core operation ids, never who a member is. Every door out of the mint is governed by [Quay](../quay/) intents.

This is the only directory in the repository allowed to hold keys. `quay/` and `website/` never do.

## Crates

| Crate | Holds keys | What it does |
| --- | --- | --- |
| `mint-core` | no | Config, the mainnet guard, names, the `Door` trait, alpha locks, threshold admission, the locked Quay ledger store, descriptor watching, and a node-RPC chain source |
| `quay-mintd` | yes | Cashu CDK 0.18.3 behind a desk-only enclosure, with the Taler-derived controls |
| `mint-vault` | regtest signers only | BitVault B-SSL and generic descriptor vaults, and `vault-gate` |
| `mint-auditor` | no | Read-only reconciliation and the examiner export |
| `mint-lab` | regtest keys | Simulated core bank, desk wallets, lab LP, scenarios, and `quay-lab` |

## How a request is governed

```mermaid
flowchart LR
  Core[CoreBankSim] -->|"operation id"| Desk[DeskWallet]
  Desk -->|"service token + X-Quay-Operation-Id"| Enclosure
  subgraph mintd [quay-mintd]
    Enclosure --> CDK["CDK mint"]
    CDK --> Lightning["Lightning door"]
    CDK --> Onchain["On-chain door"]
  end
  Quay["Quay ledger"] -->|"approved intents"| Enclosure
  Quay -->|"approved intents"| Gate[vault-gate]
  Gate -->|"co-sign after checks"| Vault["BitVault or descriptor vault"]
  Vault -->|"refill after delay"| Onchain
  Auditor[mint-auditor] -->|"read-only"| CDK
  Auditor -->|"auto-halt"| Enclosure
```

### The enclosure

- **Desk tokens.** Desk wallets reach the Cashu API only with a service token. The listen address must be loopback or private.
- **One quote per operation.** Every mint or melt quote carries a core operation id and binds to exactly one quote. Batch minting is refused.
- **Treasury-only on-chain.** On-chain quotes come only from a treasury desk, under an approved intent:
  - Value comes in only as a vault rebalance: the mint quote's operation id is the intent id.
  - Value leaves only as a till sweep, to an address of the named vault.
- **Member payments.** Lightning payments for members enter only through core operation ids.
- **Bring-your-own wallets.** Members keep the Lightning wallet they already have. The credit union's existing member app shows only the core rail balance — not wallet capabilities. `zeus-ln` is the first reserved name ([ZEUS Wallet](https://zeusln.com/)); more Lightning wallets enroll the same way. They attach to this mint's Lightning door over BOLT11 under a core operation id and never receive a desk token or mint notes. Altcoin wallets are a later lane. See [`quay/CONNECTORS.md`](../quay/CONNECTORS.md).
- **Mempool.** Desk spends are broadcast into the node mempool. `ChainSource::tx_presence` can ask whether a txid is still there, confirmed, or unknown. That helper stays inside `mint/` for lab and gate code. Watch-only balances and the auditor still count confirmed blocks only. The shared intelligence mempool (`mempool-space`, Anti-Fraud Circle, and later tasks) is a separate Quay overlay and must not see till or vault scripts. This mint's own explorer is `mint-explorer`, not general employee access. See [`quay/MEMPOOL.md`](../quay/MEMPOOL.md).

### Controls taken from GNU Taler

| Taler idea | Here |
| --- | --- |
| Withdrawal operation ids from the bank | Every quote is bound to a core operation id |
| Narrow wire gateway | The `Door` trait: incoming, outgoing to named destinations, history, balance |
| Reserve closing | The sweeper closes paid quotes that never issued back to their core operation, and returns failed melts |
| Offline master key, revocation | Keysets rotate only under an approved Quay intent. Inactive keysets only take swaps. Signet requires a remote signatory |
| AML officer rules | An operation over the profile threshold waits for a Compliance-decided release |
| The auditor | `mint-auditor` reads the books read-only, records findings, and halts issuance when notes exceed backing. Optional `--core-totals` compares a core-query JSON report — see [`fixtures/core-query/`](fixtures/core-query/) and [`quay/CONNECTORS.md`](../quay/CONNECTORS.md) |

### Vaults

The `bitvault` policy builds BitVault's published B-SSL Taproot tree from public keys:

- **Operational path.** Key A and co-signer C. The delay rides on the transaction's lock time.
- **User fallback.** Keys A and B after about a year, with no co-signer.
- **Recovery.** Keys B and C after about three years.

The `descriptor` policy takes any public miniscript descriptor, such as a Liana wallet's.

`vault-gate` holds no key. It lets the co-signer sign only when all of these hold:

- The Quay ledger verifies.
- The intent is an approved vault rebalance that has not run yet.
- The PSBT spends confirmed vault outputs.
- The PSBT pays the till address of that rebalance exactly once, for the approved amount, and returns change to the vault.
- The fee is under the cap.
- The transaction carries the delay.

The gate holds the co-signed spend until its lock time passes, then broadcasts it and records the txid. Cancelling during the delay drops the spend.

### PQSB vault (alpha, inactive)

`pqsb-vault` is a reserved third vault connector for Espresso PQSB one-time P2WSH locks. It is not on shipped profiles. It is not a member wallet, not Lightning, and not PQSB-legacy.

The `alpha-pqsb` feature compiles `pqsb-gate`. Activation needs three locks:

1. the compile feature
2. `[alpha] pqsb = true`
3. `alpha_features = ["pqsb"]` in the Quay profile

If either the config or the profile asks for the feature without all three, startup fails and names the missing lock. With all three set, the lane is armed but every spend still refuses. The mint watches a **public** lock index (scriptPubKeys only). Change, when activated, must go to a fresh unused lock. Secrets stay in `mint/` on regtest. Do not list `pqsb-vault` on shipped profiles until a script audit, encrypted lock files, and a recovery path an examiner can test — or until Espresso's Bunker Mode can sit in front of vault-gate.

### Stable Channels (alpha, inactive)

The `alpha-stable-channels` feature compiles a Stable Channels door. Activation needs three locks:

1. the compile feature
2. `[alpha] stable_channels = true`
3. `alpha_features = ["stable-channels"]` in the Quay profile

If either the config or the profile asks for the feature without all three, startup fails and names the missing lock. With all three set, the door is armed but still refuses every call, and the reserved `usd` unit is refused at the enclosure.

## Build and test

```bash
sudo apt-get install -y protobuf-compiler   # CDK's signatory crate runs prost-build
cargo test --manifest-path mint/Cargo.toml --workspace
cargo test --manifest-path mint/Cargo.toml -p quay-mintd --features alpha-stable-channels
cargo test --manifest-path mint/Cargo.toml -p quay-mintd --features alpha-pqsb
cargo test --manifest-path mint/Cargo.toml -p mint-vault --features alpha-pqsb
```

The default tests use CDK's fake backends, the HTTP enclosure on loopback, and an in-memory regtest chain. They cover:

- receive and pay
- the token, operation id, and desk refusals
- threshold holds released by Compliance
- halt and resume
- intent-gated keyset rotation
- the sweeper
- vault refill through the gate
- till sweeps
- the auditor's fail-closed halt
- the mainnet refusal and the alpha locks

Against a live BLVM regtest node:

```bash
cargo build --release --locked          # builds blvm at the repo root
mint/lab/regtest-e2e.sh
```

This starts BLVM with [`lab/blvm-regtest.toml`](lab/blvm-regtest.toml) and checks:

- BLVM accepts the gate's B-SSL spend after the delay.
- BLVM accepts the user fallback spend.
- The mint runs on LDK.
- The lab LP syncs and opens a channel.

[docs/SPIKES.md](docs/SPIKES.md) records what does not work on BLVM yet. LDK channel funding is not mined, and BDK does not start.

## Lab threat model (read before signet deploy)

- **Mainnet** cannot be selected in configuration; startup also checks the node's reported chain.
- **On-chain vault and till** outflows require approved Quay intents, named destinations, and (for vault spends) the co-signer gate.
- **Lightning desk tokens** can pay arbitrary BOLT11 invoices under the profile's per-operation threshold without a separate Quay intent today. Treat `lightning-ops` Bearer tokens like hot-wallet keys. Dual-control for Lightning outflows is planned follow-up work.
- **`X-Quay-Operation-Id`** is syntactically validated but not yet cross-checked against the core bank in every path.
- **Inbound settlement** (`inbound-settlement`) is lab scaffolding: screening records a vendor id but does not clear credits until a real sanctions integration is wired.

## Running the binaries

The binaries are `quay-mintd`, `vault-gate`, `mint-auditor`, and `quay-lab`. Example configs are in [`lab/regtest/`](lab/regtest/) and [`lab/signet/`](lab/signet/).

```bash
quay-lab init --profile quay/profiles/credit-union-mint.toml --ledger run/quay-ledger.json
quay-mintd --config mint/lab/regtest/mint.toml
vault-gate --config mint/lab/regtest/gate.toml
mint-auditor --config mint/lab/regtest/mint.toml --token-file secrets/auditor.token --out run/examiner-export.json
mint-auditor ... --core-totals mint/fixtures/core-query/totals.match.json   # optional core-query beachhead
quay-lab propose --ledger run/quay-ledger.json --actor maker-1 --kind issuance_halt --connector cdk-mint --unit sat --ref change-42
quay-lab decide --ledger run/quay-ledger.json --actor checker-1 --role checker --intent int-1 --approve
```

`quay-lab` stands in for the operator console, which is not part of this repository.
