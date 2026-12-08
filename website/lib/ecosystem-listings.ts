export type EcosystemListingStatus =
  | "pre-alpha"
  | "alpha"
  | "evaluation"
  | "production";

export type EcosystemListing = {
  id: string;
  name: string;
  tagline: string;
  status: EcosystemListingStatus;
  githubUrl?: string;
  websiteUrl?: string;
  docsUrl?: string;
  license: string;
  quayFit: string;
  note?: string;
};

/** Curated repos and sites that interoperate with Quay — not the integration allowlist. */
export const ECOSYSTEM_LISTINGS: readonly EcosystemListing[] = [
  {
    id: "quay-enclosed-mint",
    name: "Enclosed Mint Sidecar",
    tagline:
      "Desk-only Cashu mint (CDK) as an institutional position ledger behind enclosure gates to Lightning, on-chain, and vault doors — members see balances only in core banking. Lab software on regtest/signet.",
    status: "pre-alpha",
    githubUrl: "https://github.com/gilrobertsiii/Bitcoin_Quay/tree/main/mint",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/mint/README.md",
    license: "MIT",
    quayFit:
      "mint/quay-mintd runs beside the node: each quote binds to a Quay operation id; treasury on-chain moves, vault refills, keyset rotation, and issuance halt/resume require approved intents. Keys live only in mint/ on regtest/signet.",
    note:
      "Also ships mint-vault (BitVault B-SSL and descriptor vault-gate), mint-auditor, and mint-lab. Not for production member data.",
  },
  {
    id: "galoy",
    name: "Galoy",
    tagline:
      "Software-native banking core and public stack (Cala, Bria, and related repos). Bitcoin Quay's information-sharing beachhead uses the shipped `core-query` connector with Galoy as a preferred totals producer — not a Lightning rail, not custody, not ACH.",
    status: "evaluation",
    githubUrl: "https://github.com/GaloyMoney",
    websiteUrl: "https://galoy.io",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "Proprietary core; Apache-2.0 / MPL-2.0 public stack",
    quayFit:
      "Beachhead only: read-only `CoreTotals` JSON (four fields, no members) via `mint-auditor --core-totals`, plus dual-controlled `integration` intents on `core-query` with Galoy's vendor decision id. Works for credit unions already on Galoy or on another core using the same schema. Not a payment loop.",
    note:
      "A listing here does not add a connector (`core-query` is already on shipped profiles). This repository does not vendor Galoy's closed core. Galoy's ISO 27001 claim stays theirs; Quay profiles remain control design only.",
  },
  {
    id: "zeus-ln",
    name: "ZEUS Wallet",
    tagline:
      "Open-source self-custodial Bitcoin and Lightning wallet. First reserved bring-your-own name (`zeus-ln`) for members who already hold a wallet — attaches to the mint Lightning door over BOLT11, not the Cashu API. The credit union member app shows only the core rail balance.",
    status: "pre-alpha",
    githubUrl: "https://github.com/ZeusLN/zeus",
    websiteUrl: "https://zeusln.com",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "AGPL-3.0-or-later",
    quayFit:
      "Future connector: first name in a BYO Lightning catalog. Members keep ZEUS (and later other Lightning wallets) on their device. The credit union's existing member app shows the core rail balance only — not wallet capabilities. Payments still go through core operation ids; the Lightning desk holds the mint notes. Shipped profiles do not list `zeus-ln`. Altcoin wallets are a later lane.",
    note:
      "A listing here does not authorize the connector on shipped profiles. A lab sidecar exists on `credit-union-mint-byow.toml` for regtest/signet `mint-lab` only. The Cashu API stays desk-only.",
  },
  {
    id: "blixt-ln",
    name: "Blixt Wallet",
    tagline:
      "Self-custodial Lightning wallet with embedded LND and Neutrino. Reserved BYO name (`blixt-ln`) — same mint BOLT11 as other cards, separate allowlist toggle. No NWC.",
    status: "pre-alpha",
    githubUrl: "https://github.com/hsjoberg/blixt-wallet",
    websiteUrl: "https://blixtwallet.github.io",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "MIT",
    quayFit:
      "Future connector: pays BOLT11 and LNURL-pay at the mint Lightning door. Shipped profiles do not list `blixt-ln`.",
    note:
      "A listing here does not authorize the connector. Shipped profiles do not list this name.",
  },
  {
    id: "alby",
    name: "Alby Hub",
    tagline:
      "Self-custodial Lightning hub for members who run Alby. Reserved name (`alby`) for the same enclosed mint BOLT11 receive path.",
    status: "pre-alpha",
    githubUrl: "https://github.com/getAlby/hub",
    websiteUrl: "https://getalby.com",
    docsUrl: "https://guides.getalby.com/user-guide/alby-hub",
    license: "Apache-2.0",
    quayFit:
      "Future BYO connector; LNURL and BOLT11 at `ldk-lightning`. Not mixed with `zeus-ln` or NWC fallback.",
    note:
      "A listing here does not authorize the connector. Shipped profiles do not list `alby`.",
  },
  {
    id: "eclair-mobile",
    name: "Eclair Mobile",
    tagline:
      "ACINQ self-custodial Android Lightning node. Reserved sunset catalog row (`eclair-mobile`) — BOLT11 only, no LNURL.",
    status: "pre-alpha",
    githubUrl: "https://github.com/ACINQ/eclair-mobile",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "Apache-2.0",
    quayFit:
      "Future connector for legacy members; raw invoice pay only. Repository archived — catalog for support, not growth.",
    note:
      "End-of-life wallet. A listing does not authorize the connector. Shipped profiles do not list `eclair-mobile`.",
  },
  {
    id: "phoenix",
    name: "Phoenix",
    tagline:
      "ACINQ self-custodial lightning-kmp wallet. Reserved BYO name (`phoenix`) — not phoenixd server HTTP.",
    status: "pre-alpha",
    githubUrl: "https://github.com/ACINQ/phoenix",
    websiteUrl: "https://phoenix.acinq.co",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "Apache-2.0",
    quayFit:
      "Future connector: BOLT11, LNURL-pay, trampoline routing; evidence may record ACINQ last hop — not member identity.",
    note:
      "phoenixd is settlement-adjacent, not this card. Shipped profiles do not list `phoenix`.",
  },
  {
    id: "breez-sdk",
    name: "Breez SDK (Spark)",
    tagline:
      "Integrator SDK for a CU-controlled member app. Reserved name (`breez-sdk`) — Spark path, not Greenlight or Liquid mix-in.",
    status: "pre-alpha",
    githubUrl: "https://github.com/breez/spark-sdk",
    websiteUrl: "https://sdk-doc-spark.breez.technology",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "MIT",
    quayFit:
      "Future connector only if the credit union ships an embedded non-custodial app. Keys stay on the member device.",
    note:
      "Liquid / sidechain inbound uses `liquid-beachhead`, not `sat`. Shipped profiles do not list `breez-sdk`.",
  },
  {
    id: "nwc-lightning",
    name: "Wallet not listed? (NWC)",
    tagline:
      "NIP-47 Lightning pay for wallets without a catalog card. Reserved toggle (`nwc-lightning`) — never a silent fallback.",
    status: "pre-alpha",
    websiteUrl: "https://docs.nwc.dev",
    docsUrl: "https://nips.nostr.com/47",
    license: "Public domain (NIP-47)",
    quayFit:
      "Future connector: member-side `pay_invoice` of the mint BOLT11. Quay must not store NWC connection strings.",
    note:
      "Not authorization. Listed cards like `zeus-ln` do not fall back to NWC. Shipped profiles do not list `nwc-lightning`.",
  },
  {
    id: "lnurl-gateway",
    name: "LNURL gateway",
    tagline:
      "Optional LUD-06 / Lightning Address locator in front of the same mint invoice. Reserved protocol glue (`lnurl-gateway`).",
    status: "pre-alpha",
    githubUrl: "https://github.com/lnurl/luds",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "Community specs (LUDs)",
    quayFit:
      "Future sidecar: unique callback per core operation id (`minSendable == maxSendable`). Eclair Mobile still uses raw BOLT11.",
    note:
      "Not a wallet. A listing does not authorize the connector.",
  },
  {
    id: "seedsigner",
    name: "SeedSigner",
    tagline:
      "Airgapped PSBT signer for member on-chain pays into settlement. Reserved on-chain BYO flavor (`seedsigner`).",
    status: "pre-alpha",
    githubUrl: "https://github.com/SeedSigner/seedsigner",
    websiteUrl: "https://seedsigner.com",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "MIT",
    quayFit:
      "On-chain inbound with UTXO veto — not Lightning BOLT11 attribution. Quay never holds seeds, WIF, or SeedQR.",
    note:
      "Brain-wallet passphrases are refused. Shipped profiles do not list `seedsigner`.",
  },
  {
    id: "address-watch",
    name: "Address watch",
    tagline:
      "Read-only catch-all for paper wallets and non-catalog on-chain sends. Reserved id (`address-watch`).",
    status: "pre-alpha",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "N/A (Quay pattern)",
    quayFit:
      "Public address or descriptor watch → UTXO veto → core credit. Unknown Lightning pays do not map here.",
    note:
      "Never ingest private keys or brain wallets. Shipped profiles do not list `address-watch`.",
  },
  {
    id: "settlement-mint",
    name: "Settlement: enclosed mint",
    tagline:
      "Catalog name for the default Lightning inbound role — existing `ldk-lightning` / `cdk-mint` doors.",
    status: "pre-alpha",
    githubUrl: "https://github.com/gilrobertsiii/Bitcoin_Quay/tree/main/mint",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/mint/README.md",
    license: "MIT",
    quayFit:
      "`settlement-mint` labels who issues the receive invoice in control design; not a second mint binary.",
    note:
      "Shipped profiles already use `ldk-lightning` on the mint desk. This id is reserved for documentation parity.",
  },
  {
    id: "settlement-btcpay",
    name: "Settlement: BTCPay Server",
    tagline:
      "Greenfield store invoices as an alternate settlement plugin (`settlement-btcpay`).",
    status: "pre-alpha",
    githubUrl: "https://github.com/btcpayserver/btcpayserver",
    websiteUrl: "https://docs.btcpayserver.org",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "MIT",
    quayFit:
      "Future sidecar: one invoice per operation id, webhook evidence — keys on operator host, not in Quay.",
    note: "Shipped profiles do not list `settlement-btcpay`.",
  },
  {
    id: "settlement-lnd",
    name: "Settlement: LND",
    tagline:
      "Credit-union-operated LND node as inbound settlement (`settlement-lnd`).",
    status: "pre-alpha",
    websiteUrl: "https://docs.lightning.engineering",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "MIT (LND)",
    quayFit:
      "Future plugin: CU node issues BOLT11; channel screening separate from BYO wallet ids.",
    note: "Not Zeus remote control. Shipped profiles do not list `settlement-lnd`.",
  },
  {
    id: "settlement-cln",
    name: "Settlement: Core Lightning",
    tagline:
      "Credit-union-operated Core Lightning node (`settlement-cln`).",
    status: "pre-alpha",
    websiteUrl: "https://docs.corelightning.org",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "MIT",
    quayFit: "Future settlement adapter with operation-id invoice labels.",
    note: "Shipped profiles do not list `settlement-cln`.",
  },
  {
    id: "settlement-galoy",
    name: "Settlement: Galoy",
    tagline:
      "Reserved Galoy BOLT11 receive plugin (`settlement-galoy`) — distinct from `core-query` totals beachhead.",
    status: "pre-alpha",
    githubUrl: "https://github.com/GaloyMoney",
    websiteUrl: "https://galoy.io",
    docsUrl: "https://dev.blink.sv",
    license: "Mixed (see Galoy repos)",
    quayFit:
      "Held until the CU picks self-host vs hosted Blink vs 2026 core and `externalId` rules are known.",
    note:
      "Does not add a connector to shipped profiles. Not the same as listing Galoy for `core-query`.",
  },
  {
    id: "psbt-multisig",
    name: "PSBT multisig coordinators",
    tagline:
      "Sparrow / Specter treasury PSBT flow through `vault-gate`. Reserved vault id (`psbt-multisig`).",
    status: "pre-alpha",
    websiteUrl: "https://sparrowwallet.com/docs",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "Coordinator apps (varies)",
    quayFit:
      "Future `FUTURE_VAULTS` entry — named destinations only, no embedded Sparrow GUI.",
    note: "Shipped profiles do not list `psbt-multisig`.",
  },
  {
    id: "liquid-beachhead",
    name: "Liquid beachhead",
    tagline:
      "Read-only Liquid L-BTC mint door stub (`liquid-beachhead`). Alpha `liquid`, unit `lbtc` — never `sat`.",
    status: "pre-alpha",
    websiteUrl: "https://docs.liquid.net",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "Elements / Liquid ecosystem",
    quayFit:
      "Sidechain beachhead behind refuse-all alpha door; do not mix L-BTC into core rail balance as sats.",
    note:
      "A listing does not authorize the connector. Shipped profiles do not list `liquid-beachhead`.",
  },
  {
    id: "ark-beachhead",
    name: "Ark beachhead",
    tagline:
      "Read-only Ark VTXO door stub (`ark-beachhead`). Alpha `ark`, unit `vtxo` — not mixable Bitcoin inbound.",
    status: "pre-alpha",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "Ark ecosystem (varies)",
    quayFit:
      "Catalog reserve for a later inbound spec; refuse-all door until contract is implemented.",
    note:
      "Does not credit `sat`. Shipped profiles do not list `ark-beachhead`.",
  },
  {
    id: "blixt-ln",
    name: "Blixt Wallet",
    tagline:
      "Self-custodial Lightning wallet with embedded LND and Neutrino. Reserved BYO name (`blixt-ln`) — same mint BOLT11 as other cards, separate allowlist toggle. No NWC.",
    status: "pre-alpha",
    githubUrl: "https://github.com/hsjoberg/blixt-wallet",
    websiteUrl: "https://blixtwallet.github.io",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "MIT",
    quayFit:
      "Future connector: pays BOLT11 and LNURL-pay at the mint Lightning door. Shipped profiles do not list `blixt-ln`.",
    note:
      "A listing here does not authorize the connector. Shipped profiles do not list this name.",
  },
  {
    id: "alby",
    name: "Alby Hub",
    tagline:
      "Self-custodial Lightning hub for members who run Alby. Reserved name (`alby`) for the same enclosed mint BOLT11 receive path.",
    status: "pre-alpha",
    githubUrl: "https://github.com/getAlby/hub",
    websiteUrl: "https://getalby.com",
    docsUrl: "https://guides.getalby.com/user-guide/alby-hub",
    license: "Apache-2.0",
    quayFit:
      "Future BYO connector; LNURL and BOLT11 at `ldk-lightning`. Not mixed with `zeus-ln` or NWC fallback.",
    note:
      "A listing here does not authorize the connector. Shipped profiles do not list `alby`.",
  },
  {
    id: "eclair-mobile",
    name: "Eclair Mobile",
    tagline:
      "ACINQ self-custodial Android Lightning node. Reserved sunset catalog row (`eclair-mobile`) — BOLT11 only, no LNURL.",
    status: "pre-alpha",
    githubUrl: "https://github.com/ACINQ/eclair-mobile",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "Apache-2.0",
    quayFit:
      "Future connector for legacy members; raw invoice pay only. Repository archived — catalog for support, not growth.",
    note:
      "End-of-life wallet. A listing does not authorize the connector. Shipped profiles do not list `eclair-mobile`.",
  },
  {
    id: "phoenix",
    name: "Phoenix",
    tagline:
      "ACINQ self-custodial lightning-kmp wallet. Reserved BYO name (`phoenix`) — not phoenixd server HTTP.",
    status: "pre-alpha",
    githubUrl: "https://github.com/ACINQ/phoenix",
    websiteUrl: "https://phoenix.acinq.co",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "Apache-2.0",
    quayFit:
      "Future connector: BOLT11, LNURL-pay, trampoline routing; evidence may record ACINQ last hop — not member identity.",
    note:
      "phoenixd is settlement-adjacent, not this card. Shipped profiles do not list `phoenix`.",
  },
  {
    id: "breez-sdk",
    name: "Breez SDK (Spark)",
    tagline:
      "Integrator SDK for a CU-controlled member app. Reserved name (`breez-sdk`) — Spark path, not Greenlight or Liquid mix-in.",
    status: "pre-alpha",
    githubUrl: "https://github.com/breez/spark-sdk",
    websiteUrl: "https://sdk-doc-spark.breez.technology",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "MIT",
    quayFit:
      "Future connector only if the credit union ships an embedded non-custodial app. Keys stay on the member device.",
    note:
      "Liquid / sidechain inbound uses `liquid-beachhead`, not `sat`. Shipped profiles do not list `breez-sdk`.",
  },
  {
    id: "nwc-lightning",
    name: "Wallet not listed? (NWC)",
    tagline:
      "NIP-47 Lightning pay for wallets without a catalog card. Reserved toggle (`nwc-lightning`) — never a silent fallback.",
    status: "pre-alpha",
    websiteUrl: "https://docs.nwc.dev",
    docsUrl: "https://nips.nostr.com/47",
    license: "Public domain (NIP-47)",
    quayFit:
      "Future connector: member-side `pay_invoice` of the mint BOLT11. Quay must not store NWC connection strings.",
    note:
      "Not authorization. Listed cards like `zeus-ln` do not fall back to NWC. Shipped profiles do not list `nwc-lightning`.",
  },
  {
    id: "lnurl-gateway",
    name: "LNURL gateway",
    tagline:
      "Optional LUD-06 / Lightning Address locator in front of the same mint invoice. Reserved protocol glue (`lnurl-gateway`).",
    status: "pre-alpha",
    githubUrl: "https://github.com/lnurl/luds",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "Community specs (LUDs)",
    quayFit:
      "Future sidecar: unique callback per core operation id (`minSendable == maxSendable`). Eclair Mobile still uses raw BOLT11.",
    note:
      "Not a wallet. A listing does not authorize the connector.",
  },
  {
    id: "seedsigner",
    name: "SeedSigner",
    tagline:
      "Airgapped PSBT signer for member on-chain pays into settlement. Reserved on-chain BYO flavor (`seedsigner`).",
    status: "pre-alpha",
    githubUrl: "https://github.com/SeedSigner/seedsigner",
    websiteUrl: "https://seedsigner.com",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "MIT",
    quayFit:
      "On-chain inbound with UTXO veto — not Lightning BOLT11 attribution. Quay never holds seeds, WIF, or SeedQR.",
    note:
      "Brain-wallet passphrases are refused. Shipped profiles do not list `seedsigner`.",
  },
  {
    id: "address-watch",
    name: "Address watch",
    tagline:
      "Read-only catch-all for paper wallets and non-catalog on-chain sends. Reserved id (`address-watch`).",
    status: "pre-alpha",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "N/A (Quay pattern)",
    quayFit:
      "Public address or descriptor watch → UTXO veto → core credit. Unknown Lightning pays do not map here.",
    note:
      "Never ingest private keys or brain wallets. Shipped profiles do not list `address-watch`.",
  },
  {
    id: "settlement-mint",
    name: "Settlement: enclosed mint",
    tagline:
      "Catalog name for the default Lightning inbound role — existing `ldk-lightning` / `cdk-mint` doors.",
    status: "pre-alpha",
    githubUrl: "https://github.com/gilrobertsiii/Bitcoin_Quay/tree/main/mint",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/mint/README.md",
    license: "MIT",
    quayFit:
      "`settlement-mint` labels who issues the receive invoice in control design; not a second mint binary.",
    note:
      "Shipped profiles already use `ldk-lightning` on the mint desk. This id is reserved for documentation parity.",
  },
  {
    id: "settlement-btcpay",
    name: "Settlement: BTCPay Server",
    tagline:
      "Greenfield store invoices as an alternate settlement plugin (`settlement-btcpay`).",
    status: "pre-alpha",
    githubUrl: "https://github.com/btcpayserver/btcpayserver",
    websiteUrl: "https://docs.btcpayserver.org",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "MIT",
    quayFit:
      "Future sidecar: one invoice per operation id, webhook evidence — keys on operator host, not in Quay.",
    note: "Shipped profiles do not list `settlement-btcpay`.",
  },
  {
    id: "settlement-lnd",
    name: "Settlement: LND",
    tagline:
      "Credit-union-operated LND node as inbound settlement (`settlement-lnd`).",
    status: "pre-alpha",
    websiteUrl: "https://docs.lightning.engineering",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "MIT (LND)",
    quayFit:
      "Future plugin: CU node issues BOLT11; channel screening separate from BYO wallet ids.",
    note: "Not Zeus remote control. Shipped profiles do not list `settlement-lnd`.",
  },
  {
    id: "settlement-cln",
    name: "Settlement: Core Lightning",
    tagline:
      "Credit-union-operated Core Lightning node (`settlement-cln`).",
    status: "pre-alpha",
    websiteUrl: "https://docs.corelightning.org",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "MIT",
    quayFit: "Future settlement adapter with operation-id invoice labels.",
    note: "Shipped profiles do not list `settlement-cln`.",
  },
  {
    id: "settlement-galoy",
    name: "Settlement: Galoy",
    tagline:
      "Reserved Galoy BOLT11 receive plugin (`settlement-galoy`) — distinct from `core-query` totals beachhead.",
    status: "pre-alpha",
    githubUrl: "https://github.com/GaloyMoney",
    websiteUrl: "https://galoy.io",
    docsUrl: "https://dev.blink.sv",
    license: "Mixed (see Galoy repos)",
    quayFit:
      "Held until the CU picks self-host vs hosted Blink vs 2026 core and `externalId` rules are known.",
    note:
      "Does not add a connector to shipped profiles. Not the same as listing Galoy for `core-query`.",
  },
  {
    id: "psbt-multisig",
    name: "PSBT multisig coordinators",
    tagline:
      "Sparrow / Specter treasury PSBT flow through `vault-gate`. Reserved vault id (`psbt-multisig`).",
    status: "pre-alpha",
    websiteUrl: "https://sparrowwallet.com/docs",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "Coordinator apps (varies)",
    quayFit:
      "Future `FUTURE_VAULTS` entry — named destinations only, no embedded Sparrow GUI.",
    note: "Shipped profiles do not list `psbt-multisig`.",
  },
  {
    id: "liquid-beachhead",
    name: "Liquid beachhead",
    tagline:
      "Read-only Liquid L-BTC mint door stub (`liquid-beachhead`). Alpha `liquid`, unit `lbtc` — never `sat`.",
    status: "pre-alpha",
    websiteUrl: "https://docs.liquid.net",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "Elements / Liquid ecosystem",
    quayFit:
      "Sidechain beachhead behind refuse-all alpha door; do not mix L-BTC into core rail balance as sats.",
    note:
      "A listing does not authorize the connector. Shipped profiles do not list `liquid-beachhead`.",
  },
  {
    id: "ark-beachhead",
    name: "Ark beachhead",
    tagline:
      "Read-only Ark VTXO door stub (`ark-beachhead`). Alpha `ark`, unit `vtxo` — not mixable Bitcoin inbound.",
    status: "pre-alpha",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "Ark ecosystem (varies)",
    quayFit:
      "Catalog reserve for a later inbound spec; refuse-all door until contract is implemented.",
    note:
      "Does not credit `sat`. Shipped profiles do not list `ark-beachhead`.",
  },
  {
    id: "pqsb-vault",
    name: "Espresso PQSB",
    tagline:
      "Open-source one-time SegWit P2WSH locks from Espresso Systems. First reserved future vault (`pqsb-vault`) for institutional reserve — not a member wallet, not Lightning, not PQSB-legacy. Unaudited research.",
    status: "pre-alpha",
    githubUrl: "https://github.com/EspressoSystems/pqsb",
    websiteUrl: "https://www.espressosys.com",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/CONNECTORS.md",
    license: "MIT",
    quayFit:
      "Future vault connector: first name in a reserve-lock catalog, separate from BYO wallets. Treasury moves name `vault-pqsb`; the mint maps that to the next unused public lock. Dual control stays on the Quay ledger. Spends stay refused until a later activation. Shipped profiles do not list `pqsb-vault`. SegWit P2WSH pins only.",
    note:
      "A listing here does not authorize the connector. Quay does not vendor the solver or plaintext lock files. This is not a quantum attestation. Lab mint remains on regtest/signet.",
  },
  {
    id: "mempool-overlay",
    name: "Mempool overlay",
    tagline:
      "Separate Quay addition: a shared intelligence mempool other tasks can attach to, plus a mint-desk explorer that is not general employee access. Not a mint product, not a broadcast path, not public mempool.space.",
    status: "pre-alpha",
    githubUrl: "https://github.com/gilrobertsiii/Bitcoin_Quay/tree/main/quay",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/MEMPOOL.md",
    license: "MIT",
    quayFit:
      "Lives in the quay/ crate: `mempool-space` and `anti-fraud-circle` on the intelligence lane (Checker may enroll; no till or vault scripts); `mint-explorer` only on mint-door profiles, Compliance-only. Shipped profiles do not list these names. Confirmed ScriptWatcher and auditor balances ignore mempool.",
    note:
      "A listing here does not authorize the connectors. No sidecar ships in this tree.",
  },
  {
    id: "mempool-space",
    name: "Mempool (self-hosted explorer)",
    tagline:
      "Open-source Bitcoin explorer and mempool visualizer. First reserved intelligence mempool (`mempool-space`): a private instance other tasks — Anti-Fraud Circle first — can attach to. Not the mint desk explorer, not public mempool.space, not a wallet, not a broadcast path.",
    status: "pre-alpha",
    githubUrl: "https://github.com/mempool/mempool",
    websiteUrl: "https://mempool.space",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/MEMPOOL.md",
    license: "AGPL-3.0-or-later",
    quayFit:
      "Future connector: shared intelligence overlay, separate from the enclosed mint. Till, vault, and mining scripts stay off this instance so it is not general employee access to mint UTXOs. The mint desk uses `mint-explorer` instead. Confirmed ScriptWatcher and auditor balances ignore mempool. Shipped profiles do not list `mempool-space`. Mempool Wallet, if enrolled later, would be a BYO wallet name.",
    note:
      "A listing here does not authorize the connector. No sidecar ships in this tree. Do not query the public mempool.space API with till or vault scripts.",
  },
  {
    id: "anti-fraud-circle",
    name: "Anti-Fraud Circle",
    tagline:
      "Opt-in coordination when registered coins are swept — separate processes, Core-compatible RPC, evidence exports. Not insurance.",
    status: "pre-alpha",
    githubUrl: "https://github.com/gilrobertsiii/anti-fraud-circle",
    docsUrl:
      "https://github.com/gilrobertsiii/anti-fraud-circle/blob/main/docs/TESTING.md",
    license: "MIT OR Apache-2.0",
    quayFit:
      "Runs beside the node (like blvm-payment). First intelligence task on the enhanced mempool overlay (`anti-fraud-circle` consumes `mempool-space`). Future Quay connector; regtest/signet only today. Does not receive mint till or vault scripts.",
    note:
      "Enable GitHub Pages on the repo if you want a dedicated docs URL on this card.",
  },
  {
    id: "blvm-selective-sync",
    name: "BLVM Selective Sync",
    tagline:
      "Commons module: registry-driven policy for IBD witness/OP_RETURN strip, P2P serve denylists, and on-demand GetData — payloads you flag are not kept on disk.",
    status: "production",
    githubUrl: "https://github.com/BTCDecoded/blvm-selective-sync",
    websiteUrl: "https://btcdecoded.org",
    docsUrl:
      "https://github.com/BTCDecoded/blvm-selective-sync/blob/main/docs/DESIGN.md",
    license: "MIT",
    quayFit:
      "Listed in BTCDecoded/blvm registry/modules.json; loads like blvm-payment. Useful beside Quay when boards want minimal archival without forking the node kernel.",
  },
  {
    id: "mining-harbor",
    name: "Mining harbor",
    tagline:
      "Quay overlay for desk-scale mining literacy: dual-controlled enrollments for Bitaxe-class hardware, Commons Pool membership, DATUM interop, and hosted-vendor linkage — with per-network device caps and coinbase sink pointers. Not a pool, not key custody, not hashrate for sale.",
    status: "alpha",
    githubUrl: "https://github.com/gilrobertsiii/Bitcoin_Quay/tree/main/quay",
    docsUrl:
      "https://github.com/gilrobertsiii/Bitcoin_Quay/blob/main/quay/MINING.md",
    license: "MIT",
    quayFit:
      "Lives in the quay/ crate: profile connectors mining-device, commons-pool, datum, and mining-vendor; [mining] caps; BYO, vault, or till script pointers in the evidence ledger. Operators wire upstream ckpool, Commons Pool, or DATUM separately.",
    note:
      "Credit-union profile defaults to zero mainnet Bitaxe devices; signet Commons Pool membership is the primary lab path today.",
  },
] as const;