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

| Connector | Product | Attach at |
|-----------|---------|-----------|
| `zeus-ln` | [ZEUS Wallet](https://zeusln.com/) (AGPL-3.0-or-later) | Mint Lightning door, BOLT11 |

`zeus-ln` is **not** a replacement for `ldk-lightning`. ZEUS is one member wallet. `ldk-lightning` is the mint's own Lightning node. Further Lightning wallets get their own row in this table and an entry in `BYO_WALLETS`; they still attach here.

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

Until then, shipped profiles refuse `zeus-ln` as an unknown connector. The ecosystem directory may list ZEUS; a listing is not an allowlist entry.

## Chain explorers (future)

Desk treasury moves already land in the **node mempool**. That is all Quay has today:

| Surface | What it does with unconfirmed transactions |
|---------|--------------------------------------------|
| Upstream BLVM / Core-compatible RPC | `sendrawtransaction`, `testmempoolaccept`, `estimatesmartfee`, `getrawtransaction` |
| `mint` `RpcChain` | Broadcasts a vault-gate or till spend into that mempool |
| `mint` `MemoryChain` | Lab stand-in: a queue with lock-time and double-spend checks |
| `ScriptWatcher`, auditor, vault balances | **Confirmed blocks only.** Mempool is never backing. |
| `quay/` | No explorer connector on shipped profiles |

An examiner still needs a place to look up the txid the gate wrote into the evidence log **before** the next block. That place is a **self-hosted explorer**, not a wallet and not a second broadcast path.

### Attachment

`mempool-space` is the first reserved explorer name. It means a private instance of [The Mempool Open Source Project](https://github.com/mempool/mempool) (AGPL-3.0-or-later), the software that also runs [mempool.space](https://mempool.space). Further explorers append to `EXPLORERS` the same way.

| Connector | Product | Attach at |
|-----------|---------|-----------|
| `mempool-space` | Self-hosted Mempool explorer | Watch-only REST on loopback or a private network, looking up txids already in the evidence log |

`mempool-space` is **not** a replacement for `bdk-onchain` or node RPC. Broadcast, fee policy, and confirmed UTXO watching stay on the node. The explorer is a view of what the node already accepted.

Public `https://mempool.space` is **not** this connector. Querying it with till, vault, or mining-sink scripts would send watch-only addresses off-premises. A credit union runs its own instance (or an equivalent private Esplora) and points the sidecar only at that URL.

### What the sidecar may do

1. Take a txid the evidence log already holds (vault rebalance, till sweep, mining coinbase pointer).
2. Ask the self-hosted instance whether that tx is in the mempool, confirmed, or unknown.
3. Show fee and confirmation status to Viewer / Examiner. No send UI.

`mint` `ChainSource::tx_presence` is the same question asked of the node, for lab and gate code that should not take an HTTP dependency on Mempool. Backing, auditor halt, and `ScriptWatcher` still ignore mempool.

### Out of scope

- Pointing till or vault scripts at the public mempool.space API
- Counting unconfirmed value as mint backing or vault balance
- Broadcast, RBF, or freeform send through the explorer
- Replacing `RpcChain` / `ScriptWatcher` with Esplora
- Key custody in `quay/` or `website/`
- PAN storage or ACH file generation
- [Mempool Wallet](https://mempool.space) as a member wallet (that would be a later `BYO_WALLETS` name, not this explorer)

### Activation

1. Add `mempool-space` to a profile `connectors` list.
2. Run a Mempool (or Esplora-compatible) instance that talks only to the credit union's own node, on loopback or a private network.
3. Ship a sidecar that looks up evidence-log txids through that instance and nowhere else.
4. Keep confirmed watchers and the auditor on node RPC / block scan.

Until then, shipped profiles refuse `mempool-space` as an unknown connector. The ecosystem directory may list Mempool; a listing is not an allowlist entry.
