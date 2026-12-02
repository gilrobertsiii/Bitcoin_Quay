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

## Future (reserved, not shipped)

| Connector | Product | Purpose when a sidecar exists |
|-----------|---------|-------------------------------|
| `zeus-ln` | [ZEUS Wallet](https://zeusln.com/) (AGPL-3.0-or-later) | Lightning **provider selector** for institutional Lightning ops. Dual-controlled enrollment only. |

ZEUS is a self-custodial Bitcoin and Lightning wallet. The reserved connector is **not** a member wallet, **not** a public Cashu mint URL, and **not** a replacement for `ldk-lightning`.

Members never hold Cashu notes. Desk wallets reach the enclosed mint with a service token. `quay/` and `website/` never hold keys. `mint/` still refuses mainnet.

### What `zeus-ln` may become

A separate process (like `blvm-payment`) that:

- Appears on a profile allowlist only after an operator adds `zeus-ln`
- Creates and decides **integration** intents through the kernel
- Lets Lightning ops staff use ZEUS as a remote view of an **institution** Lightning node the mint already runs, or as a named provider the enclosure can select
- Stays on regtest or signet while it talks to `mint/`

### Out of scope

- Pointing ZEUS Cashu settings at the enclosed mint
- Member-held notes or a consumer wallet product
- Freeform send, NWC/LNDHub attached to mint LDK, or mainnet mint
- Key custody in `quay/` or `website/`
- PAN storage or ACH file generation

### Activation

1. Add `zeus-ln` to a profile `connectors` list (the kernel then accepts integration intents).
2. Ship a sidecar that only talks through that allowlist.
3. Keep the mint desk-only.

Until then, shipped profiles refuse `zeus-ln` as an unknown connector. The ecosystem directory may list ZEUS; a listing is not an allowlist entry.
