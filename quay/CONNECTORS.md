# Connectors

Quay records dual-controlled intents against **named connectors**. A name on a profile allowlist is not a running integration. The crate does not speak Lightning, Cashu, or wallet APIs.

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

Members who already have a self-custodial wallet can settle with a credit union **without depositing that wallet into the mint**. The mint still holds notes only at institutional desks. Member balances stay in core banking. Every Lightning movement still carries a core operation id.

The attachment point is the mint Lightning door (`ldk-lightning`), over BOLT11:

1. The core opens a receive or pay operation.
2. The Lightning desk takes a mint or melt quote under that id.
3. The member's wallet pays, or is paid, the invoice.
4. The desk issues or melts notes. The member never holds those notes.

Outside builders enroll another wallet the same way: pick a kebab-case connector name, dual-control it as an integration, and keep it off the Cashu API.

| Connector | Product | Attach at |
|-----------|---------|-----------|
| `zeus-ln` | [ZEUS Wallet](https://zeusln.com/) (AGPL-3.0-or-later) | Mint Lightning door, BOLT11 |

`zeus-ln` is **not** a replacement for `ldk-lightning`. ZEUS is the member's existing wallet. `ldk-lightning` is the mint's own Lightning node.

### Out of scope

- Pointing ZEUS Cashu settings at the enclosed mint, or handing ZEUS a desk service token
- Member-held mint notes
- Freeform send, NWC/LNDHub attached to mint LDK, or mainnet mint
- Key custody in `quay/` or `website/`
- PAN storage or ACH file generation

### Activation

1. Add `zeus-ln` (or another BYO wallet name) to a profile `connectors` list.
2. Ship a sidecar that coordinates invoices between the Lightning desk and the member wallet, and only talks through that allowlist.
3. Keep the Cashu API desk-only.

Until then, shipped profiles refuse `zeus-ln` as an unknown connector. The ecosystem directory may list ZEUS; a listing is not an allowlist entry.
