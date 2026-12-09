import type { Locale } from "@/lib/i18n/locales";

export type DifficultyTier = "First" | "Moderate" | "High" | "Very High";

export type RouteKey =
  | "home"
  | "industries"
  | "project"
  | "ecosystem"
  | "breakdown"
  | "contact";

export type EcosystemListingStatus =
  | "pre-alpha"
  | "alpha"
  | "evaluation"
  | "production";

export type FaqItem = {
  question: string;
  answer: string;
};

export type GlossaryTerm = {
  slug: string;
  term: string;
  definition: string;
};

export type IndustrySector = {
  rank: number;
  slug: string;
  name: string;
  shortName: string;
  difficulty: DifficultyTier;
  difficultyScore: number;
  readiness: string;
  whyBehindTheWall: string;
  controlThemes: string[];
  targetFrameworks: string[];
  matrix: {
    financial: string;
    privacy: string;
    publicSector: string;
    criticalInfra: string;
  };
};

export type RouteSeo = {
  key: RouteKey;
  path: string;
  navLabel: string;
  title: string;
  ogTitle: string;
  description: string;
  keywords: readonly string[];
  sitemapPriority: number;
  changeFrequency: "weekly" | "monthly";
};

export type SiteDictionary = {
  locale: Locale;
  siteTagline: string;
  description: string;
  nonCertificationNotice: string;
  difficultyLabels: Record<DifficultyTier, string>;
  shell: {
    skipLink: string;
    wordmarkBitcoin: string;
    wordmarkQuay: string;
    nav: {
      home: string;
      industries: string;
      project: string;
      ecosystem: string;
      breakdown: string;
      contact: string;
    };
    footBrand: string;
    footNotice: string;
    footLinks: {
      industries: string;
      project: string;
      ecosystem: string;
      breakdown: string;
      contact: string;
      commons: string;
      sitemap: string;
      llms: string;
    };
  };
  switcher: {
    heroAriaLabel: string;
    heroLabel: string;
    headerAriaLabel: string;
    headerMenuId: string;
    footerAriaLabel: string;
  };
  breadcrumbs: {
    ariaLabel: string;
    home: string;
  };
  faqSection: {
    kicker: string;
    defaultHeading: string;
    defaultIntro: string;
  };
  routes: Record<RouteKey, RouteSeo>;
  constellation: {
    ariaLabel: string;
    tag: string;
    meta: string;
    core: string;
    firstTierLabel: string;
  };
  lexicon: {
    sectionAriaLabel: string;
    kicker: string;
    headword: string;
    pronunciationCue: string;
    partOfSpeech: string;
    originNote: string;
    senseMaritimeTag: string;
    senseMaritime: string;
    senseInstitutionalTag: string;
    senseInstitutional: string;
    caption: string;
    institutionalDescription: string;
  };
  home: {
    hero: {
      kicker: string;
      title: string;
      subtitle: string;
      catchphrase: string;
      ctaUsersLabel: string;
      ctaContributorsLabel: string;
    };
    helloWorld: {
      kicker: string;
      heading: string;
      paragraphs: readonly string[];
      peekAhead: string;
    };
    sneakPeek: {
      kicker: string;
      heading: string;
      body: string;
      ctaLabel: string;
    };
    deeperDive: {
      kicker: string;
      heading: string;
      intro: string;
      orderNote: string;
      layers: readonly { name: string; gloss: string }[];
      ctaLabel: string;
    };
    commonsStrip: {
      kicker: string;
      heading: string;
      paragraph: string;
      ctaLabel: string;
    };
    contribute: {
      kicker: string;
      heading: string;
      body: string;
      ctaInviteLabel: string;
      ctaProjectLabel: string;
    };
  };
  industriesPage: {
    kicker: string;
    title: string;
    lede: string;
    sectorsHeading: string;
    sectorsIntro: string;
    sampleControlsHeading: string;
    crosswalkHeading: string;
    difficultySuffix: string;
    faqHeading: string;
    faqIntro: string;
    calloutTitle: string;
    calloutBody: string;
    calloutCuCta: string;
    calloutBreakdownCta: string;
    breadcrumbCurrent: string;
  };
  projectPage: {
    kicker: string;
    title: string;
    lede: string;
    reasonsHeading: string;
    reasons: readonly { title: string; body: string }[];
    layoutHeading: string;
    layoutIntroBeforeLink: string;
    layoutIntroAfterLink: string;
    tablePath: string;
    tableRole: string;
    tableDetails: string;
    upstreamNote: string;
    contributeKicker: string;
    contributeTitle: string;
    contributeBody: string;
    contributeAreasHeading: string;
    contributeAreas: readonly string[];
    contributeInviteCta: string;
    contributeBreakdownCta: string;
    contributeEcosystemCta: string;
    securityHeading: string;
    securityBodyBeforeContact: string;
    securityBodyAfterContact: string;
    securityCommonsLink: string;
    faqHeading: string;
    faqIntro: string;
    breadcrumbCurrent: string;
  };
  ecosystemPage: {
    kicker: string;
    title: string;
    lede: string;
    catalogHeading: string;
    catalogIntro: string;
    allowlistNote: string;
    linkGitHub: string;
    linkWebsite: string;
    linkDocs: string;
    labelLicense: string;
    labelQuayFit: string;
    statusLabels: Record<EcosystemListingStatus, string>;
    breadcrumbCurrent: string;
    emptyState: string;
    faqHeading: string;
    faqIntro: string;
    listingsEnglishOnly?: string;
  };
  breakdownPage: {
    kicker: string;
    title: string;
    lede: string;
    archHeading: string;
    archIntro: string;
    archFigureAria: string;
    archSdkBadge: string;
    archSdkTitle: string;
    archSdkChips: readonly string[];
    archSdkNote: string;
    archConnectorProfiles: string;
    archProfilesBadge: string;
    archProfilesTitle: string;
    archProfilesNote: string;
    archConnectorNode: string;
    archNodeBadge: string;
    archNodeTitle: string;
    archNodeChips: readonly string[];
    archNodeNoteBefore: string;
    archNodeNoteAfter: string;
    archNodeCommonsLink: string;
    industriesHeading: string;
    industriesIntro: string;
    tableOrder: string;
    tableSector: string;
    tableMeter: string;
    tableStatus: string;
    tableWhy: string;
    industriesTableCaption: string;
    meterAriaTemplate: string;
    matrixHeading: string;
    matrixIntro: string;
    matrixTableCaption: string;
    matrixColSector: string;
    matrixColFinancial: string;
    matrixColPrivacy: string;
    matrixColPublic: string;
    matrixColCritical: string;
    controlsHeading: string;
    controlsIntro: string;
    controlsTableCaption: string;
    controlsColName: string;
    controlsColDoes: string;
    controlsColMatters: string;
    outOfScopeHeading: string;
    outOfScopeIntro: string;
    glossaryKicker: string;
    glossaryHeading: string;
    glossaryIntro: string;
    faqHeading: string;
    faqIntro: string;
    calloutTitle: string;
    calloutBody: string;
    calloutInviteCta: string;
    calloutCuCta: string;
    calloutProjectCta: string;
    breadcrumbCurrent: string;
    techArticleHeadline: string;
    techArticleProficiency: string;
    glossarySetName: string;
  };
  contactPage: {
    kicker: string;
    title: string;
    lede: string;
    cuCardTitle: string;
    cuCardBody: string;
    cuCardCta: string;
    contributorCardTitle: string;
    contributorCardBody: string;
    contributorCardCta: string;
    generalCardTitle: string;
    generalCardBody: string;
    generalCardCta: string;
    breadcrumbCurrent: string;
  };
  notFound: {
    title: string;
    body: string;
    homeCta: string;
  };
  industries: readonly IndustrySector[];
  sharedControls: readonly {
    name: string;
    whatItDoes: string;
    whyItMatters: string;
  }[];
  outOfScope: readonly { item: string; reason: string }[];
  repoMap: readonly { path: string; role: string; details: string }[];
  faqs: {
    industries: readonly FaqItem[];
    project: readonly FaqItem[];
    breakdown: readonly FaqItem[];
    ecosystem: readonly FaqItem[];
  };
  glossaryTerms: readonly GlossaryTerm[];
  mailto: {
    cuUpdates: { subject: string; body: string };
    contributeInvite: { subject: string; body: string };
    general: { subject: string; body: string };
  };
  ogCard: {
    badge: string;
    headline: string;
    subheadline: string;
    nonCertShort: string;
    footerLeft: string;
    domain: string;
  };
  llms: {
    missionHeading: string;
    missionBody: string;
    architectureHeading: string;
    sectorsHeading: string;
    pagesHeading: string;
    resourcesHeading: string;
    multilingualHeading: string;
    doNotCiteHeading: string;
    doNotCiteItems: readonly string[];
    quayLexiconLine: string;
  };
  jsonLd: {
    organizationKnowsAbout: readonly string[];
    softwareDescription: string;
    softwareKeywords: string;
    contactInstitutional: string;
    contactSecurity: string;
    industryListName: string;
  };
};