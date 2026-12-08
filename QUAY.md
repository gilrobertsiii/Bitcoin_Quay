# Bitcoin Quay

Bitcoin Quay is a compliance-oriented fork of [BTCDecoded/blvm](https://github.com/BTCDecoded/blvm). Credit unions are the first profile. The same controls are mapped for an auditor in a SOC 1 / SOC 2 crosswalk. That crosswalk is control design. It is not a SOC, PCI, or NACHA attestation.

Upstream base: `baeac633346ad9ff55b80ab7b8a55ebe0157d18c` (`upstream/main` when this fork was cut).

## What is upstream

The `blvm` binary, its features, and its release process stay Bitcoin Commons. This fork does not vendor `blvm-node`, `blvm-consensus`, or the other sibling crates.

`Cargo.toml` omits the upstream `[patch.crates-io]` block. That block points at sibling checkouts (`../blvm-node` and the rest) which are not in this repository. Dependencies resolve from crates.io. When you merge an upstream release tag, drop `[patch.crates-io]` again before building.

`upstream` is `https://github.com/BTCDecoded/blvm.git`. Merge their release tags. Do not push this fork to BTCDecoded remotes.

Release-note CI (`scripts/release/build_release_notes.py --check`) regenerates published sections from **git tags** merged into `HEAD` (for example `v0.3.0-beta.9`). A fresh Quay clone or GitHub mirror that has history but no tags will fail that job with empty regenerated sections. After adding the upstream remote:

```bash
git fetch upstream --tags
git push origin --tags
```

## What Quay adds

`quay/` is a separate package. It is not a workspace member and it is not linked into the default `blvm` binary. `blvm-payment` is the precedent: a separate process. `quay/module.toml` names the module for an operator who later copies the `quay` binary into a node `modules_dir`. It is not listed in `registry/modules.json`, and `blvm.toml.example` still points the registry at BTCDecoded.

The crate records intents and decisions:

- Maker and Compliance can create an intent.
- Checker and Compliance can decide an intent.
- The maker of an intent cannot decide it.
- Viewer and Examiner cannot create or decide.
- Evidence is append-only: actor, action, time, and vendor decision id.
- Integrations must name a connector on the profile allowlist.
- Mining enrollments use the same integration kind: connectors `mining-device`, `commons-pool`, `datum`, and `mining-vendor`, with network caps and coinbase sink pointers (`byo` | `vault` | `till` plus `script_pointer`). Quay does not run a pool or hold keys.
- Treasury intents (vault rebalance, till sweep, keyset rotation, issuance halt and resume, threshold release) name a destination from the profile allowlist, never a raw address.
- Only Compliance can decide a threshold release.
- A Service actor can record what happened to an approved intent. It cannot create or decide intents.
- Evidence is hash-chained. `quay verify` checks the chain, and `quay approvals` lists approved intents that have not run yet.
- The crate refuses freeform send, custody, PAN storage, ACH file generation, and member-data payloads.

```bash
cargo test --manifest-path quay/Cargo.toml
cargo run --manifest-path quay/Cargo.toml -- export --ledger ledger.json
cargo run --manifest-path quay/Cargo.toml -- verify --ledger ledger.json
cargo run --manifest-path quay/Cargo.toml -- approvals --ledger ledger.json
```

Profiles:

- `quay/profiles/credit-union.toml` — exam evidence, masked member data, vendor decision ids, core connectors plus mining harbor connectors; credit-union `[mining]` sets mainnet device cap to 0 and one Bitaxe-class device per signet, testnet, and regtest.
- `quay/MINING.md` — mining overlay lanes, caps, and coinbase sink pointers (control design, not a mining product).
- `quay/CONNECTORS.md` — shipped connector names and reserved future lanes. Core-query producers (Galoy preferred) describe the information-sharing beachhead and [`mint/fixtures/core-query/`](../mint/fixtures/core-query/). Bring-your-own wallets are a catalog: the credit union's existing member app shows only the core rail balance; `zeus-ln` (ZEUS Wallet) is the first Lightning name and is not on shipped allowlists. More Lightning wallets append the same way. Altcoin wallets wait for a later lane. Future vaults are a separate catalog: `pqsb-vault` (Espresso PQSB, SegWit one-time locks) is the first reserved vault name, is not on shipped allowlists, and needs the `pqsb` alpha feature.
- `quay/MEMPOOL.md` — mempool overlay, separate from the enclosed mint. `mempool-space` is a shared intelligence instance (Anti-Fraud Circle first); `mint-explorer` is the mint desk's own explorer and is not general employee access. Neither name is on shipped allowlists. Public mempool.space is not these connectors.
- `quay/profiles/soc-crosswalk.toml` — the same control set, plus criteria an auditor can test. `attestation = true` is rejected at load.
- `quay/profiles/credit-union-mint.toml` — the lab profile for `mint/`: governed treasury intents, named destinations, units, thresholds, and alpha features.

## The enclosed mint (`mint/`)

`mint/` is a separate Cargo workspace for a credit union's enclosed ecash mint. It is lab software: regtest for development and CI, signet for a shared lab. Configuration and startup refuse mainnet.

This is the only place in the repository where key custody is allowed. The mint signer, its Lightning and on-chain wallets, and the lab vault signers live here. `quay/` still refuses custody, and nothing anywhere in the repository does freeform send, PAN storage, or ACH file generation.

- `mint/crates/mint-core` — keyless types: configuration, the mainnet guard, units, named destinations, the `Door` trait, and the alpha locks.
- `mint/crates/quay-mintd` — the mint service. It embeds Cashu CDK and adds the enclosure, core-banking operation ids, the reserve-close sweeper, issuance halts, threshold holds, and keyset rotation gated by Quay intents.
- `mint/crates/mint-vault` — the `Vault` trait, BitVault and generic descriptor adapters, `vault-gate`, which lets a co-signer sign only spends that match an approved Quay intent, and a PQSB-SegWit gate that refuses every spend until a later activation.
- `mint/crates/mint-auditor` — a read-only reconciler that compares notes outstanding with the till and the vault, optionally compares core-query totals JSON (`--core-totals`), and writes an examiner export.
- `mint/crates/mint-lab` — a simulated core bank, desk wallets, and end-to-end scenarios.

Members never hold notes. The mint's notes are held by a few institutional desks. Member balances stay in the core banking system, and the mint sees only amounts and masked core operation ids.

```bash
cargo test --manifest-path mint/Cargo.toml
```

See [`mint/README.md`](mint/README.md).

## Promo site

`website/` is the public site for `bitcoinquay.com`. The Vercel project `bitcoin-quay` uses `website` as its root directory. The site does not ship the operator console, waitlist storage, or demo credentials.

## Deferred (may be open-sourced later)

The following stay out of the public tree for now and can be published in a later pass:

- Operator console (RBAC UI, approvals queue, integration boundary UI)
- Local planning materials under `planning/` (gitignored)

Until then, dual-control behavior is exercised via the `quay/` crate and its tests, not a shipped web console in this repository.
