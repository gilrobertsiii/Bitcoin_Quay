# Spikes

These notes record what was checked before the mint was built on top of each piece, and what the build does as a result. They describe this repository on 2026-12-01.

## CDK pins and toolchain

- Every CDK crate is pinned to `=0.18.3`: `cdk`, `cdk-common`, `cdk-sqlite`, `cdk-axum`, `cdk-fake-wallet`, `cdk-ldk-node`, `cdk-bdk`, `cdk-signatory`, and `cdk-http-client`.
- CDK 0.18.3 declares `rust-version = 1.85.0`. The repository toolchain is 1.91.0, so no toolchain change is needed.
- `cdk-signatory` runs `prost-build` in its build script, so building needs `protoc`. On Debian and Ubuntu, install it with `apt-get install protobuf-compiler`. CI installs it before building `mint/`.
- From a cold cache on four cores, `cdk` with the mint and wallet features, `cdk-sqlite`, `cdk-axum`, `cdk-fake-wallet`, `cdk-ldk-node`, and `cdk-bdk` build in about three minutes.
- Shared dependency versions match what CDK resolves, so the tree carries one copy of each native library: `rusqlite 0.31` (`libsqlite3-sys 0.28`), `bitcoin 0.32`, `miniscript 12.3`, `axum 0.8`, and `reqwest 0.12`.

## BLVM as the chain source

Tested against this fork's `blvm` release build on regtest. The config is [`lab/blvm-regtest.toml`](../lab/blvm-regtest.toml).

- The Core-compatible RPC on `127.0.0.1:18443` works with cookie auth. These methods worked: `getblockchaininfo` (reports `chain = "regtest"`), `getblockcount`, `getblockhash`, `getblock <hash> 0` (raw hex), `getrawtransaction`, `sendrawtransaction`, `testmempoolaccept`, `estimatesmartfee`, and `generatetoaddress`.
- `scantxoutset` is not implemented, and `getblock <hash> 2` returns txids only.
- BLVM limits RPC connections to 10 per IP per minute by default. The lab config raises `[rpc] max_connections_per_ip_per_minute` and `[dos_protection] max_connections_per_window`. `RpcChain` also keeps one pooled HTTP client so it reuses connections.
- The `blvm-index` 0.1.4 and `blvm-miniscript` 0.1.11 release binaries download and verify, but exit with status 101 right after the module handshake with this node build. Loading them also needs `modules.allow_unsigned_modules = true`. So in this lab there is no blvm-index Esplora listener and no `analyzepsbt`.

What the build does as a result:

- **Watch-only views.** The vault, the gate, and the auditor use `mint_core::chain::ScriptWatcher`. It follows scripts by scanning raw blocks over RPC, so no index module is needed.
- **PSBT checks.** `vault-gate` analyzes PSBTs locally with rust-miniscript. The finalizer runs the miniscript interpreter before anything is broadcast.
- **LDK and BDK.** The `ldk` and `bdk` backends are configured with BLVM's RPC, through `ChainSource::BitcoinRpc` and `bitcoin-rpc`. The regtest end-to-end job ([`lab/regtest-e2e.sh`](../lab/regtest-e2e.sh)) exercises them against a live node. Default CI uses CDK's fake backends and the in-memory chain.

## BitVault

- No BitVault SDK or co-signer API is published. `github.com/BitVaulty/bitvault-desktop` returns 404, and there are no `bitvault` crates on crates.io.
- The vault construction is published as B-SSL in [Vault Construction and Coordination Transport](https://blog.bitvault.sv/vault-construction-and-coordination-transport-two-orthogonal-layers-of-bitcoin-custody/) (2026-08-31). It is a Taproot tree with three script paths:
  - **Operational:** key A plus co-signer C. The configurable delay (two hours to fifteen days) rides on the transaction's lock time, and the convenience service refuses to co-sign a shorter delay.
  - **User fallback:** A plus B after a one-year absolute timelock (CLTV), with no co-signer.
  - **Recovery:** B plus C after a three-year absolute timelock.

What the build does as a result:

- `mint-vault`'s `bitvault` adapter builds that tree from public keys. It does not depend on BitVault software.
- `vault-gate` plays the convenience service's policy role. It co-signs only a spend that matches an approved Quay intent and carries the configured delay.
- If BitVault ships a self-hosted co-signer with a pre-sign hook, `vault-gate` can sit in front of it as a proxy. The `CoSigner` trait already separates the policy check from the key that signs.
- The `descriptor` adapter takes any public miniscript descriptor, such as Liana's. So vault support does not depend on BitVault.
