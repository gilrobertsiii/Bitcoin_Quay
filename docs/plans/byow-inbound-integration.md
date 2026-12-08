# BYOW inbound integration

Control design only. This document is not an adapter, not an allowlist change, and not a certification. Shipped profiles do not list the connector names below until a sidecar exists. An ecosystem directory listing is not authorization.

Research pass: one shared inbound contract, a Plaid-shaped wallet catalog, selectable settlement destinations, and screening options. Lightning hop policy is **undecided**. No wallet-specific code is specified here.

Related kernel docs: [`QUAY.md`](../../QUAY.md), [`quay/CONNECTORS.md`](../../quay/CONNECTORS.md), [`mint/README.md`](../../mint/README.md). `zeus-ln` is already reserved in [`quay/src/future.rs`](../../quay/src/future.rs) as the first `BYO_WALLETS` name. This plan names further Lightning wallets the same way.

## Boundary

Member funds stay in the member's wallet until the member pays **into** an institution-controlled settlement wallet. OFAC/AML attach at that inbound crossing, not while value sits in BYOW.

Quay is the control plane: dual control, append-only evidence, a named connector on the profile allowlist, hard refusals of custody and freeform send. Quay does not hold keys, invoices' private material, or member balances. A credit union turns a wallet **on** by listing its connector id. It turns a wallet **off** by leaving that id off the allowlist. Settlement still works for every other allowed wallet.

```mermaid
flowchart LR
  memberWallet[Member BYOW]
  payRail[BOLT11 pay rail]
  settlement[Selectable settlement]
  screen[Inbound screen]
  books[CU core books]
  quay[Quay intent and evidence]
  memberWallet --> payRail --> settlement --> screen --> books
  screen --> quay
```

Two choices stay open:

- **Settlement destination** is a plugin (`settlement-mint`, `settlement-galoy`, or `settlement-btcpay`). Wallet research does not assume one.
- **Lightning screening** is not equivalent to UTXO veto. Options are listed. No winner.

### Non-goals

- Key custody in `quay/` or `website/`. Keys exist only in `mint/`, and only on regtest or signet. Mint refuses mainnet.
- Freeform send, PAN storage, ACH file generation, member-held mint notes.
- NWC, LNDHub, or WebLN attached to mint `ldk-lightning`.
- Wallet UI, channels, LNURL, or send controls in the credit union member app. That app shows only the core rail balance.
- Pointing a member Cashu setting at the enclosed mint, or handing members a desk token.
- Treating an ecosystem card as a profile allowlist entry.
- Claiming SOC, PCI, NACHA, or NCUA certification.

## Common inbound contract

Keep a requirement only when more than one catalog wallet can satisfy it without a private API or a vendor contract.

**What is common**

1. The institution publishes a **BOLT11 invoice** with an amount, bound to one core operation id.
2. The member pays that invoice from a self-custodial wallet they already hold (scan, paste, or a member-side control channel that may pay **only** that invoice).
3. Settlement reports a stable public reference: payment hash, mint quote id, and/or core operation id. Credit-union profiles already require `vendor_decision_id` on integration intents.
4. Optional Lightning metadata (last-hop pubkey) may be stored as evidence. It is **not** member identity.
5. A settlement plugin id names **where** the invoice was issued (`settlement-mint`, `settlement-galoy`, or `settlement-btcpay`). It is not a member wallet.
6. Screening runs **before** core credits the member rail.

**What is not common (do not require on the mint door)**

- LNURL-pay / Lightning Address: Zeus, Blixt, Alby, Phoenix, Breez SDK yes; Eclair Mobile no.
- BIP21 / on-chain URI: mixed completeness. Mint Lightning door should still hand a raw BOLT11.
- BOLT12 offers: partial, backend-split, or undocumented on the mint door. Do not use for first inbound.
- NWC: Zeus and Alby Hub yes; Blixt, Eclair Mobile, and Phoenix mobile no. NWC is the unlisted-wallet toggle, not the shared rail.
- Remote node RPC (LND macaroon, CLN REST, Eclair server HTTP): operator tools, not BYOW inbound.

Wallet-specific code is only **how a member reaches this contract**. The sidecar that already coordinates mint quotes under a core operation id does not need a Zeus SDK to accept a Zeus pay.

## Catalog (Plaid-shaped)

Supported wallets are first-class, individually toggleable connectors. Default **off** (not on shipped profiles). NWC is labeled **Wallet not listed?** It is also toggleable. It is not a silent fallback that swallows a listed card.

A supported wallet that also speaks NWC still gets its own card. Identity is the **node that pays**, not the UI.

Source connectors (member wallets) stay separate from settlement connectors so they can be mixed.

### Source wallets (BYOW)

**`zeus-ln` — ZEUS Wallet (first reserved)**

Self-custodial Android and iOS. AGPL-3.0-or-later. Embedded LND or LDK, or remote LND / CLN / LNC. Pays BOLT11, LNURL-pay, Lightning Address, BIP21. NWC service and NWC client both exist; inbound Quay does not require NWC. Do not treat LNDHub, Cashu, or NWC-client-to-Alby-Hub as the `zeus-ln` custody story. Already reserved in `BYO_WALLETS`. Docs: [zeusln.com](https://zeusln.com), [docs.zeusln.com](https://docs.zeusln.com/), [github.com/ZeusLN/zeus](https://github.com/ZeusLN/zeus).

**`blixt-ln` — Blixt Wallet**

Self-custodial Android (and iOS TestFlight). MIT. Embedded LND and Neutrino only. Pays BOLT11 and LNURL-pay. No NWC. No remote-node control (Blixt FAQ points those users at Zeus). Same mint invoice as Zeus; do not merge connectors. Docs: [blixtwallet.github.io](https://blixtwallet.github.io), [github.com/hsjoberg/blixt-wallet](https://github.com/hsjoberg/blixt-wallet).

**`alby` — Alby Hub**

Self-custodial Hub (embedded LDK, optional remote LND / CLN / Phoenixd). Apache-2.0. Browser extension and Alby Go are **clients**, not nodes. Alby Account / sunset shared wallet / Hub sub-wallets are **not** BYOW. Pays BOLT11 from Hub, Go, or extension. Strong NWC service. Do not grant `get_balance` or `make_invoice` to any CU process. Docs: [guides.getalby.com](https://guides.getalby.com/user-guide/alby-hub), [github.com/getAlby/hub](https://github.com/getAlby/hub).

**`eclair-mobile` — Eclair Mobile (ACINQ)**

Self-custodial Android Eclair node. Apache-2.0. Pays BOLT11 and BIP21. No LNURL, no NWC, no trampoline. **End-of-life** (repo archived 2025-02-12). Catalog as a sunset row, not a growth wallet. Do not collapse into Phoenix or Eclair server. Docs: [github.com/ACINQ/eclair-mobile](https://github.com/ACINQ/eclair-mobile).

**`phoenix` — Phoenix (member app)**

Self-custodial lightning-kmp on Android and iOS. Apache-2.0 source; no public remote API on the phone. Pays BOLT11, LNURL-pay, BIP21, BOLT12. Always trampolines through ACINQ. **phoenixd** is a server HTTP daemon (Basic auth, pay endpoints). Treat phoenixd as settlement-adjacent, not this BYOW name. Do not attach phoenixd HTTP to mint LDK. Docs: [phoenix.acinq.co](https://phoenix.acinq.co), [github.com/ACINQ/phoenix](https://github.com/ACINQ/phoenix), [phoenixd](https://phoenix.acinq.co/server).

**`breez-sdk` — Breez SDK (institutional package)**

Integrator library for a **CU-controlled member app**, not “any Breez user.” Current live product is **Spark** (MIT, [spark-sdk](https://github.com/breez/spark-sdk)). Greenlight is deprecated. Liquid/Nodeless is a sidechain path, out of the mixable Bitcoin inbound contract. No NWC in the SDK APIs. Keys stay in the member app (or an external signer), never in Quay. Do not run Spark server-mode with seeds on CU infra. Docs: [sdk-doc.breez.technology](https://sdk-doc.breez.technology), [sdk-doc-spark.breez.technology](https://sdk-doc-spark.breez.technology).

**`nwc-lightning` — Wallet not listed?**

NIP-47 protocol, not a wallet. Public domain spec. Any NWC-speaking wallet that is **not** a supported card pays the same BOLT11. Toggle on the allowlist; never auto-detect. Connection string `nostr+walletconnect://…&secret=…` is a spend capability (`pay_invoice`, optional budget, expiry, isolated sub-wallet). Relays see metadata. Preferred design: member (or member device) pays; CU software does not hold the secret. Docs: [docs.nwc.dev](https://docs.nwc.dev), [NIP-47](https://nips.nostr.com/47), [awesome-nwc](https://github.com/getAlby/awesome-nwc).

### Settlement destinations (independent of source wallet)

**`settlement-mint`**

This repository's enclosed mint. Connector doors already named: `ldk-lightning` (BOLT11), `cdk-mint` (desk Cashu), `bdk-onchain` (treasury only). Members never hold notes. One quote per core operation id. `zeus-ln` is **not** a replacement for `ldk-lightning`. Proposed `settlement-mint` names the **inbound settlement role**, not a new binary.

**`settlement-galoy`**

Keep three Galoy meanings apart:

- Self-hosted historical Galoy / Blink Core: GraphQL + **LND**, MIT, repo archived 2025-10-21 (`GaloyMoney/blink`). Custodial at the platform layer: institution-operated hot wallet.
- Hosted Blink (`blink.sv`): third-party custodian. Same-shaped GraphQL if the instance is Blink Core. Counterparty change, not only a node implementation change.
- Galoy 2026 (`galoy.io`): Rust core banking, custody-independent, ISO 27001 claimed by the vendor. **No documented BOLT11 receive** in public docs reviewed for this pass. `docs.galoy.io` did not resolve.

**`settlement-btcpay`**

[BTCPay Server](https://docs.btcpayserver.org/FAQ/General/#what-is-btcpay-server) is a self-hosted MIT invoicing processor ([github.com/btcpayserver/btcpayserver](https://github.com/btcpayserver/btcpayserver), [LICENSE](https://github.com/btcpayserver/btcpayserver/blob/master/LICENSE)). It is **not** a member wallet and **not** Cashu. Use **Greenfield store invoices** (`POST /api/v1/stores/{storeId}/invoices`, `Authorization: token API_KEY`), not raw Lightning-node invoices and not the legacy BitPay API.

Receive targets on a store invoice: `BTC-LN` (BOLT11), `BTC-CHAIN` (xpub-derived address), `BTC-LNURL` (optional; not the mixable contract). Mixable inbound: Standard invoice, `checkout.paymentMethods: ["BTC-LN"]`, `metadata.orderId` = core operation id. `orderId` is **indexed, not unique** — sidecar policy is one invoice per operation. Join: `invoice.id` (unique), LN `payments[].id` = payment hash, on-chain `payments[].id` = **received outpoint** (watched coin, not paying vin). Webhooks: `InvoiceProcessing` / `InvoiceSettled` / `InvoicePaymentSettled` with HMAC `BTCPay-Sig`. `vendor_decision_id` stays on `sanctions-vendor`, never a BTCPay id.

Lightning backends (Docker `BTCPAYGEN_LIGHTNING`): `clightning`, `lnd`, `phoenixd` ([Docker lightning](https://docs.btcpayserver.org/Docker/lightning/)). Setup docs still mention Eclair. On-chain keys: xpub watch-only. LN keys: hot on the BTCPay/LN host, never in `quay/`. Third-party host: xpub only; do not share the host's internal LN for CU production ([Third-party hosting](https://docs.btcpayserver.org/Deployment/ThirdPartyHosting/)). Custodial LN plugins (Blink, Strike) are not this destination. Boltz plugin is LN→L-BTC atomic swaps, not mixable Bitcoin inbound.

Greenfield does not publish paying vins or last-hop pubkeys. The CU node + NBXplorer already see the paying transaction internally; the sidecar loads vins from that node for UTXO veto. This section names the destination; it is not an adapter.

Preserve optionality: mint-only, Galoy-only, BTCPay-only, or selectable behind the same BOLT11 contract. Do not require LNURL, BOLT12, Stablesats, or on-chain on the mixable inbound path until every selected destination can offer them the same way.

## Settlement mix

Member-visible contract stays identical when the CU swaps destinations:

1. Core opens a receive operation (member identity stays in core).
2. Sidecar asks the selected settlement connector for a BOLT11 of that amount.
3. Member app still shows only the rail balance.
4. Member pays from whatever source connector is enrolled.
5. Sidecar waits until paid (mint: quote paid/issued; Galoy: invoice paid / `paymentHash` webhook; BTCPay: store `InvoiceSettled` / LN `paymentHash`).
6. Screening gate (below).
7. Core credits the rail. Mint path: Lightning desk issues notes to **itself**. Galoy path: institution-controlled Galoy/Blink wallet. BTCPay path: store wallet (xpub on-chain and/or LN hot wallet on the BTCPay host). Members never receive Cashu.

Join keys:

- Mint: core operation id, CDK quote id, BOLT11 payment hash (hash lives in the invoice; enclosure primary join is quote + operation).
- Galoy: `externalId` (best place to put the operation id — uniqueness **not fully specified** in public docs), `paymentHash`, `Transaction.id` (pending vs confirmed ids differ on-chain).
- BTCPay: `metadata.orderId` (operation id; indexed, **not unique** — one invoice per op), store `invoice.id`, LN `payments[].id` (payment hash), on-chain `payments[].id` (received outpoint). Paying vins are not in Greenfield; load them from the CU node.

## Screening

Screening is a **gate before core credit**. Quay records `sanctions-vendor` intents and `vendor_decision_id`. The crate does not call vendor HTTP, Lightning, or explorers.

### On-chain UTXO veto (specified)

Lightning inbound has **no paying UTXO**. Do not treat hop policy as a substitute.

When the member pays **on-chain** into settlement:

1. Sidecar sees a candidate receive (mint `bdk-onchain` confirmed watch, Galoy `pendingIncoming` / confirmed `transactionHash`, or BTCPay `InvoicePaymentSettled` / `InvoiceSettled` on `BTC-CHAIN`).
2. Sidecar loads the **paying transaction** from the CU's own node (or mint-desk explorer after enrollment).
3. Sidecar extracts **input outpoints** (`txid:vout` of coins spent into the CU address). The watched credit output is not the paying coin.
4. Sidecar calls the enrolled **`sanctions-vendor`** out of band with those outpoints.
5. A hit or a missing required vendor id is refuse or hold. A clear decision records `vendor_decision_id`. Core credits only after that.

`mempool-space` is intelligence overlay and **must not see till, vault, or mining scripts**. Public mempool.space is not this connector.

**Missing today.** `ScriptWatcher` stores the **received** outpoint, not paying vins. Enclosure `Credit.reference` is a quote id. Galoy public GraphQL names address then `transactionHash`+`vout`, not paying inputs. BTCPay Greenfield names the received outpoint the same way; NBXplorer has the paying tx internally but does not expose vins on the invoice payment model. Mint on-chain quotes are **treasury-only**, not member BYOW. There is no inbound screening sidecar.

### Lightning options (undecided, no winner)

None of these is equivalent to UTXO veto. Catalog wallets do not share a payee-visible member pubkey.

**Paying-node pubkey allowlist.** Settlement sees the origin pubkey only if the member node is a **direct channel peer**. Almost all catalog pays are onion-routed. Phoenix never presents the member node as last hop. False negative: honest members with no mint channel. False positive: allowlisting an LSP pubkey.

**Last-hop / channel-peer policy.** This is the field Lightning actually exposes (BOLT 4 previous hop). Zeus last hop may be Olympus (`031b301307574bbe9b9ac7b79cbe1700e31e544513eae0b5d7497483083f99e581`). Phoenix last hop is ACINQ (`03864ef025fde8fb587d989186ce6a4a186895ee44a926bfc370e2c366597a3f8f`). Eclair Autoconnect uses endurance (`03933884aaf1d6b108397e5efe5c86bcf2d8ca8d2f700eda99db9214fc2712b134`). Last-hop = ACINQ is **not** proof of Phoenix. Last-hop = Olympus is not proof of Zeus.

**LSP / trampoline pubkey policy.** Allowlists or denylists **service** nodes. Allowlisting them admits every customer of that LSP. Denylisting them blocks whole wallet brands. Alby default LSPS2 pubkey and Breez Spark SSP identity are **unknown**.

**Invoice-bound amount.** Already on mint quotes (one quote per operation, amount match). No identity. Galoy invoices also carry amount and `paymentHash`. BTCPay store invoices carry amount and LN `paymentHash` the same way. BTCPay Greenfield store payments do **not** include last-hop pubkey (`LightningLikePaymentData` is hash + preimage).

**`threshold_release`.** Shipped on credit-union-mint at 5_000_000 sat. Compliance-only. Amount hold, not identity. **Velocity (rolling window) is not in mint.** Splitting under the threshold bypasses a single-op hold.

A later implementation pass may keep hop fields as evidence-only and require UTXO veto only on on-chain inbound. That choice is out of scope here.

## Build order (later implementation)

Do not start seven wallet adapters before the contract exists.

1. **Write the contract and reserve names.** Append catalog ids to `BYO_WALLETS` / future connector lists in `quay/src/future.rs` and document them in `CONNECTORS.md`. Do **not** add them to shipped profile `connectors` until a sidecar exists (same pattern as `zeus-ln` today). Keep settlement names (`settlement-mint`, `settlement-galoy`, `settlement-btcpay`) separate from `ldk-lightning` and from BYOW source ids.
2. **Reference path: mint BOLT11 + `zeus-ln`.** Research shows this is the thinnest lane: Zeus (and Blixt, Alby Hub, Eclair Mobile, Phoenix) already pay a standard invoice with no vendor permission. The sidecar coordinates core operation id → mint quote → BOLT11 display. No Zeus SDK, no NWC secret in Quay. NWC is **not** the first adapter: it is extra attack surface and missing on several supported wallets.
3. **Other supported wallets as thin differences.** Same invoice. Separate allowlist toggles. Eclair Mobile: BOLT11 only, sunset. Phoenix: same invoice, trampoline identity in evidence. Breez SDK: only if the CU ships an embedded non-custodial app; pin Spark, do not start Greenlight.
4. **`nwc-lightning` as Wallet not listed?** Member-side `pay_invoice` of the mint invoice only. Never attach NWC to mint LDK. Never silent-fallback a listed card onto NWC.
5. **Settlement plugins.** `settlement-mint` is the lab default (already `ldk-lightning`). `settlement-galoy` only after the CU picks self-host vs hosted Blink vs (later) Galoy Rust core, and after `externalId` uniqueness is confirmed. `settlement-btcpay` only after a CU-operated (or xpub-only vendor-hosted) instance exists; use Greenfield store invoices, not Blink/Strike plugins and not internal LN on a third-party host.
6. **Screening sidecar.** On-chain: name paying vins, call `sanctions-vendor`, then credit. Lightning: record last hop if the mint door can surface it (enclosure does not today); do not ship a pubkey whitelist as OFAC.

## Later ecosystem checklist

Website cards are **out of scope for this research pass**. If a later pass adds rows to [`website/lib/ecosystem-listings.ts`](../../website/lib/ecosystem-listings.ts), use these ids and docs. A listing still does not authorize a connector.

- `zeus-ln` — already listed — [zeusln.com](https://zeusln.com) — [docs.zeusln.com](https://docs.zeusln.com/) — [github.com/ZeusLN/zeus](https://github.com/ZeusLN/zeus) — AGPL-3.0-or-later
- `blixt-ln` — [blixtwallet.github.io](https://blixtwallet.github.io) — [github.com/hsjoberg/blixt-wallet](https://github.com/hsjoberg/blixt-wallet) — MIT
- `alby` — [guides.getalby.com/user-guide/alby-hub](https://guides.getalby.com/user-guide/alby-hub) — [github.com/getAlby/hub](https://github.com/getAlby/hub) — Apache-2.0
- `eclair-mobile` — [github.com/ACINQ/eclair-mobile](https://github.com/ACINQ/eclair-mobile) — Apache-2.0 — note EOL
- `phoenix` — [phoenix.acinq.co](https://phoenix.acinq.co) — [github.com/ACINQ/phoenix](https://github.com/ACINQ/phoenix) — Apache-2.0 — phoenixd is not this card
- `breez-sdk` — [sdk-doc-spark.breez.technology](https://sdk-doc-spark.breez.technology) — [github.com/breez/spark-sdk](https://github.com/breez/spark-sdk) — MIT — Spark, not Greenlight
- `nwc-lightning` — [docs.nwc.dev](https://docs.nwc.dev) — [nips.nostr.com/47](https://nips.nostr.com/47) — Wallet not listed?
- `settlement-mint` — [`mint/README.md`](../../mint/README.md) — this repo — MIT enclosure, CDK third-party
- `settlement-galoy` — [galoy.io](https://galoy.io) — [dev.blink.sv](https://dev.blink.sv) — [github.com/GaloyMoney](https://github.com/GaloyMoney) — distinguish self-host, hosted Blink, and 2026 Rust core
- `settlement-btcpay` — [docs.btcpayserver.org](https://docs.btcpayserver.org/FAQ/General/) — [github.com/btcpayserver/btcpayserver](https://github.com/btcpayserver/btcpayserver) — MIT — Greenfield store invoices; not BYOW; not Cashu

## Unknowns (do not guess)

- Alby Hub default LSPS2 JIT LSP pubkey.
- Breez Spark SSP / invoice pubkey; Spark BOLT12 **pay** completeness.
- Whether mint LDK / enclosure can surface previous-hop pubkey on a paid invoice (`Credit.reference` is quote id today).
- Galoy `externalId` uniqueness; whether a self-hosted admin API names paying input UTXOs (public GraphQL does not).
- Whether Galoy 2026 Rust core will expose BOLT11 receive for an institution wallet.
- Velocity window design (not in tree).
- CU policy on Alby-operated hosted Hub.
- Whether a future Greenfield revision publishes paying `vin` outpoints on `BTC-CHAIN` payments (today: received outpoint only).
- Whether any BTCPay Lightning backend exposes previous-hop pubkey on a **store** payment (today: hash + preimage only).
- CU policy on a named third-party BTCPay host (xpub-only vs forbidden).

## What a later sidecar may do (not this pass)

Allowlist a BYOW name on a lab profile. Pass a settlement BOLT11 (under a core operation id) to a display the member already uses. Wait for the selected destination (`ldk-lightning`, later Galoy or BTCPay Greenfield `InvoiceSettled`). Record payment hash and optional last hop. Call `sanctions-vendor` for on-chain vins before rail credit. Do not construct the member pay inside Quay.
