# BYOW inbound integration

Control design only. This document is not an adapter, not an allowlist change, and not a certification. Shipped profiles do not list the connector names below until a sidecar exists. An ecosystem directory listing is not authorization.

Research pass: one shared inbound contract, a Plaid-shaped wallet catalog, selectable settlement destinations, and screening options. Lightning hop policy for **member pays** is **undecided**. Channel-open screening on a CU-operated node is a **different gate**. No wallet-specific code is specified here.

A second research pass added CU Lightning gateways, optional LNURL, BTCPay, PSBT coordinators, Liquid/Ark beachheads, and read-only address catch-alls. The BOLT11 inbound contract is unchanged.

Related kernel docs: [`QUAY.md`](../../QUAY.md), [`quay/CONNECTORS.md`](../../quay/CONNECTORS.md), [`mint/README.md`](../../mint/README.md). `zeus-ln` is already reserved in [`quay/src/future.rs`](../../quay/src/future.rs) as the first `BYO_WALLETS` name. This plan names further Lightning wallets the same way.

## Boundary

Member funds stay in the member's wallet until the member pays **into** an institution-controlled settlement wallet. OFAC/AML attach at that inbound crossing, not while value sits in BYOW.

Quay is the control plane: dual control, append-only evidence, a named connector on the profile allowlist, hard refusals of custody and freeform send. Quay does not hold keys, invoices' private material, or member balances. A credit union turns a wallet **on** by listing its connector id. It turns a wallet **off** by leaving that id off the allowlist. Settlement still works for every other allowed wallet.

Enclosed mint Lightning (`ldk-lightning`) is the **default** member inbound path because a paid mint quote can issue desk eCash immediately under a core operation id. A CU may **also** run its own LND node, CLN node, BTCPay instance, or Galoy wallet. Those are extra settlement plugins or gateways, not replacements for member BYOW.

```mermaid
flowchart LR
  memberWallet[Member BYOW]
  payRail[BOLT11 or on-chain]
  settlement[Selectable settlement]
  screen[Inbound screen]
  books[CU core books]
  quay[Quay intent and evidence]
  memberWallet --> payRail --> settlement --> screen --> books
  screen --> quay
```

Choices that stay open:

- **Settlement destination** is a plugin (`settlement-mint`, `settlement-galoy`, `settlement-btcpay`, `settlement-lnd`, `settlement-cln`). Wallet research does not assume one.
- **Lightning hop policy for member pays** is not equivalent to UTXO veto. Options are listed. No winner.
- **CU Lightning node** vs **mint LDK**: both allowed. Mint remains the eCash issuer. A CU node may be a public peer of the mint, an invoice issuer, or both.

### Non-goals

- Key custody in `quay/` or `website/`. Keys exist only in `mint/`, and only on regtest or signet. Mint refuses mainnet. Production CU LND/CLN/BTCPay keys live on CU infra, not in this crate.
- Freeform send, PAN storage, ACH file generation, member-held mint notes.
- NWC, LNDHub, or WebLN attached to mint `ldk-lightning` or to a CU node’s spend path.
- Wallet UI, channels, LNURL, or send controls in the credit union member app. That app shows only the core rail balance.
- Pointing a member Cashu setting at the enclosed mint, or handing members a desk token.
- Treating an ecosystem card as a profile allowlist entry.
- Claiming SOC, PCI, NACHA, or NCUA certification.
- Mixing Liquid L-BTC or Ark VTXOs into the `sat` unit, or claiming they are Bitcoin L1.
- Reconstructing paper/brain-wallet keys from dice, WIF, or passphrases.

## What is similar across the documentations

Keep a requirement only when more than one catalog item can satisfy it without a private API or a vendor contract.

Every enrolled name, old or new, shares this shape:

1. A kebab-case connector on the profile allowlist, **default off**.
2. Dual-controlled `integration` intents and a `vendor_decision_id` (credit-union profiles already require that id).
3. The institution publishes a **receive target**; the member (or a CU operator, for treasury) pays it. Quay never constructs the pay.
4. A stable join key maps the pay to a core operation id: BOLT11 payment hash, mint quote id, BTCPay store `invoice.id` + `metadata.orderId`, on-chain received outpoint, or a PSBT that already matches an approved intent.
5. Keys stay outside `quay/` (member device, hardware signer, mint lab, or CU-hosted node).
6. Screening is a **gate before core credit** (or before a channel is usable). The quay crate does not call vendor, Lightning, or explorer HTTP.

What differs is **which catalog** the name belongs to. Do not collapse them:

- **Source wallets (BYOW)** — member-held Lightning apps (`zeus-ln`, …).
- **Protocol glue** — how an unlisted or LNURL wallet fetches the same invoice (`nwc-lightning`, `lnurl-gateway`).
- **Settlement plugins** — who issues the invoice (`settlement-mint`, Galoy, BTCPay, CU LND/CLN).
- **Treasury coordinators** — watch-only + PSBT (`psbt-multisig` / Sparrow / Specter).
- **Read-only beachheads** — later mint doors that must not mix into `sat` (`liquid-beachhead`, `ark-beachhead`).
- **Read-only catch-alls** — watch an address without enrolling a brand (`seedsigner`, `address-watch`).

## Common inbound contract

**What is common (mixable member inbound)**

1. The institution publishes a **BOLT11 invoice** with an amount, bound to one core operation id.
2. The member pays that invoice from a self-custodial wallet they already hold (scan, paste, LNURL callback that returns **that** invoice, or a member-side NWC connection that may pay **only** that invoice).
3. Settlement reports a stable public reference: payment hash, mint quote id, BTCPay invoice id, and/or core operation id.
4. Optional Lightning metadata (last-hop pubkey) may be stored as evidence. It is **not** member identity.
5. A settlement plugin id names **where** the invoice was issued. It is not a member wallet.
6. Screening runs **before** core credits the member rail.

**On-chain member inbound** (optional, not the Lightning default): institution publishes an address or BIP21; member pays; sidecar names **paying input outpoints**; `sanctions-vendor` veto before credit. SeedSigner and paper/address-only wallets use this path. Mint on-chain quotes today are **treasury-only**.

**What is not common (do not require on the mint door)**

- LNURL-pay / Lightning Address: Zeus, Blixt, Alby, Phoenix, Breez SDK yes; Eclair Mobile no. Optional `lnurl-gateway` in front of the same BOLT11.
- BIP21 / on-chain URI: mixed completeness on Lightning wallets. Mint Lightning door should still hand a raw BOLT11.
- BOLT12 offers: partial, backend-split, or undocumented on the mint door. Do not use for first inbound.
- NWC: Zeus and Alby Hub yes; Blixt, Eclair Mobile, Phoenix mobile, SeedSigner no. NWC is the unlisted-wallet toggle, not the shared rail.
- Remote node RPC (LND macaroon, CLN REST, Eclair server HTTP, Specter `v1alpha`): operator tools, not BYOW inbound.

Wallet-specific code is only **how a member reaches this contract**. The sidecar that already coordinates mint quotes under a core operation id does not need a Zeus SDK to accept a Zeus pay.

## Catalog (Plaid-shaped)

Supported wallets are first-class, individually toggleable connectors. Default **off** (not on shipped profiles). NWC is labeled **Wallet not listed?** It is also toggleable. It is not a silent fallback that swallows a listed card. `address-watch` is the **on-chain** catch-all for a non-allowlisted wallet or a bare address. Do not map unknown Lightning pays onto NWC.

A supported wallet that also speaks NWC still gets its own card. Identity is the **node that pays**, not the UI.

Source connectors stay separate from settlement connectors so they can be mixed.

### Source wallets (BYOW)

**`zeus-ln` — ZEUS Wallet (first reserved)**

Self-custodial Android and iOS. AGPL-3.0-or-later. Embedded LND or LDK, or remote LND / CLN / LNC. Pays BOLT11, LNURL-pay, Lightning Address, BIP21. NWC service and NWC client both exist; inbound Quay does not require NWC. Do not treat LNDHub, Cashu, or NWC-client-to-Alby-Hub as the `zeus-ln` custody story. Already reserved in `BYO_WALLETS`. Zeus talking to a **member’s** node is this card. Zeus talking to a **CU** node is refused. Docs: [zeusln.com](https://zeusln.com), [docs.zeusln.com](https://docs.zeusln.com/), [github.com/ZeusLN/zeus](https://github.com/ZeusLN/zeus).

**`blixt-ln` — Blixt Wallet**

Self-custodial Android (and iOS TestFlight). MIT. Embedded LND and Neutrino only. Pays BOLT11 and LNURL-pay. No NWC. No remote-node control (Blixt FAQ points those users at Zeus). Same mint invoice as Zeus; do not merge connectors. Docs: [blixtwallet.github.io](https://blixtwallet.github.io), [github.com/hsjoberg/blixt-wallet](https://github.com/hsjoberg/blixt-wallet).

**`alby` — Alby Hub**

Self-custodial Hub (embedded LDK, optional remote LND / CLN / Phoenixd). Apache-2.0. Browser extension and Alby Go are **clients**, not nodes. Alby Account / sunset shared wallet / Hub sub-wallets are **not** BYOW. Pays BOLT11 from Hub, Go, or extension. Strong NWC service. Do not grant `get_balance` or `make_invoice` to any CU process. Docs: [guides.getalby.com](https://guides.getalby.com/user-guide/alby-hub), [github.com/getAlby/hub](https://github.com/getAlby/hub).

**`eclair-mobile` — Eclair Mobile (ACINQ)**

Self-custodial Android Eclair node. Apache-2.0. Pays BOLT11 and BIP21. No LNURL, no NWC, no trampoline. **End-of-life** (repo archived 2025-02-12). Catalog as a sunset row, not a growth wallet. Do not collapse into Phoenix or Eclair server. Docs: [github.com/ACINQ/eclair-mobile](https://github.com/ACINQ/eclair-mobile).

**`phoenix` — Phoenix (member app)**

Self-custodial lightning-kmp on Android and iOS. Apache-2.0 source; no public remote API on the phone. Pays BOLT11, LNURL-pay, BIP21, BOLT12. Always trampolines through ACINQ. **phoenixd** is a server HTTP daemon (Basic auth, pay endpoints). Treat phoenixd as settlement-adjacent, not this BYOW name. Do not attach phoenixd HTTP to mint LDK. Docs: [phoenix.acinq.co](https://phoenix.acinq.co), [github.com/ACINQ/phoenix](https://github.com/ACINQ/phoenix), [phoenixd](https://phoenix.acinq.co/server).

**`breez-sdk` — Breez SDK (institutional package)**

Integrator library for a **CU-controlled member app**, not “any Breez user.” Current live product is **Spark** (MIT, [spark-sdk](https://github.com/breez/spark-sdk)). Greenlight is deprecated. Liquid/Nodeless is a sidechain path, out of the mixable Bitcoin inbound contract (see `liquid-beachhead`). No NWC in the SDK APIs. Keys stay in the member app (or an external signer), never in Quay. Do not run Spark server-mode with seeds on CU infra. Docs: [sdk-doc.breez.technology](https://sdk-doc.breez.technology), [sdk-doc-spark.breez.technology](https://sdk-doc-spark.breez.technology).

**`nwc-lightning` — Wallet not listed? (Lightning)**

NIP-47 protocol, not a wallet. Public domain spec. Any NWC-speaking wallet that is **not** a supported card pays the same BOLT11. Toggle on the allowlist; never auto-detect. Connection string `nostr+walletconnect://…&secret=…` is a spend capability (`pay_invoice`, optional budget, expiry, isolated sub-wallet). Relays see metadata. Preferred design: member (or member device) pays; CU software does not hold the secret. Docs: [docs.nwc.dev](https://docs.nwc.dev), [NIP-47](https://nips.nostr.com/47), [awesome-nwc](https://github.com/getAlby/awesome-nwc).

**`seedsigner` — SeedSigner (airgapped, on-chain)**

MIT, stateless Pi Zero signer. Dice or camera entropy → BIP39 in RAM; power-off wipes. PSBT QR only. No Lightning, no NWC. Member coordinator (often Sparrow on **their** machine) watches an xpub and builds a PSBT to the CU settlement address; SeedSigner signs offline. Inbound is **on-chain** → UTXO veto. Quay must not store seeds, WIF, dice, or SeedQR. Do not attribute a BOLT11 pay to this connector. Docs: [seedsigner.com](https://seedsigner.com/), [github.com/SeedSigner/seedsigner](https://github.com/SeedSigner/seedsigner).

**`address-watch` — paper / public-address / non-allowlisted on-chain**

Catch-all **read-only** source for a member who pays the CU on-chain from a paper wallet, a dice-rolled address, or a wallet brand that is not listed. CU stores only a **public address or public descriptor**. Never ingest WIF, seed, or brain-wallet passphrases. **Brain wallets are not recommended** (documented offline guessing; do not generate or reconstruct them). Unknown Lightning pays do **not** use this id and do **not** silent-map to `nwc-lightning`.

### Protocol glue (optional, in front of the same BOLT11)

**`lnurl-gateway` — LNURL-pay / Lightning Address**

Protocol sidecar, not a wallet and not a mint-door method. Specs: [LUD-06](https://github.com/lnurl/luds/blob/luds/06.md), [LUD-16](https://github.com/lnurl/luds/blob/luds/16.md). Institution publishes an LNURL; the wallet GETs a callback; the callback returns a **unique amount-specified BOLT11** bound to one core operation id (nonce in the callback URL). Static LNURL without unique invoices is unsafe. For CU inbound matching mint quotes, set `minSendable == maxSendable`.

May sit in front of enclosed mint, CU LND/CLN (HTTP plugin; **LND has no native LNURL**), BTCPay (store LNURL-pay + LUD-21 verify), or Alby (callback host is a third party). Eclair Mobile cannot pay LNURL; those members keep scanning raw BOLT11.

Not inbound:

- **LUD-03 withdraw** — CU pays the member. Dual control on a named destination if ever used.
- **LUD-04 auth** — identity linking. Do not store `linkingKey` or LUD-18 email; Quay refuses `member_data`.

### Settlement destinations (independent of source wallet)

**`settlement-mint` — Enclosed mint (default Lightning inbound)**

This repository's enclosed mint. Connector doors already named: `ldk-lightning` (BOLT11), `cdk-mint` (desk Cashu), `bdk-onchain` (treasury only). Members never hold notes. One quote per core operation id. Immediate eCash at the Lightning desk is why mint is the bulk of member Lightning. `zeus-ln` is **not** a replacement for `ldk-lightning`. Proposed `settlement-mint` names the **inbound settlement role**, not a new binary.

Do not point CDK at `cdk-lnd` / `cdk-cln` in this plan. Keep mint on `cdk-ldk-node`. A CU LND/CLN may **peer** with mint LDK (lab LP already does this) without merging doors.

**`settlement-galoy`**

Keep three Galoy meanings apart:

- Self-hosted historical Galoy / Blink Core: GraphQL + **LND**, MIT, repo archived 2025-10-21 (`GaloyMoney/blink`). Custodial at the platform layer: institution-operated hot wallet.
- Hosted Blink (`blink.sv`): third-party custodian. Same-shaped GraphQL if the instance is Blink Core. Counterparty change, not only a node implementation change.
- Galoy 2026 (`galoy.io`): Rust core banking, custody-independent, ISO 27001 claimed by the vendor. **No documented BOLT11 receive** in public docs reviewed for this pass. `docs.galoy.io` did not resolve.

Do not rename self-hosted Blink to `settlement-lnd`: the sidecar talks GraphQL, not `lnrpc`, unless a later pass adds a raw-LND sidecar.

Preserve optionality: mint-only, Galoy-only, BTCPay, CU LND/CLN, or selectable behind the same BOLT11 contract. Do not require LNURL, BOLT12, Stablesats, or on-chain on the mixable inbound path until the selected destinations can offer them the same way.

**`settlement-btcpay` — BTCPay Server (CU or vendor sidecar)**

Not BYOW. MIT self-hosted invoicing ([docs.btcpayserver.org](https://docs.btcpayserver.org/), [github.com/btcpayserver/btcpayserver](https://github.com/btcpayserver/btcpayserver)). Use **Greenfield store invoices**, not raw Lightning-node invoices: `metadata.orderId` = core operation id (indexed, **not unique** — sidecar policy is one invoice per operation); store `invoice.id`; LN `payments[].id` = payment hash; on-chain `payments[].id` = **received outpoint**, not paying vins. Webhooks (`InvoiceReceivedPayment`, `InvoiceSettled`) confirm on the backend.

On-chain receive can be watch-only from an xpub (BTCPay does not need the private key). Lightning is a **hot wallet** on the BTCPay/LN host, never in `quay/`. Vendor-hosted BTCPay: xpub only, no internal LN. Mixable inbound: Standard invoice, `BTC-LN`, amount specified. Do not use TopUp / amount `0`. Partial Lightning pays can mint a **new** BOLT11 for the remainder; treat `PaidPartial` as not rail-credit.

**`settlement-lnd` and `settlement-cln` — CU-operated Lightning nodes**

Not end-user wallets. Zeus/Blixt already attach to a **member’s** node; that is BYOW. A **CU** LND or CLN is a gateway and/or invoice issuer beside mint LDK. Keep the two node implementations as **separate toggles** (macaroons vs runes, ChannelAcceptor vs hooks, Loop affinity).

- LND: `AddInvoice` → `payment_request` + `r_hash`. Last hop via `Invoice.htlcs[].chan_id` → `ListChannels.remote_pubkey`. Docs: [docs.lightning.engineering](https://docs.lightning.engineering/lightning-network-tools/lnd).
- CLN: `invoice` with local `label` = operation id (not on the wire). Last hop via `listhtlcs` + `listpeerchannels.peer_id`. Docs: [docs.corelightning.org](https://docs.corelightning.org/).

Paying CU LND does **not** issue Cashu. Paying mint LDK does. A CU may list mint **and** LND **and** CLN.

### Treasury coordinators (not member BYOW)

**`psbt-multisig` — Sparrow / Specter (institutional on-chain)**

One future-vault **protocol** connector, not two `BYO_WALLETS` names. Operator GUI may be Sparrow (Apache-2.0, [sparrowwallet.com](https://sparrowwallet.com/docs/)) or Specter Desktop (MIT, [docs.specter.solutions/desktop](https://docs.specter.solutions/desktop/)). Both are watch-only coordinators + BIP174 PSBT + USB/airgap HWI. Keys stay on hardware outside Quay. Policy stays `vault-gate` against named destinations; BitVault delay is a different vault (`bitvault-vault`). Do not replace `descriptor-vault`.

Receive: watch a public `sortedmulti` descriptor; UTXO veto on paying vins before treating a deposit as rail/treasury money. Spend: Maker/Checker approve a named-destination intent; only a PSBT that matches that intent is signed and broadcast. Sparrow has no documented HTTP API. Specter `v1alpha` is off by default and unstable. PKCS#11 HSM vs HWI is **unknown**. Leave Specter hot wallet off. Do not use coinjoin as a treasury path.

### Read-only mint beachheads (not mixable inbound)

The Door trait already allows “Lightning, on-chain, and later others.” These names are **scaffolds**: watch or observe; refuse spends; refuse mixing into `sat` until a later activation. Same three-lock alpha pattern as Stable Channels and PQSB (`mint/README.md`).

**`liquid-beachhead`**

Blockstream Liquid is a federated **sidechain** (11-of-15 functionaries), not Bitcoin L1. L-BTC is not `sat`. Peg-in is public (102 BTC confirmations); peg-out needs a PAK. Confidential transactions hide amount and asset; the CU can unblind **its** receive only. September 2026 Elements rangeproof incident minted unbacked L-BTC; peg-out trusted sidechain consensus with no extra reserve check ([Blockstream assessment](https://blog.blockstream.com/liquid-network-security-incident-assessment)). Breez Liquid/Nodeless submarine-swaps L-BTC ↔ sats and stays **out** of the mixable BOLT11 contract. Watch path, if compiled later: LWK wollet or Elements `importaddress` + blinding key **inside `mint/`**. Alpha `liquid`, unit `lbtc`. Armed still refuses every Door call.

**`ark-beachhead`**

Ark is a client-server L2 (VTXOs, ASP). Second (bark/captaind) and Arkade (arkd) are not one wire spec. **Inbound to this CU mint is not specified.** Do not treat Bark/Cashu Lightning-backend posts as a silent replacement for `ldk-lightning`. Alpha `ark`, unit `vtxo`. Same refuse-until-activated locks.

### Channel screening (CU Lightning node only)

Opening a channel moves on-chain value into a 2-of-2 funding output. After lock-in, HTLCs can move that value with no new paying UTXO. A CU that runs LND/CLN screens **each new channel**. This is **peer** policy, not member identity. Many honest members never open a channel to the CU.

1. **Reject before a funding tx exists (preferred).** LND [`ChannelAcceptor`](https://docs.lightning.engineering/lightning-network-tools/lnd/channel-acceptor) sees `node_pubkey` and `funding_amt`, not vins. CLN [`openchannel`](https://docs.corelightning.org/reference/hook-openchannel) / [`openchannel2`](https://docs.corelightning.org/reference/hook-openchannel2) hooks see peer id. Dual-fund [`openchannel2_changed`](https://docs.corelightning.org/reference/hook-openchannel2_changed) is the only documented pre-broadcast **remote vin** window.
2. **UTXO veto after `channel_point` / `funding_txid` is known.** Decode the funding tx on the CU node. Paying coins are its inputs. Same `sanctions-vendor` shape as on-chain member inbound. Refuse zero-conf if vins must be screened before the channel is usable. Outbound CU-funded opens: screen **peer pubkey**; vins are usually already on the books. `push_sat` is an outbound gift of CU value.
3. **Force-close and log on a late hit.** LND `CloseChannel` `force=true`. CLN `close` with `unilateraltimeout`. Log remote pubkey, channel id, funding outpoint, vin list, `vendor_decision_id`, close txid. CSV delay applies. Cannot un-broadcast. Splices create a new funding tx — same screening should apply (RPC completeness **unknown**).

Do not point channel funding scripts at public mempool.space.

### Submarine swaps (refused until named)

Loop (Lightning Labs) and Boltz are liquidity tools, not member wallets and not `settlement-lnd` / `ldk-lightning`. A member-side reverse swap paying a CU invoice shows a **swap-service hop**, not the member’s lockup vins — UTXO provenance breaks at the CU invoice. If a later pass wants them, enroll `loop-swap` / `boltz-swap` as treasury connectors with explicit service pubkeys. Until then: **refuse**.

## Settlement mix

Member-visible contract stays identical when the CU swaps destinations:

1. Core opens a receive operation (member identity stays in core).
2. Sidecar asks the selected settlement connector for a **BOLT11** of that amount (or an on-chain address for SeedSigner / `address-watch`).
3. Optional `lnurl-gateway` publishes a locator that mints that same invoice.
4. Member app still shows only the rail balance.
5. Member pays from whatever source connector is enrolled.
6. Sidecar waits until paid (mint: quote paid/issued; Galoy: invoice paid / `paymentHash`; BTCPay: `InvoiceSettled`; LND/CLN: invoice settled).
7. Screening gate (below). Channel opens on a CU node use the channel gate, not this step.
8. Core credits the rail. Mint path: Lightning desk issues notes to **itself**. Other settlement paths credit an institution-controlled wallet. Members never receive Cashu.

Join keys:

- Mint: core operation id, CDK quote id, BOLT11 payment hash (hash lives in the invoice; enclosure primary join is quote + operation).
- Galoy: `externalId` (best place to put the operation id — uniqueness **not fully specified** in public docs), `paymentHash`, `Transaction.id` (pending vs confirmed ids differ on-chain).
- BTCPay: `metadata.orderId` + store `invoice.id`; LN payment hash; on-chain received outpoint.
- LND: `r_hash` mapped off-invoice to the operation id (memo is visible to the payer).
- CLN: invoice `label` = operation id (local only).
- On-chain / SeedSigner: received `txid:vout` plus paying **input** outpoints for the veto.

## Screening

Screening is a **gate before core credit**. Quay records `sanctions-vendor` intents and `vendor_decision_id`. The crate does not call vendor HTTP, Lightning, or explorers.

### On-chain UTXO veto (specified)

Lightning inbound has **no paying UTXO**. Do not treat hop policy as a substitute.

When the member pays **on-chain** into settlement (including SeedSigner / `address-watch` / BTCPay `BTC-CHAIN`):

1. Sidecar sees a candidate receive (mint `bdk-onchain` confirmed watch, Galoy `pendingIncoming`, or BTCPay `InvoiceReceivedPayment`).
2. Sidecar loads the **paying transaction** from the CU's own node (or mint-desk explorer after enrollment).
3. Sidecar extracts **input outpoints** (`txid:vout` of coins spent into the CU address). The watched credit output is not the paying coin.
4. Sidecar calls the enrolled **`sanctions-vendor`** out of band with those outpoints.
5. A hit or a missing required vendor id is refuse or hold. A clear decision records `vendor_decision_id`. Core credits only after that.

The same vin extract applies to **channel funding** txs on `settlement-lnd` / `settlement-cln` (see Channel screening).

`mempool-space` is intelligence overlay and **must not see till, vault, or mining scripts**. Public mempool.space is not this connector.

**Missing today.** `ScriptWatcher` stores the **received** outpoint, not paying vins. Enclosure `Credit.reference` is a quote id. Galoy public GraphQL and BTCPay Greenfield name the credit output, not paying inputs. Mint on-chain quotes are **treasury-only**, not member BYOW. There is no inbound screening sidecar.

### Lightning options (undecided, no winner)

None of these is equivalent to UTXO veto. Catalog wallets do not share a payee-visible member pubkey.

**Paying-node pubkey allowlist.** Settlement sees the origin pubkey only if the member node is a **direct channel peer**. Almost all catalog pays are onion-routed. Phoenix never presents the member node as last hop. False negative: honest members with no mint channel. False positive: allowlisting an LSP pubkey.

**Last-hop / channel-peer policy.** This is the field Lightning actually exposes (BOLT 4 previous hop). Zeus last hop may be Olympus (`031b301307574bbe9b9ac7b79cbe1700e31e544513eae0b5d7497483083f99e581`). Phoenix last hop is ACINQ (`03864ef025fde8fb587d989186ce6a4a186895ee44a926bfc370e2c366597a3f8f`). Eclair Autoconnect uses endurance (`03933884aaf1d6b108397e5efe5c86bcf2d8ca8d2f700eda99db9214fc2712b134`). Last-hop = ACINQ is **not** proof of Phoenix. Last-hop = Olympus is not proof of Zeus. A CU LND/CLN `ChannelAcceptor` pubkey is **peer** identity for channel opens, not member-pay identity.

**LSP / trampoline pubkey policy.** Allowlists or denylists **service** nodes. Allowlisting them admits every customer of that LSP. Denylisting them blocks whole wallet brands. Alby default LSPS2 pubkey and Breez Spark SSP identity are **unknown**. Loop/Boltz service pubkeys belong here only if those connectors are enrolled later.

**Invoice-bound amount.** Already on mint quotes (one quote per operation, amount match). No identity. Galoy, BTCPay, LND, and CLN invoices also carry amount and a payment hash.

**`threshold_release`.** Shipped on credit-union-mint at 5_000_000 sat. Compliance-only. Amount hold, not identity. **Velocity (rolling window) is not in mint.** Splitting under the threshold bypasses a single-op hold.

A later implementation pass may keep hop fields as evidence-only, require UTXO veto on on-chain inbound and channel funding, and leave member-pay Lightning hops undecided. That mix is allowed. Equating hop policy with UTXO veto is not.

## Build order (later implementation)

Do not start adapters for every catalog row before the contract exists.

1. **Write the contract and reserve names.** Append catalog ids to `BYO_WALLETS` / future connector / future vault / alpha lists in `quay/src/future.rs` and document them in `CONNECTORS.md`. Do **not** add them to shipped profile `connectors` until a sidecar exists (same pattern as `zeus-ln` today). Keep settlement names separate from `ldk-lightning` and from BYOW source ids. Beachheads need alpha locks, not `BYO_WALLETS`. *(Done on branch `cursor/byow-inbound-catalog-e11d`: kernel + `CONNECTORS.md` + ecosystem cards; shipped profiles unchanged.)*
2. **Reference path: mint BOLT11 + `zeus-ln`.** Research shows this is the thinnest lane: Zeus (and Blixt, Alby Hub, Eclair Mobile, Phoenix) already pay a standard invoice with no vendor permission. The sidecar coordinates core operation id → mint quote → BOLT11 display. No Zeus SDK, no NWC secret in Quay. NWC is **not** the first adapter: it is extra attack surface and missing on several supported wallets. *(Done on branch `cursor/byow-zeus-mint-e11d`: lab profile `credit-union-mint-byow.toml`, `mint-lab` `mint.byow_inbound` evidence; shipped profiles unchanged.)*
3. **Other supported Lightning wallets as thin differences.** Same invoice. Separate allowlist toggles. Eclair Mobile: BOLT11 only, sunset. Phoenix: trampoline identity in evidence. Breez SDK: only if the CU ships an embedded non-custodial app; pin Spark, do not start Greenlight. *(Done on branch `cursor/byow-wallets-nwc-lnurl-e11d`: per-wallet `mint.byow_inbound` sources in mint-lab.)*
4. **`nwc-lightning` as Wallet not listed?** Member-side `pay_invoice` of the mint invoice only. Never attach NWC to mint LDK or CU LND/CLN. Never silent-fallback a listed card onto NWC. *(Done: lab mock pay + Quay NWC secret refusal from PR1.)*
5. **Optional `lnurl-gateway`.** Unique callback invoices only. Reuse BTCPay or a mint-fronting HTTP sidecar. Keep raw BOLT11 for Eclair Mobile. *(Done: `mint-lab` LUD-06 gateway with per-operation callback binding.)*
6. **Settlement plugins.** `settlement-mint` is the lab default (already `ldk-lightning`). Then `settlement-btcpay` (Greenfield store invoices) if the CU wants webhook-shaped evidence without eCash. `settlement-lnd` / `settlement-cln` if the CU wants its own node (channel acceptor + funding UTXO veto + force-close log). `settlement-galoy` only after the CU picks self-host vs hosted Blink vs (later) Galoy Rust core, and after `externalId` uniqueness is confirmed. *(Done on branch `cursor/byow-settlement-screen-e11d`: `inbound-settlement` crate with BTCPay/LND/CLN fixture adapters and channel/UTXO screening helpers; Galoy remains reserved-only.)*
7. **On-chain member path.** `address-watch` + UTXO veto; `seedsigner` as an enrolled airgap flavor of the same path. Member on-chain mint door does not exist yet. *(Done: `InboundOnchainCredit` paying-vin extract + lab UTXO veto tests.)*
8. **Treasury `psbt-multisig`.** Wire operator Sparrow/Specter PSBTs through existing `vault-gate`. Do not embed those GUIs. *(Catalog id reserved in PR1; vault-gate path unchanged — operator PSBT wiring remains follow-up on approved intents.)*
9. **Beachheads.** Compile `liquid-beachhead` / `ark-beachhead` as refuse-all Door stubs behind alpha locks. Do not credit `sat`. *(Done: `alpha-liquid` / `alpha-ark` refuse-all doors in `quay-mintd`.)*
10. **Screening sidecar.** On-chain and channel funding: name paying vins, call `sanctions-vendor`, then credit or force-close. Lightning member pays: record last hop if the door can surface it (enclosure does not today); do not ship a pubkey whitelist as OFAC. Loop/Boltz remain refused. *(Done: `UtxoVetoGate` + `ChannelGate` in `inbound-settlement`.)*

## Later ecosystem checklist

Website cards are **out of scope for this research pass**. If a later pass adds rows to [`website/lib/ecosystem-listings.ts`](../../website/lib/ecosystem-listings.ts), use these ids and docs. A listing still does not authorize a connector.

- `zeus-ln` — already listed — [zeusln.com](https://zeusln.com) — [docs.zeusln.com](https://docs.zeusln.com/) — [github.com/ZeusLN/zeus](https://github.com/ZeusLN/zeus) — AGPL-3.0-or-later
- `blixt-ln` — [blixtwallet.github.io](https://blixtwallet.github.io) — [github.com/hsjoberg/blixt-wallet](https://github.com/hsjoberg/blixt-wallet) — MIT
- `alby` — [guides.getalby.com/user-guide/alby-hub](https://guides.getalby.com/user-guide/alby-hub) — [github.com/getAlby/hub](https://github.com/getAlby/hub) — Apache-2.0
- `eclair-mobile` — [github.com/ACINQ/eclair-mobile](https://github.com/ACINQ/eclair-mobile) — Apache-2.0 — note EOL
- `phoenix` — [phoenix.acinq.co](https://phoenix.acinq.co) — [github.com/ACINQ/phoenix](https://github.com/ACINQ/phoenix) — Apache-2.0 — phoenixd is not this card
- `breez-sdk` — [sdk-doc-spark.breez.technology](https://sdk-doc-spark.breez.technology) — [github.com/breez/spark-sdk](https://github.com/breez/spark-sdk) — MIT — Spark, not Greenlight
- `nwc-lightning` — [docs.nwc.dev](https://docs.nwc.dev) — [nips.nostr.com/47](https://nips.nostr.com/47) — Wallet not listed?
- `lnurl-gateway` — [github.com/lnurl/luds](https://github.com/lnurl/luds) — optional pay locator, not a wallet
- `seedsigner` — [seedsigner.com](https://seedsigner.com/) — [github.com/SeedSigner/seedsigner](https://github.com/SeedSigner/seedsigner) — MIT
- `address-watch` — catch-all public address / paper — no vendor site
- `settlement-mint` — [`mint/README.md`](../../mint/README.md) — this repo — MIT enclosure, CDK third-party
- `settlement-galoy` — [galoy.io](https://galoy.io) — [dev.blink.sv](https://dev.blink.sv) — [github.com/GaloyMoney](https://github.com/GaloyMoney) — distinguish self-host, hosted Blink, and 2026 Rust core
- `settlement-btcpay` — [docs.btcpayserver.org](https://docs.btcpayserver.org/) — [github.com/btcpayserver/btcpayserver](https://github.com/btcpayserver/btcpayserver) — MIT
- `settlement-lnd` — [docs.lightning.engineering](https://docs.lightning.engineering/lightning-network-tools/lnd) — CU node, not Zeus
- `settlement-cln` — [docs.corelightning.org](https://docs.corelightning.org/) — CU node, not member CLN
- `psbt-multisig` — [sparrowwallet.com/docs](https://sparrowwallet.com/docs/) — [docs.specter.solutions/desktop](https://docs.specter.solutions/desktop/) — treasury coordinators
- `liquid-beachhead` — [docs.liquid.net](https://docs.liquid.net/) — read-only, not `sat`
- `ark-beachhead` — Ark protocol / Second / Arkade — read-only, inbound unspecified

## Unknowns (do not guess)

- Alby Hub default LSPS2 JIT LSP pubkey.
- Breez Spark SSP / invoice pubkey; Spark BOLT12 **pay** completeness.
- Whether mint LDK / enclosure can surface previous-hop pubkey on a paid invoice (`Credit.reference` is quote id today).
- Galoy `externalId` uniqueness; whether a self-hosted admin API names paying input UTXOs (public GraphQL does not).
- Whether Galoy 2026 Rust core will expose BOLT11 receive for an institution wallet.
- Velocity window design (not in tree).
- CU policy on Alby-operated hosted Hub.
- CLN `invoice.paid_outpoint` meaning for Lightning vs on-chain.
- LND/CLN splice RPC field lists for repeating channel UTXO veto.
- Loop client support on CLN; self-hosted Boltz as a different counterparty.
- Sparrow 2.5 PSBTv2 round-trip vs Specter/Core; BLVM as Specter’s bitcoind (`scantxoutset` missing).
- PKCS#11 HSM vs HWI/Lark.
- Whether a CU should store a member xpub (full chain) vs a single address for `seedsigner` / `address-watch`.
- Ark wire compatibility between Second and Arkade; any specified mint inbound.
- Liquid watch-only without importing a blinding key (amounts stay opaque).

## What a later sidecar may do (not this pass)

Allowlist a BYOW name on a lab profile. Pass a mint BOLT11 (under a core operation id) to a display the member already uses. Wait for `ldk-lightning` settlement. Record payment hash and optional last hop. Call `sanctions-vendor` for on-chain vins (and channel funding vins) before rail credit or before a channel is usable. Optional LNURL callback in front of that invoice. Optional BTCPay or CU LND/CLN as the invoice issuer. Optional Sparrow/Specter as the operator GUI for `vault-gate` PSBTs. Beachhead Door stubs that refuse. Do not construct the member pay inside Quay.
