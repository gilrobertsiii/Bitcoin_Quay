# Connectors

Quay records dual-controlled intents against **named connectors**. A name on a profile allowlist is not a running integration. The crate does not speak Lightning, Cashu, wallet, or explorer APIs.

This describes control design. It is not a certification, and it is not an endorsement of any wallet.

## Shipped (on profile allowlists)

| Connector | Profiles | Purpose |
|-----------|----------|---------|
| `core-query` | credit-union, credit-union-mint, soc-crosswalk | Core-banking query vendor |
| `sanctions-vendor` | credit-union, credit-union-mint, soc-crosswalk | Sanctions screening vendor |
| `processor-decision` | credit-union, credit-union-mint, soc-crosswalk | Processor decision id |
| `cdk-mint` | credit-union-mint | Enclosed Cashu mint (`mint/`) |
| `ldk-lightning` | credit-union-mint | Mint Lightning door (LDK) |
| `bdk-onchain` | credit-union-mint | Mint on-chain door |
| `bitvault-vault` | credit-union-mint | BitVault B-SSL vault |
| `descriptor-vault` | credit-union-mint | Generic descriptor vault |
| `mining-device`, `commons-pool`, `datum`, `mining-vendor` | credit-union, soc-crosswalk | Mining harbor — see [`MINING.md`](MINING.md) |

`stable-channels-lsp` is the Stable Channels alpha door. It is not on shipped profiles. Activation needs the three locks in [`mint/README.md`](../mint/README.md).

## Core-query producers (information sharing)

`core-query` is already on shipped profiles. Maker and Checker approve an `integration` intent with a **vendor decision id** from the core vendor. Quay records that enrollment in the hash-chained evidence log. This section is the beachhead: **totals and vendor ids only** — not payments, desk tokens, Lightning, vault co-sign, or ACH.

Galoy is the preferred named producer of the totals report. Use the vendor decision id to distinguish Galoy from another core. Do **not** add a separate `galoy` connector name to profiles.

### Totals contract

The schema and fixtures live in [`mint/fixtures/core-query/`](../mint/fixtures/core-query/):

- Four fields: `unit`, `member_liabilities_minor`, `net_settled_minor`, `closed_minor`
- No member identifiers, PAN, ACH, or keys
- `member_liabilities_minor` is **reported**; the auditor does not equate it to mint notes outstanding

Mint-lab tenants pass the JSON to `mint-auditor --core-totals <path>`. Governance-only tenants (`credit-union`, no enclosed mint) enroll `core-query` and skip the file.

### Two tenant types, one file

| Tenant | Who writes the totals JSON |
| --- | --- |
| Already runs Galoy | Galoy books (sandbox first), exported read-only |
| Does not run Galoy | The core they already use, or a Galoy lab tenant labeled **not** the system of record |

Core conversion is out of scope for this beachhead. Ecosystem listings for Galoy are discovery only — see the Bitcoin Quay website — and do not authorize a connector beyond what the profile already ships.

### Out of scope

- Invoices, desk service tokens, live `X-Quay-Operation-Id` quote loops
- Bria, Cala, or vendoring Galoy's closed core in this repository
- Galoy executing a Quay-approved treasury payout from this slice

## Bring-your-own wallets (future)

Members who already have a self-custodial Lightning wallet can settle with a credit union **without depositing that wallet into the mint**. The mint still holds notes only at institutional desks. Member balances stay in core banking. Every Lightning movement still carries a core operation id.

This lane is a **catalog**. ZEUS is the first reserved name. Many more Lightning wallets enroll the same way: another kebab-case connector, dual-controlled as an integration, kept off the Cashu API. Settlement is BOLT11 at the mint Lightning door, so the credit union member app does not change per wallet. Altcoin wallets are a later lane and are not named here.

### Member surface

The member surface is the **credit union's existing member app** (the core-banking / digital-banking vendor the credit union already runs). It is not Bitcoin Quay, and it is not a wallet.

That app shows **only the rail balance** the core records for the member — the same kind of figure they already see for other products. It does not surface wallet capabilities (channels, on-chain coins, LNURL, send UI, or a particular wallet's features).

Send and receive stay in the member's own wallet. When Lightning settles against the mint door, core banking updates that one rail balance. Which wallet the member used does not change what the credit union app displays.

### Attachment

The attachment point is the mint Lightning door (`ldk-lightning`), over BOLT11:

1. The core opens a receive or pay operation.
2. The Lightning desk takes a mint or melt quote under that id.
3. The member's wallet pays, or is paid, the invoice.
4. The desk issues or melts notes. The member never holds those notes.
5. Core banking credits or debits the rail balance the member app already shows.

Master catalog and build order: [`docs/plans/byow-inbound-integration.md`](../docs/plans/byow-inbound-integration.md). Kernel names live in `quay/src/future.rs`. Nothing below ships on [`credit-union.toml`](profiles/credit-union.toml), [`credit-union-mint.toml`](profiles/credit-union-mint.toml), or [`soc-crosswalk.toml`](profiles/soc-crosswalk.toml) until that row's sidecar exists.

### BYO wallets (`BYO_WALLETS`)

| Connector | Product | Attach at |
|-----------|---------|-----------|
| `zeus-ln` | [ZEUS Wallet](https://zeusln.com/) (AGPL-3.0-or-later) | Mint Lightning door, BOLT11 |
| `blixt-ln` | [Blixt Wallet](https://blixtwallet.github.io) (MIT) | Same BOLT11; separate allowlist toggle |
| `alby` | [Alby Hub](https://guides.getalby.com/user-guide/alby-hub) (Apache-2.0) | Same |
| `eclair-mobile` | [Eclair Mobile](https://github.com/ACINQ/eclair-mobile) (Apache-2.0; sunset) | BOLT11 / BIP21 only — no LNURL |
| `phoenix` | [Phoenix](https://phoenix.acinq.co) (Apache-2.0) | Same; `phoenixd` is not this connector |
| `breez-sdk` | [Breez Spark SDK](https://sdk-doc-spark.breez.technology) (MIT) | CU embeds non-custodial app — not Greenlight |
| `nwc-lightning` | [NWC / NIP-47](https://docs.nwc.dev) | Wallet not listed? — member-side pay only |
| `seedsigner` | [SeedSigner](https://seedsigner.com/) (MIT) | On-chain settlement + UTXO veto — not BOLT11 |
| `address-watch` | Public address / paper catch-all | Read-only watch — never seed or brain wallet |

`nwc-lightning` must not store `nostr+walletconnect://…` or `secret=` on the ledger. `loop-swap` and `boltz-swap` are **not** catalogued; intents always refuse them as unknown connectors.

### Protocol glue (`PROTOCOL_GLUE`)

| Connector | Role |
|-----------|------|
| `lnurl-gateway` | LUD-06 / LUD-16 locator in front of the same mint BOLT11 (`minSendable == maxSendable`, unique callback per operation). Not a wallet. |

### Settlement plugins (`SETTLEMENT_PLUGINS`)

| Connector | Role |
|-----------|------|
| `settlement-mint` | **Role** of existing `ldk-lightning` / `cdk-mint` — not a second mint binary |
| `settlement-galoy` | Reserved — self-host vs hosted Blink vs 2026 core TBD |
| `settlement-btcpay` | Greenfield store invoices, one per operation |
| `settlement-lnd` | CU-operated LND receive |
| `settlement-cln` | CU-operated Core Lightning receive |

Fixture-backed adapters and screening helpers for `settlement-btcpay`, `settlement-lnd`, and `settlement-cln` live in `mint/crates/inbound-settlement/` (not linked into default `quay-mintd`). `settlement-galoy` stays reserved until a credit union picks self-host vs hosted Blink vs the 2026 Rust core.

Source wallet ids (`zeus-ln`, …) stay separate from settlement ids. The member still pays one BOLT11 from the selected settlement plugin.

### Beachheads (`BEACHHEAD_CONNECTORS`)

| Connector | Alpha | Unit | Role |
|-----------|-------|------|------|
| `liquid-beachhead` | `liquid` | `lbtc` | Read-only door — must not credit `sat` |
| `ark-beachhead` | `ark` | `vtxo` | Read-only door — must not credit `sat` |

### Future vaults (`FUTURE_VAULTS`)

| Connector | Product |
|-----------|---------|
| `pqsb-vault` | [Espresso PQSB](https://github.com/EspressoSystems/pqsb) — see below |
| `psbt-multisig` | Sparrow / Specter treasury PSBT coordinators via `vault-gate` |

`zeus-ln` is **not** a replacement for `ldk-lightning`. ZEUS is one member wallet. `ldk-lightning` is the mint's own Lightning node.

### Out of scope

- Pointing a member wallet's Cashu settings at the enclosed mint, or handing it a desk service token
- Member-held mint notes
- Surfacing wallet capabilities in the credit union member app
- Freeform send, NWC/LNDHub attached to mint LDK, or mainnet mint
- Key custody in `quay/` or `website/`
- PAN storage or ACH file generation
- Altcoin / non-Bitcoin wallets (later lane, not specified here)

### Activation

1. Add `zeus-ln` (or another BYO Lightning wallet name) to a profile `connectors` list.
2. Ship a sidecar that coordinates invoices between the Lightning desk and the member wallet, and only talks through that allowlist.
3. Keep the Cashu API desk-only.
4. Let the core / digital-banking vendor show the rail balance in the existing member app. Do not embed the wallet.

**Lab sidecar today:** profile [`credit-union-mint-byow.toml`](profiles/credit-union-mint-byow.toml) lists `zeus-ln` for regtest/signet `mint-lab` scenarios. `mint-lab` records `mint.byow_inbound` evidence (`source`, mint quote id, BOLT11 payment hash) via a Service actor; the fake Lightning backend still pays the invoice. Shipped [`credit-union-mint.toml`](profiles/credit-union-mint.toml) and the other production profiles **do not** list `zeus-ln`.

Until a production sidecar ships on a deployed profile, operators should treat `zeus-ln` as unknown on shipped allowlists. The ecosystem directory may list ZEUS; a listing is not an allowlist entry.

## Future vaults

Reserve can sit in a one-time hash-based lock as well as in BitVault B-SSL or a miniscript descriptor. That lane is a **catalog**. Espresso PQSB is the first reserved vault name. It is not a member wallet, not a Lightning door, and not a mining-harbor submission path.

### Attachment

The attachment point is the mint on-chain vault lane, under the same treasury intents as BitVault:

1. Maker and Checker approve a `till_sweep` to `vault-pqsb` or a `vault_rebalance` from `pqsb-vault`.
2. The mint maps that named destination to the next unused public lock (a P2WSH scriptPubKey), never a raw address on the intent.
3. A spend, when activated, is found by a search sidecar in `mint/` and checked by `pqsb-gate`. Dual control stays on the Quay ledger. The sidecar is a Service actor.

| Connector | Product | Attach at |
|-----------|---------|-----------|
| `pqsb-vault` | [Espresso PQSB](https://github.com/EspressoSystems/pqsb) (MIT; unaudited research) | Named destination `vault-pqsb`, SegWit P2WSH pins only |

`pqsb-vault` is **not** a replacement for `bitvault-vault`. BitVault keeps `vault-reserve`. PQSB is a second vault with its own connector, because vault-gate allows one vault per connector. One-time locks are not a ranged descriptor: change must go to a fresh unused lock.

### Out of scope

- PQSB-legacy (bare script, miner side-channel, nonstandard relay)
- Member surface, `zeus-ln`, Cashu API, LDK channels
- Mining harbor as a submission path
- Mainnet mint, key custody in `quay/` or `website/`
- Vendoring Espresso's solver, plaintext `lock.json`, or the unlicensed explorer
- Claiming the locks are quantum-safe, or any SOC / PCI / NACHA attestation
- A B-SSL-style recovery path (PQSB has none)

### Activation

1. Add `pqsb-vault` to a profile `connectors` list, `vault-pqsb` to `destinations`, and `pqsb` to `alpha_features`.
2. Turn on the three mint locks in [`mint/README.md`](../mint/README.md): Cargo feature `alpha-pqsb`, `[alpha] pqsb = true`, and the profile feature.
3. Point the mint at a **public** lock index (scriptPubKeys only). Secrets stay in `mint/` on regtest.
4. Keep spends refused until a later activation. Do not list this name on shipped profiles until an independent script audit, encrypted lock files, and a recovery story an examiner can test — or until Espresso's Bunker Mode can sit in front of vault-gate.

Until then, shipped profiles refuse `pqsb-vault` as an unknown connector. A lab profile that lists it without `alpha_features = ["pqsb"]` is refused at intent create. The ecosystem directory may list Espresso PQSB; a listing is not an allowlist entry.

## Mempool overlay (future)

Desk treasury moves already land in the **node mempool**. Confirmed watchers still ignore that. The overlay in [`MEMPOOL.md`](MEMPOOL.md) is a **separate addition** from the enclosed mint: an enhanced mempool other intelligence tasks can attach to, plus a mint-desk explorer that is not general employee access.

| Surface | What it does with unconfirmed transactions |
|---------|--------------------------------------------|
| Upstream BLVM / Core-compatible RPC | `sendrawtransaction`, `testmempoolaccept`, `estimatesmartfee`, `getrawtransaction`, `getrawmempool` |
| `mint` `RpcChain` | Broadcasts a vault-gate or till spend into that mempool |
| `mint` `ChainSource::tx_presence` | Mint-internal node lookup for lab and gate code. Not the intelligence instance. |
| `ScriptWatcher`, auditor, vault balances | **Confirmed blocks only.** Mempool is never backing. |
| Anti-Fraud Circle `afc-node` | Polls `getrawmempool` / `getmempoolentry` when registered coins move |
| `quay/` | No mempool overlay connector on shipped profiles |

### Intelligence lane

`mempool-space` is the enhanced mempool: a private instance of [The Mempool Open Source Project](https://github.com/mempool/mempool) (AGPL-3.0-or-later). Intelligence tasks attach here. It is not a wallet, not a broadcast path, and not the mint desk explorer.

| Connector | Product | Attach at |
|-----------|---------|-----------|
| `mempool-space` | Self-hosted Mempool (intelligence) | Watch-only REST on loopback or a private network. No till, vault, or mining scripts. |
| `anti-fraud-circle` | [Anti-Fraud Circle](https://github.com/gilrobertsiii/anti-fraud-circle) | Consumes the intelligence mempool. Further tasks append to `INTELLIGENCE_TASKS`. |

Public `https://mempool.space` is **not** this connector. Querying it with watch-only addresses would send them off-premises.

A Maker/Checker pair can enroll intelligence connectors. Those intents cannot carry `sink_class` or `script_pointer`. Mint UTXO lookup stays on the mint-desk explorer.

### Mint desk explorer

`mint-explorer` is a **different** watch-only name for looking up evidence-log till, vault, and mining txids. It may only be listed on a profile that already has mint doors. Credit-union and SOC-crosswalk profiles refuse it at load. Only Compliance can decide the enrollment. Other employees do not share that access.

`mint` `ChainSource::tx_presence` stays inside `mint/`. It does not authorize the explorer sidecar.

### Out of scope

- Pointing till or vault scripts at the public mempool.space API
- Sharing mint-desk scripts through the intelligence mempool or Anti-Fraud Circle
- Counting unconfirmed value as mint backing or vault balance
- Broadcast, RBF, or freeform send through either explorer
- Replacing `RpcChain` / `ScriptWatcher` with Esplora
- Running Mempool or Anti-Fraud Circle inside `quay/`
- Key custody in `quay/` or `website/`
- PAN storage or ACH file generation
- [Mempool Wallet](https://mempool.space) as a member wallet (that would be a later `BYO_WALLETS` name)

### Activation

None of these names are on shipped profiles. See [`MEMPOOL.md`](MEMPOOL.md).

Until then, shipped profiles refuse them as unknown connectors. The ecosystem directory may list Mempool and Anti-Fraud Circle; a listing is not an allowlist entry.
