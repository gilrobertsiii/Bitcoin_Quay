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
      "A listing here does not authorize the connector. No sidecar ships in this tree. The Cashu API stays desk-only. Lab mint remains on regtest/signet.",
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