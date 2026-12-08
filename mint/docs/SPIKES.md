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

- BLVM answers RPC a few seconds before its chainstate is ready. Until then, `getblockchaininfo` fails with "chain is not initialized". The lab script waits for the chain name before running anything.

What the build does as a result:

- **Watch-only views.** The vault, the gate, and the auditor use `mint_core::chain::ScriptWatcher`. It follows scripts by scanning raw blocks over RPC, so no index module is needed. Unconfirmed transactions are visible only through `ChainSource::tx_presence` (node `getrawtransaction`, or the lab `MemoryChain` queue). They are never backing.
- **Explorer.** There is no blvm-index Esplora listener in this lab, so there is no Mempool/Esplora sidecar yet. `mempool-space` is the reserved **intelligence** mempool (Anti-Fraud Circle and later tasks). `mint-explorer` is this mint's own explorer and is not general employee access. See [`quay/MEMPOOL.md`](../../quay/MEMPOOL.md).
- **PSBT checks.** `vault-gate` analyzes PSBTs locally with rust-miniscript. The finalizer runs the miniscript interpreter before anything is broadcast.
- **Live-node checks.** [`lab/regtest-e2e.sh`](../lab/regtest-e2e.sh) starts BLVM and runs `crates/mint-lab/tests/regtest.rs`. BLVM accepts and mines the gate's BitVault B-SSL script-path spend after the delay, and the user fallback spend (keys A and B, no co-signer) after its timelock.

### LDK on BLVM

What works:

- The mint starts on its real LDK backend through `ChainSource::BitcoinRpc`, and the admin API reports the LDK door.
- A second LDK node, the lab LP, syncs its on-chain wallet from BLVM.
- The LP opens a channel to the mint. BLVM accepts the funding transaction into its mempool.

What does not work yet:

- BLVM's block template leaves the funding transaction out, even after `prioritisetransaction`.
  - The transaction pays LDK's fallback fee rate, about 1 sat/vB of virtual size.
  - `estimatesmartfee` has no data on a fresh regtest chain, so LDK falls back.
  - The vault spends the gate broadcasts pay more and are mined in the next block.
  - The likely cause is that BLVM's template minimum is applied to full size rather than virtual size.
- The full Lightning scenario (channel open, member receive, member pay) is written in `regtest.rs` and marked `#[ignore]` until BLVM mines it.
- With two LDK nodes starting at once against one BLVM node, LDK's first fee-estimate update can time out. The lab script runs the live tests one at a time.

### BDK on BLVM

- `cdk-bdk` with `bitcoin-rpc` does not start against BLVM. Creating a fresh wallet fails with "Failed to determine the Bitcoin Core chain tip for a fresh wallet: the JSON result had an unexpected structure". BLVM's RPC replies are JSON-RPC 2.0, and some result shapes differ from Bitcoin Core's.
- Until that is resolved, the on-chain door on regtest uses CDK's fake on-chain backend. The till's watch-only view, which reads blocks with our own scanner, is not affected.
- Signet deployments can still point `cdk-bdk` at a Bitcoin Core-compatible node.

Default CI uses CDK's fake backends and the in-memory chain.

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

## PQSB (Espresso Practical Quantum Safe Bitcoin)

Recorded 2026-12-07. Control design; not a product and not a quantum attestation.

- PQSB-SegWit is a standard P2WSH lock (~1,060 vB, ~201 opcodes, lab default 80 bits with pins). Mainnet dust spends relay through the public mempool. PQSB-legacy is a bare nonstandard script that needs a miner side-channel; Quay will not use it.
- The locks are one-time. Spending reveals secrets. Address reuse is catastrophic. That does not match BitVault's ranged miniscript descriptor, change-back-to-vault, or `vault-gate`'s rust-miniscript finalize.
- There is no B-SSL-style recovery path (A+B, B+C). Examiner export must say one-time, unaudited, not a quantum attestation.
- The implementation is MIT; the explorer is separately unlicensed. This tree does not vendor the Python/C/CUDA solver or plaintext `lock.json`. A lab sidecar may invoke a separately cloned PQSB tree after activation. Secrets stay in `mint/` on regtest, mode 600.
- Mainnet demos do not lift the mint's mainnet guard. `LabNetwork` has no mainnet variant.

### BLVM relay of PQSB-SegWit

**Not yet tested on this lab's BLVM node.** BitVault script-path spends already mine here, so a standard P2WSH of about 1,060 vB may relay, but BLVM has also dropped Core-shaped RPC and low-fee LN funding. Do not assume it mines PQSB.

The manual spike is [`lab/pqsb-spike.sh`](../lab/pqsb-spike.sh):

1. Clone [EspressoSystems/pqsb](https://github.com/EspressoSystems/pqsb) outside this repository.
2. Build a level-64 SegWit lock, then level 80, with that tree. Keep secrets out of git.
3. Consensus-check the spend with Bitcoin Core's library, as Espresso's verifier does.
4. `sendrawtransaction` + generate on the lab BLVM node from [`lab/blvm-regtest.toml`](../lab/blvm-regtest.toml).
5. Record vbytes, fee rate, and whether the template included the spend.

If BLVM refuses (standardness, script limits, or template min fee on full size rather than vsize), write the refusal here and **do not** activate `pqsb-gate` spends. Do not point mintd at Bitcoin Core as a second chain. Do not add CUDA or Python to default mint CI.

What the build does as a result, until that spike passes:

- `pqsb-vault` / `vault-pqsb` / `alpha_features = ["pqsb"]` are reserved names. Shipped profiles do not list them.
- mint-core watches a public lock index (scriptPubKeys only) through `ScriptWatcher`.
- `till_sweep` to `vault-pqsb` must pay the next unused lock. A second payment to the same lock is refused.
- `pqsb-gate` compiles with `alpha-pqsb` and refuses every spend (`SPEND_ACTIVE = false`). The sidecar does not start a solver process.
- Hold for an independent **script** audit (not only Lean math), encrypted lock files, a recovery story, or Espresso's Bunker Mode before listing the connector on shipped profiles.
