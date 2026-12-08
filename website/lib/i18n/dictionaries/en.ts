import type { SiteDictionary } from "@/lib/i18n/types";
import {
  BREAKDOWN_FAQS,
  ECOSYSTEM_FAQS,
  GLOSSARY_TERMS,
  HOME_CONTENT,
  INDUSTRIES,
  INDUSTRIES_FAQS,
  NON_CERTIFICATION_NOTICE,
  OUT_OF_SCOPE,
  PROJECT_FAQS,
  REPO_MAP,
  SHARED_CONTROLS,
} from "@/lib/i18n/english-source";
import { DESCRIPTION, SITE_TAGLINE } from "@/lib/copy";

export const enDictionary: SiteDictionary = {
  locale: "en",
  siteTagline: SITE_TAGLINE,
  description: DESCRIPTION,
  nonCertificationNotice: NON_CERTIFICATION_NOTICE,
  difficultyLabels: {
    First: "First",
    Moderate: "Moderate",
    High: "High",
    "Very High": "Very High",
  },
  shell: {
    skipLink: "Skip to main content",
    wordmarkBitcoin: "BITCOIN",
    wordmarkQuay: "QUAY",
    nav: {
      home: "Home",
      industries: "Industries",
      project: "Project",
      ecosystem: "Ecosystem",
      breakdown: "Breakdown",
      contact: "Contact",
    },
    footBrand:
      "MIT License. Independent compliance fork of BTCDecoded/blvm. Pre-Alpha contributor access is invite-only; public open source at Alpha.",
    footNotice: NON_CERTIFICATION_NOTICE,
    footLinks: {
      industries: "Industries",
      project: "Project",
      ecosystem: "Ecosystem",
      breakdown: "Breakdown",
      contact: "Contact",
      commons: "The Bitcoin Commons",
      sitemap: "Sitemap",
      llms: "LLM Summary",
    },
  },
  switcher: {
    heroAriaLabel: "Site language editions",
    heroLabel: "13 languages",
    headerAriaLabel: "Choose language",
    headerMenuId: "header-lang-menu",
    footerAriaLabel: "Language directory",
  },
  breadcrumbs: {
    ariaLabel: "Breadcrumb",
    home: "Home",
  },
  faqSection: {
    kicker: "Questions & Answers",
    defaultHeading: "Common questions",
    defaultIntro:
      "Direct answers in plain English, aligned with our control-design documentation.",
  },
  routes: {
    home: {
      key: "home",
      path: "/",
      navLabel: "Home",
      title: "Bitcoin Quay — Open Controls for Sovereign Bitcoin",
      ogTitle:
        "Bitcoin behind institutional walls — open controls for sovereign Bitcoin",
      description: DESCRIPTION,
      keywords: [
        "Bitcoin Quay",
        "sovereign Bitcoin compliance",
        "open-source Bitcoin governance",
        "Bitcoin behind institutional walls",
        "BLVM compliance fork",
        "Bitcoin Commons fork",
        "credit union Bitcoin node",
        "CDFI Bitcoin infrastructure",
        "dual-control Bitcoin approvals",
      ],
      sitemapPriority: 1.0,
      changeFrequency: "weekly",
    },
    industries: {
      key: "industries",
      path: "/industries",
      navLabel: "Industries",
      title: "Industries & Certifications",
      ogTitle: "Nine high-compliance sectors on one open Bitcoin kernel",
      description:
        "Explore the nine regulated sectors Bitcoin Quay targets—starting with credit unions and CDFIs—plus control crosswalks for NCUA, SOC, FERPA, FinCEN, HIPAA, NERC CIP, FedRAMP, and CMMC. Control design only.",
      keywords: [
        "Bitcoin for credit unions",
        "CDFI Bitcoin infrastructure",
        "NCUA exam evidence Bitcoin node",
        "nonprofit Bitcoin governance",
        "education FERPA Bitcoin boundary",
        "MSB FinCEN Bitcoin compliance controls",
        "banking insurance Bitcoin dual control",
        "healthcare HIPAA Bitcoin control crosswalk",
        "energy NERC CIP Bitcoin governance",
        "government FedRAMP CMMC Bitcoin control mapping",
      ],
      sitemapPriority: 0.9,
      changeFrequency: "monthly",
    },
    project: {
      key: "project",
      path: "/project",
      navLabel: "Project",
      title: "The Project",
      ogTitle: "Why high-compliance Bitcoin software belongs in the open",
      description:
        "Why regulated Bitcoin controls should be open source, how the Bitcoin Quay repository tracks BTCDecoded/blvm under the MIT license, and how to join Pre-Alpha ahead of public Alpha.",
      keywords: [
        "open-source compliance software",
        "Rust Bitcoin compliance crate",
        "Bitcoin Commons BLVM fork",
        "dual-control audit log code",
        "MIT licensed Bitcoin compliance",
        "open-source financial exam evidence",
        "contribute to Bitcoin Quay",
      ],
      sitemapPriority: 0.85,
      changeFrequency: "monthly",
    },
    ecosystem: {
      key: "ecosystem",
      path: "/ecosystem",
      navLabel: "Ecosystem",
      title: "Ecosystem & core-query partners",
      ogTitle: "Discovery directory & core-query producers",
      description:
        "Curated directory of third-party tools and named core-query totals producers (including Galoy for the information-sharing beachhead). Discovery only — not the TOML integration allowlist or an endorsement.",
      keywords: [
        "Bitcoin Quay ecosystem",
        "core-query connector",
        "Galoy core-query",
        "credit union Bitcoin sidecars",
        "BLVM compliance integrations",
        "information sharing beachhead",
      ],
      sitemapPriority: 0.75,
      changeFrequency: "monthly",
    },
    breakdown: {
      key: "breakdown",
      path: "/breakdown",
      navLabel: "Breakdown",
      title: "Full Breakdown",
      ogTitle: "Node, Profiles, and SDK — full Bitcoin Quay technical breakdown",
      description:
        "Full architectural breakdown of Bitcoin Quay: Node kernel vs. TOML industry profiles vs. SDK apps, nine-sector difficulty rankings, framework crosswalk matrix, shared controls, hard refusals, and glossary.",
      keywords: [
        "maker checker Bitcoin governance",
        "append-only evidence log",
        "Bitcoin integration allowlist",
        "node profiles SDK architecture",
        "examiner read-only Bitcoin export",
        "SOC 1 SOC 2 Bitcoin crosswalk",
        "non-custodial Bitcoin compliance layer",
        "BLVM separate compliance process",
      ],
      sitemapPriority: 0.9,
      changeFrequency: "monthly",
    },
    contact: {
      key: "contact",
      path: "/contact",
      navLabel: "Contact",
      title: "Contact",
      ogTitle: "Contact Bitcoin Quay — CU/CDFI updates and Pre-Alpha invites",
      description:
        "Reach Bitcoin Quay by email for Credit Union and CDFI release updates, Pre-Alpha contributor invites, or institutional briefings. No form storage or member data.",
      keywords: [
        "Credit Union Bitcoin release updates",
        "CDFI Bitcoin pilot updates",
        "Bitcoin Quay contributor invite",
        "institutional Bitcoin briefing",
        "Bitcoin Quay contact",
      ],
      sitemapPriority: 0.6,
      changeFrequency: "monthly",
    },
  },
  constellation: {
    ariaLabel:
      "Target high-compliance sectors in rollout order, starting with Credit Unions and CDFIs",
    tag: "Rollout constellation",
    meta: "9 regulated sectors · #1 live testers ready",
    core: "BLVM + QUAY KERNEL",
    firstTierLabel: "First · live testers",
  },
  lexicon: {
    sectionAriaLabel: "Quay — dictionary entry",
    kicker: "Etymology & meaning",
    headword: "quay",
    pronunciationCue: 'pronounced "kee" (rhymes with key)',
    partOfSpeech: "noun · maritime",
    originNote: "Old French kai · Celtic cai",
    senseMaritimeTag: "maritime",
    senseMaritime:
      "A solid stone or concrete landing built along navigable water where vessels moor safely to load and discharge.",
    senseInstitutionalTag: "Bitcoin Quay",
    senseInstitutional:
      "The solid compliance landing where regulated institutions moor to the open Bitcoin network safely behind their own walls.",
    caption:
      "Open water stays upstream at The Bitcoin Commons (BTCDecoded/blvm); the quay is the inspectable harbor wall your board and examiners can verify.",
    institutionalDescription:
      "The solid compliance landing where regulated institutions moor to the open Bitcoin network safely behind their own walls.",
  },
  home: {
    hero: {
      kicker: HOME_CONTENT.hero.kicker,
      title: HOME_CONTENT.hero.title,
      subtitle: HOME_CONTENT.hero.subtitle,
      catchphrase: HOME_CONTENT.hero.catchphrase,
      ctaUsersLabel: HOME_CONTENT.hero.ctaUsers.label,
      ctaContributorsLabel: HOME_CONTENT.hero.ctaContributors.label,
    },
    helloWorld: HOME_CONTENT.helloWorld,
    sneakPeek: {
      kicker: HOME_CONTENT.sneakPeek.kicker,
      heading: HOME_CONTENT.sneakPeek.heading,
      body: HOME_CONTENT.sneakPeek.body,
      ctaLabel: HOME_CONTENT.sneakPeek.ctaLabel,
    },
    deeperDive: {
      kicker: HOME_CONTENT.deeperDive.kicker,
      heading: HOME_CONTENT.deeperDive.heading,
      intro: HOME_CONTENT.deeperDive.intro,
      orderNote: HOME_CONTENT.deeperDive.orderNote,
      layers: HOME_CONTENT.deeperDive.layers,
      ctaLabel: HOME_CONTENT.deeperDive.ctaLabel,
    },
    commonsStrip: HOME_CONTENT.commonsStrip,
    contribute: {
      kicker: HOME_CONTENT.contribute.kicker,
      heading: HOME_CONTENT.contribute.heading,
      body: HOME_CONTENT.contribute.body,
      ctaInviteLabel: HOME_CONTENT.contribute.ctaInviteLabel,
      ctaProjectLabel: HOME_CONTENT.contribute.ctaProjectLabel,
    },
  },
  industriesPage: {
    kicker: "For Institutions & Risk Teams",
    title: "Nine regulated sectors. One open compliance kernel.",
    lede:
      "This page is for operators, boards, compliance officers, and examiners who want to see how sovereign Bitcoin infrastructure can fit behind institutional walls. We are not selling software—every control profile is being designed in the open.",
    sectorsHeading: "Target sectors in rollout order",
    sectorsIntro:
      "Credit Unions and CDFIs always come first because live institutional testers are ready today. The remaining eight sectors follow in order of regulatory and operational difficulty.",
    sampleControlsHeading: "Sample control themes",
    crosswalkHeading: "Target crosswalk frameworks (design only)",
    difficultySuffix: "difficulty",
    faqHeading: "Questions about industries and crosswalks",
    faqIntro:
      "Plain-language answers on rollout order, non-custodial governance, and what a control crosswalk covers.",
    calloutTitle: "Ready to follow the Credit Union & CDFI rollout?",
    calloutBody:
      "Credit unions and CDFIs are proving the first profile right now. Reach out for release updates, or read the full technical breakdown and framework matrices.",
    calloutCuCta: "Credit union or CDFI executive? Email for updates",
    calloutBreakdownCta: "Read the full breakdown",
    breadcrumbCurrent: "Industries & Certifications",
  },
  projectPage: {
    kicker: "For Contributors & Builders",
    title: "Why compliance software belongs in the open.",
    lede:
      "Bitcoin works because anyone can verify the rules. Compliance controls around Bitcoin should work the same way—plain code that engineers, boards, and examiners can actually read and test.",
    reasonsHeading: "Three reasons we build this as open source",
    reasons: [
      {
        title: "No trust-me binaries",
        body:
          "If a compliance rule says a maker cannot approve their own change, anyone should be able to read the exact line of Rust and run the test that proves it.",
      },
      {
        title: "Exam replay",
        body:
          "Auditors care about repeatable evidence. Open schemas and append-only JSON logs let institutions show their work without vendor lock-in.",
      },
      {
        title: "Shared safety floor",
        body:
          "A credit union in Ohio and a rural hospital share 80% of the same governance needs. Building one audited kernel beats reinventing closed wrappers nine times.",
      },
    ],
    layoutHeading: "How the repository is laid out",
    layoutIntroBeforeLink: "Quay tracks upstream",
    layoutIntroAfterLink:
      "and keeps Quay's own code isolated in clean directories so upstream node upgrades stay simple.",
    tablePath: "Path",
    tableRole: "Role",
    tableDetails: "What lives there",
    upstreamNote:
      "Upstream rule: Quay merges upstream BLVM release tags and drops local path overrides so crates build cleanly from crates.io. We never push fork code back to BTCDecoded remotes.",
    contributeKicker: "Contributor Access",
    contributeTitle: "Invite-only in Pre-Alpha. Public open source at Alpha.",
    contributeBody:
      "Right now we are working in an invite-only Pre-Alpha while live credit union testers review the first profile. At Alpha release, the full project opens for public MIT contributions.",
    contributeAreasHeading: "Good first areas once Alpha opens (or during Pre-Alpha)",
    contributeAreas: [
      "Rust kernel & tests (quay/): strengthening dual-control invariants, evidence export checks, and refusal tests.",
      "Industry profiles (quay/profiles/): drafting clean TOML crosswalks for Nonprofits, Education, MSB, Banking, Healthcare, Energy, Civil Gov, and Military.",
      "SDK & workflow tools: read-only examiner exporters, allowlisted connector adapters, and operator UX.",
      "Plain-language documentation: translating regulatory criteria into clear, testable engineering guides.",
    ],
    contributeInviteCta: "Request a Pre-Alpha invite",
    contributeBreakdownCta: "Read the full technical breakdown",
    contributeEcosystemCta: "Browse ecosystem listings",
    securityHeading: "Security reporting",
    securityBodyBeforeContact:
      "Report vulnerabilities in Quay-authored code (quay/ or website/) privately to the Bitcoin Quay maintainers via GitHub private vulnerability reporting or our",
    securityBodyAfterContact:
      "Consensus, P2P, or node bugs in upstream BLVM belong directly with",
    securityCommonsLink: "Bitcoin Commons Security",
    faqHeading: "Questions about the open-source project",
    faqIntro:
      "How Bitcoin Quay stays aligned with upstream Bitcoin Commons and how Pre-Alpha contributors can get involved.",
    breadcrumbCurrent: "The Project",
  },
  breakdownPage: {
    kicker: "Full Project Breakdown",
    title: "How Bitcoin Quay splits the node, the rules, and the apps.",
    lede:
      "A complete, plain-language map of what every regulated institution shares at the node level, what stays modular per industry, and which framework crosswalks we are designing toward.",
    archHeading: "1. Architecture: Node, Profiles, and SDK",
    archIntro:
      "Instead of building nine separate forks for nine industries, Quay separates the universal mechanics from the industry-specific rules and human workflows.",
    archFigureAria:
      "Three-layer Bitcoin Quay architecture: Node kernel, Industry Profiles, and SDK applications",
    archSdkBadge: "Layer 3 · Modular Apps",
    archSdkTitle: "SDK Applications (Human Workflows & Adapters)",
    archSdkChips: [
      "Operator Console",
      "LSP / Rail Selection",
      "Exam Binder Exporter",
      "Allowlisted Connectors",
    ],
    archSdkNote:
      "Talks only through the kernel allowlist. Never touches raw keys or bypass paths.",
    archConnectorProfiles: "↑ reads rules & submits intents ↓",
    archProfilesBadge: "Layer 2 · Industry Packs",
    archProfilesTitle: "Profiles & Crosswalk Configs (TOML)",
    archProfilesNote:
      "Swaps in sector connectors, masking rules, and auditor criteria. Rejects attestation = true at load time.",
    archConnectorNode: "↑ configures kernel behavior ↓",
    archNodeBadge: "Layer 1 · Shared Kernel",
    archNodeTitle: "Upstream BLVM Node + Quay Compliance Process",
    archNodeChips: [
      "BLVM Consensus (Upstream)",
      "Dual Control Engine",
      "Append-Only Evidence",
      "Allowlist Gate",
      "Examiner Export",
      "Hard Refusals",
    ],
    archNodeNoteBefore: "Consensus stays upstream at",
    archNodeNoteAfter:
      ". Quay runs as a separate process—never patched into consensus.",
    archNodeCommonsLink: "The Bitcoin Commons",
    industriesHeading: "2. Target industries ranked by difficulty",
    industriesIntro:
      "Credit Unions & CDFIs always sit at #1 because live institutional testers are ready right now. From there, complexity climbs as data sensitivity, multi-agency oversight, and critical-infrastructure rules stack up.",
    tableOrder: "Order",
    tableSector: "Sector",
    tableMeter: "Difficulty meter",
    tableStatus: "Status",
    tableWhy: "Why behind their own walls",
    industriesTableCaption:
      "Nine regulated sectors targeted by Bitcoin Quay ranked by rollout order and difficulty",
    meterAriaTemplate: "Difficulty {score} out of 9",
    matrixHeading: "3. Certification & framework crosswalk targets",
    matrixIntro:
      "Every cell below describes control-design crosswalks (mapping Quay's controls to criteria an auditor already knows how to test). Loading a profile never certifies an institution—formal certification always happens between the organization and its independent auditor.",
    matrixTableCaption:
      "Control-design crosswalk targets across financial, privacy, public sector, and critical infrastructure frameworks",
    matrixColSector: "Sector",
    matrixColFinancial: "Financial / Audit",
    matrixColPrivacy: "Privacy / Data Boundary",
    matrixColPublic: "Public Sector / Defense",
    matrixColCritical: "Critical Infrastructure",
    controlsHeading: "4. Shared node-level controls",
    controlsIntro:
      "No matter the industry, the Quay kernel enforces these five core rules the same way every time.",
    controlsTableCaption:
      "Five shared node-level governance controls enforced by the Quay kernel",
    controlsColName: "Control",
    controlsColDoes: "What the code enforces",
    controlsColMatters: "Why examiners care",
    outOfScopeHeading: "5. What Quay refuses by design (out of scope)",
    outOfScopeIntro:
      "Good compliance software is defined as much by what it refuses to touch as by what it allows.",
    glossaryKicker: "Plain-English Definitions",
    glossaryHeading: "6. Compliance & architecture glossary",
    glossaryIntro:
      "Short, jargon-free definitions for the core terms used across Bitcoin Quay's code and profile files.",
    faqHeading: "Technical & governance questions",
    faqIntro:
      "Straight answers on how the Node, Profiles, and SDK split works in practice.",
    calloutTitle: "Want to help build this—or test it at your institution?",
    calloutBody:
      "Join the Pre-Alpha contributor invite list or sign up for Credit Union and CDFI release updates.",
    calloutInviteCta: "Request Pre-Alpha contributor invite",
    calloutCuCta: "CU / CDFI executive release updates",
    calloutProjectCta: "Explore the project",
    breadcrumbCurrent: "Full Breakdown",
    techArticleHeadline: "How Bitcoin Quay splits the node, the rules, and the apps",
    techArticleProficiency: "Beginner to Institutional Architect",
    glossarySetName: "Bitcoin Quay Plain-English Compliance Glossary",
  },
  ecosystemPage: {
    kicker: "Ecosystem",
    title: "Projects that moor beside Quay.",
    lede:
      "A small, curated catalog of separate open-source tools and sites — each with its own repo, license, and release cadence. These listings help builders discover fit; they are not endorsements, warranties, or exam evidence.",
    catalogHeading: "Directory",
    catalogIntro:
      "Want your repo listed? Open a pull request on the Bitcoin Quay website with a row in lib/ecosystem-listings.ts — include GitHub URL, license, status, and a one-line Quay fit statement.",
    allowlistNote:
      "Separate from quay/profiles integration allowlists: a listing here does not authorize a connector in your node profile.",
    linkGitHub: "GitHub",
    linkWebsite: "Website",
    linkDocs: "Docs",
    labelLicense: "License",
    labelQuayFit: "How it fits Quay",
    statusLabels: {
      "pre-alpha": "Pre-Alpha",
      alpha: "Alpha",
      evaluation: "Evaluation",
      production: "Production",
    },
    breadcrumbCurrent: "Ecosystem",
    emptyState: "No public listings yet — check back after Alpha.",
    faqHeading: "Ecosystem & integration questions",
    faqIntro:
      "How the public directory relates to profile allowlists and the Galoy core-query information-sharing beachhead.",
  },
  contactPage: {
    kicker: "Contact",
    title: "Get in touch with Bitcoin Quay.",
    lede:
      "This site does not collect forms or store member data. Pick the email option that fits what you need—your mail app will open with a ready subject line.",
    cuCardTitle: "Credit Union & CDFI executives",
    cuCardBody:
      "Get release updates as we test and harden our first institutional profile.",
    cuCardCta: "Request release updates",
    contributorCardTitle: "Pre-Alpha contributors",
    contributorCardBody:
      "Ask for an invite to the pre-alpha repository before public Alpha opens.",
    contributorCardCta: "Request contributor invite",
    generalCardTitle: "Briefings & general questions",
    generalCardBody:
      "Questions about our open-source roadmap, industry crosswalks, or fork policy.",
    generalCardCta: "Email the team",
    breadcrumbCurrent: "Contact",
  },
  notFound: {
    title: "Harbor not found",
    body: "That page is not on this chart. Return to the main quay or choose another language edition.",
    homeCta: "Back to home",
  },
  industries: INDUSTRIES,
  sharedControls: SHARED_CONTROLS,
  outOfScope: OUT_OF_SCOPE,
  repoMap: REPO_MAP,
  faqs: {
    industries: INDUSTRIES_FAQS,
    project: PROJECT_FAQS,
    breakdown: BREAKDOWN_FAQS,
    ecosystem: ECOSYSTEM_FAQS,
  },
  glossaryTerms: [
    {
      slug: "quay",
      term: "Quay",
      definition:
        "A solid landing along navigable water—and, in Bitcoin Quay, the inspectable compliance wall where regulated institutions moor to sovereign Bitcoin behind their own walls.",
    },
    ...GLOSSARY_TERMS,
  ],
  mailto: {
    cuUpdates: {
      subject: "Bitcoin Quay — Credit Union / CDFI Release Updates",
      body:
        "Hello Bitcoin Quay team,\n\nI am a Credit Union or CDFI leader interested in release updates as the project moves toward Alpha.\n\nOrganization:\nRole:\n",
    },
    contributeInvite: {
      subject: "Bitcoin Quay — Pre-Alpha Contributor Invite Request",
      body:
        "Hello Bitcoin Quay team,\n\nI would like to request an invite to the pre-alpha repository.\n\nGitHub handle:\nBackground / area of interest (Rust kernel, compliance profiles, SDK, docs):\n",
    },
    general: {
      subject: "Bitcoin Quay — Question or Briefing",
      body: "Hello Bitcoin Quay team,\n\n",
    },
  },
  ogCard: {
    badge: "MIT · BLVM FORK",
    headline: "Bitcoin behind institutional walls.",
    subheadline:
      "Open-source dual control, append-only evidence, and allowlists for 9 regulated sectors—starting with Credit Unions & CDFIs.",
    nonCertShort: "Control design only (not a certification)",
    footerLeft: "Bitcoin Quay · Control design only (not a certification)",
    domain: "bitcoinquay.com",
  },
  llms: {
    missionHeading: "Mission in plain language",
    missionBody:
      "Bitcoin Quay is an open-source mission—not a commercial SaaS pitch. It gives regulated institutions inspectable, free tools to run Bitcoin sovereignly behind their own walls using dual control, append-only evidence logs, and strict integration allowlists.",
    architectureHeading: "Modular architecture (Node, Profiles, SDK)",
    sectorsHeading: "Target industries in rollout order",
    pagesHeading: "Canonical pages",
    resourcesHeading: "Machine-readable resources",
    multilingualHeading: "Multilingual editions",
    doNotCiteHeading: "Do not cite as",
    doNotCiteItems: [
      "A SOC, PCI, NACHA, HIPAA, FERPA, FedRAMP, or CMMC certification",
      "A custodial wallet, key storage, or freeform send product",
      "A product that stores PANs or generates ACH files",
      "An ecosystem directory listing as an authorized profile connector or a shared ISO/SOC attestation with a named vendor",
    ],
    quayLexiconLine:
      'Quay (/kiː/, pronounced "kee") — maritime landing and institutional Bitcoin compliance docking point.',
  },
  jsonLd: {
    organizationKnowsAbout: [
      "Sovereign Bitcoin full node operations",
      "Bitcoin Commons BLVM fork",
      "Credit union and CDFI Bitcoin compliance controls",
      "Dual-control maker/checker governance",
      "Append-only compliance evidence logs",
      "Integration allowlists",
      "NCUA and FFIEC exam evidence design",
      "SOC 1 and SOC 2 control crosswalks",
      "HIPAA, FERPA, NERC CIP, FedRAMP, and CMMC control mapping",
    ],
    softwareDescription:
      "Open-source MIT compliance fork of BTCDecoded/blvm providing a separate Rust compliance kernel for dual control, append-only evidence logs, integration allowlists, examiner read-only exports, and hard safety refusals (no key custody, freeform wallet sends, PAN storage, or ACH file generation).",
    softwareKeywords:
      "Bitcoin, BLVM, Bitcoin Commons, compliance controls, dual control, maker checker, append-only evidence, credit union, CDFI, Rust",
    contactInstitutional: "institutional updates",
    contactSecurity: "security",
    industryListName: "Bitcoin Quay target regulated industries in rollout order",
  },
};