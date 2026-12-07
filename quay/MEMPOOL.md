# Mempool overlay (Quay)

Quay records **dual-controlled integration intents** for a shared intelligence mempool and, separately, for a mint-desk explorer. This crate does not run Mempool, speak Esplora, custody keys, or count unconfirmed value as backing.

The two lanes are different connectors so they can be staffed and allowlisted apart:

| Lane | Connectors | Who it is for | What it must not see |
|------|------------|---------------|----------------------|
| Intelligence | `mempool-space`, `anti-fraud-circle` | Compliance, examiners, and later intelligence tasks | Till, vault, and mining scripts |
| Mint desk | `mint-explorer` | Mint operators on a mint profile; Compliance decides enrollment | General employee access, intelligence fan-out |

## Intelligence

`mempool-space` is a private instance of [The Mempool Open Source Project](https://github.com/mempool/mempool) (AGPL-3.0-or-later). It is the **enhanced mempool**: a watch-only view of the credit union's own node for intelligence work. Public `https://mempool.space` is not this connector.

`anti-fraud-circle` is the first consumer. [Anti-Fraud Circle](https://github.com/gilrobertsiii/anti-fraud-circle) already watches a Core-compatible mempool (`getrawmempool` / `getmempoolentry`) when registered coins move. Later intelligence tasks append another kebab-case name to `INTELLIGENCE_TASKS` the same way. They still attach at `mempool-space`, not at the mint explorer.

An intelligence intent cannot carry `sink_class`, `device_class`, or `script_pointer`. Those fields would leak mint or mining scripts into a lane other employees can enroll.

## Mint desk explorer

`mint-explorer` is a **different** watch-only instance (or a tightly scoped view of the same software) used to look up evidence-log till, vault, and mining txids. It may only be listed on a profile that already has mint doors (`cdk-mint`, `ldk-lightning`, `bdk-onchain`, `bitvault-vault`, or `descriptor-vault`). Credit-union and SOC-crosswalk profiles refuse it at load.

Only the Compliance role can decide a `mint-explorer` enrollment. Maker/Checker dual control is not enough: mint UTXO lookup is not general employee access.

`mint/` `ChainSource::tx_presence` is not this explorer. It is a node-RPC helper for lab and vault-gate code. Backing, the auditor, and `ScriptWatcher` still ignore mempool.

## Out of scope

- Pointing till or vault scripts at the public mempool.space API
- Counting unconfirmed value as mint backing or vault balance
- Broadcast, RBF, or freeform send through either explorer
- Running Anti-Fraud Circle, Mempool, or Esplora inside `quay/`
- Key custody in `quay/` or `website/`
- PAN storage or ACH file generation
- [Mempool Wallet](https://mempool.space) as a member wallet (that would be a later `BYO_WALLETS` name)

## Activation

None of these names are on shipped profiles.

1. Intelligence: add `mempool-space` (and later `anti-fraud-circle`) to a profile that is **not** sharing mint-desk scripts; run a private Mempool instance against the credit union node; ship a sidecar that does not query till or vault scripts.
2. Mint desk: add `mint-explorer` only on a mint profile; Compliance decides; keep that instance off general employee roles.

Until then, shipped profiles refuse the names as unknown connectors. See [`CONNECTORS.md`](CONNECTORS.md).
