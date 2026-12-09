import {
  CONTACT_EMAIL,
  MIT_LICENSE_URL,
  QUAY_REPO_URL,
  SITE_DATE_MODIFIED,
  SITE_DATE_PUBLISHED,
  SITE_NAME,
  SITE_URL,
  UPSTREAM_REPO_URL,
  absoluteUrl,
} from "@/lib/copy";
import {
  ECOSYSTEM_LISTINGS,
  ecosystemListingsInLaneOrder,
} from "@/lib/ecosystem-listings";
import { getDictionary } from "@/lib/i18n";
import type { Locale } from "@/lib/i18n/locales";
import {
  AVAILABLE_LANGUAGE_TAGS,
  LOCALE_META,
} from "@/lib/i18n/locales";
import { localizePath } from "@/lib/i18n/paths";
import type { FaqItem } from "@/lib/i18n/types";

type JsonLdNode = Record<string, unknown>;

const ORG_ID = `${SITE_URL}/#organization`;
const WEBSITE_ID = `${SITE_URL}/#website`;
const SOFTWARE_ID = `${SITE_URL}/#software`;

function organizationNode(locale: Locale): JsonLdNode {
  const dict = getDictionary(locale);
  return {
    "@type": "Organization",
    "@id": ORG_ID,
    name: SITE_NAME,
    url: SITE_URL,
    logo: {
      "@type": "ImageObject",
      url: absoluteUrl("/apple-icon"),
      width: 180,
      height: 180,
    },
    description: dict.description,
    email: CONTACT_EMAIL,
    areaServed: {
      "@type": "Country",
      name: "United States",
    },
    contactPoint: [
      {
        "@type": "ContactPoint",
        contactType: dict.jsonLd.contactInstitutional,
        email: CONTACT_EMAIL,
        url: absoluteUrl(localizePath("/contact", locale)),
        areaServed: "US",
        availableLanguage: AVAILABLE_LANGUAGE_TAGS,
      },
      {
        "@type": "ContactPoint",
        contactType: dict.jsonLd.contactSecurity,
        email: CONTACT_EMAIL,
        url: absoluteUrl(`${localizePath("/project", locale)}#security`),
        availableLanguage: AVAILABLE_LANGUAGE_TAGS,
      },
    ],
    knowsAbout: [...dict.jsonLd.organizationKnowsAbout],
  };
}

function websiteNode(locale: Locale): JsonLdNode {
  const dict = getDictionary(locale);
  return {
    "@type": "WebSite",
    "@id": WEBSITE_ID,
    url: SITE_URL,
    name: SITE_NAME,
    description: dict.siteTagline,
    publisher: { "@id": ORG_ID },
    inLanguage: LOCALE_META[locale].htmlLang,
  };
}

function softwareSourceCodeNode(locale: Locale): JsonLdNode {
  const dict = getDictionary(locale);
  return {
    "@type": "SoftwareSourceCode",
    "@id": SOFTWARE_ID,
    name: SITE_NAME,
    description: dict.jsonLd.softwareDescription,
    programmingLanguage: "Rust",
    runtimePlatform: "Linux, macOS, Windows (separate process alongside BLVM)",
    license: MIT_LICENSE_URL,
    codeRepository: QUAY_REPO_URL,
    isBasedOn: UPSTREAM_REPO_URL,
    isAccessibleForFree: true,
    url: absoluteUrl(localizePath("/project", locale)),
    author: { "@id": ORG_ID },
    maintainer: { "@id": ORG_ID },
    keywords: dict.jsonLd.softwareKeywords,
  };
}

function breadcrumbNode(
  crumbs: readonly { name: string; path: string }[],
  id: string,
): JsonLdNode {
  return {
    "@type": "BreadcrumbList",
    "@id": id,
    itemListElement: crumbs.map((crumb, index) => ({
      "@type": "ListItem",
      position: index + 1,
      name: crumb.name,
      item: absoluteUrl(crumb.path),
    })),
  };
}

function industryItemListNode(locale: Locale, id: string): JsonLdNode {
  const dict = getDictionary(locale);
  return {
    "@type": "ItemList",
    "@id": id,
    name: dict.jsonLd.industryListName,
    numberOfItems: dict.industries.length,
    itemListOrder: "https://schema.org/ItemListOrderAscending",
    itemListElement: dict.industries.map((sector) => ({
      "@type": "ListItem",
      position: sector.rank,
      name: sector.name,
      description: sector.whyBehindTheWall,
      url: absoluteUrl(`${localizePath("/industries", locale)}#${sector.slug}`),
    })),
  };
}

function faqPageNode(id: string, faqs: readonly FaqItem[]): JsonLdNode {
  return {
    "@type": "FAQPage",
    "@id": id,
    mainEntity: faqs.map((faq) => ({
      "@type": "Question",
      name: faq.question,
      acceptedAnswer: {
        "@type": "Answer",
        text: faq.answer,
      },
    })),
  };
}

function quayDefinedTermNode(locale: Locale, pageUrl: string): JsonLdNode {
  const dict = getDictionary(locale);
  return {
    "@type": "DefinedTerm",
    "@id": `${pageUrl}#quay-term`,
    name: "Quay",
    termCode: "/kiː/",
    inLanguage: LOCALE_META[locale].htmlLang,
    description: `${dict.lexicon.senseMaritime} ${dict.lexicon.senseInstitutional}`,
    url: pageUrl,
  };
}

function glossaryNode(locale: Locale): JsonLdNode {
  const dict = getDictionary(locale);
  const url = absoluteUrl(`${localizePath("/breakdown", locale)}#glossary`);
  return {
    "@type": "DefinedTermSet",
    "@id": `${url}-set`,
    name: dict.breakdownPage.glossarySetName,
    url,
    inDefinedTermSet: url,
    hasDefinedTerm: dict.glossaryTerms.map((item) => ({
      "@type": "DefinedTerm",
      "@id": absoluteUrl(
        `${localizePath("/breakdown", locale)}#term-${item.slug}`,
      ),
      name: item.term,
      description: item.definition,
      url: absoluteUrl(
        `${localizePath("/breakdown", locale)}#term-${item.slug}`,
      ),
    })),
  };
}

export function homeJsonLd(locale: Locale): JsonLdNode {
  const dict = getDictionary(locale);
  const config = dict.routes.home;
  const url = absoluteUrl(localizePath("/", locale));
  return {
    "@context": "https://schema.org",
    "@graph": [
      organizationNode(locale),
      websiteNode(locale),
      softwareSourceCodeNode(locale),
      {
        "@type": "WebPage",
        "@id": `${url}#webpage`,
        url,
        name: config.title,
        description: config.description,
        isPartOf: { "@id": WEBSITE_ID },
        about: { "@id": SOFTWARE_ID },
        publisher: { "@id": ORG_ID },
        datePublished: SITE_DATE_PUBLISHED,
        dateModified: SITE_DATE_MODIFIED,
        inLanguage: LOCALE_META[locale].htmlLang,
      },
      industryItemListNode(locale, `${url}#target-sectors`),
      quayDefinedTermNode(locale, url),
    ],
  };
}

export function industriesJsonLd(locale: Locale): JsonLdNode {
  const dict = getDictionary(locale);
  const config = dict.routes.industries;
  const url = absoluteUrl(localizePath("/industries", locale));
  return {
    "@context": "https://schema.org",
    "@graph": [
      organizationNode(locale),
      websiteNode(locale),
      {
        "@type": "CollectionPage",
        "@id": `${url}#webpage`,
        url,
        name: config.title,
        description: config.description,
        isPartOf: { "@id": WEBSITE_ID },
        about: { "@id": SOFTWARE_ID },
        datePublished: SITE_DATE_PUBLISHED,
        dateModified: SITE_DATE_MODIFIED,
        inLanguage: LOCALE_META[locale].htmlLang,
      },
      breadcrumbNode(
        [
          {
            name: dict.breadcrumbs.home,
            path: localizePath("/", locale),
          },
          {
            name: dict.industriesPage.breadcrumbCurrent,
            path: localizePath("/industries", locale),
          },
        ],
        `${url}#breadcrumb`,
      ),
      industryItemListNode(locale, `${url}#sector-list`),
      faqPageNode(`${url}#faq`, dict.faqs.industries),
    ],
  };
}

export function projectJsonLd(locale: Locale): JsonLdNode {
  const dict = getDictionary(locale);
  const config = dict.routes.project;
  const url = absoluteUrl(localizePath("/project", locale));
  return {
    "@context": "https://schema.org",
    "@graph": [
      organizationNode(locale),
      websiteNode(locale),
      softwareSourceCodeNode(locale),
      {
        "@type": "AboutPage",
        "@id": `${url}#webpage`,
        url,
        name: config.title,
        description: config.description,
        isPartOf: { "@id": WEBSITE_ID },
        about: { "@id": SOFTWARE_ID },
        datePublished: SITE_DATE_PUBLISHED,
        dateModified: SITE_DATE_MODIFIED,
        inLanguage: LOCALE_META[locale].htmlLang,
      },
      breadcrumbNode(
        [
          {
            name: dict.breadcrumbs.home,
            path: localizePath("/", locale),
          },
          {
            name: dict.projectPage.breadcrumbCurrent,
            path: localizePath("/project", locale),
          },
        ],
        `${url}#breadcrumb`,
      ),
      faqPageNode(`${url}#faq`, dict.faqs.project),
    ],
  };
}

export function breakdownJsonLd(locale: Locale): JsonLdNode {
  const dict = getDictionary(locale);
  const config = dict.routes.breakdown;
  const url = absoluteUrl(localizePath("/breakdown", locale));
  return {
    "@context": "https://schema.org",
    "@graph": [
      organizationNode(locale),
      websiteNode(locale),
      softwareSourceCodeNode(locale),
      {
        "@type": "TechArticle",
        "@id": `${url}#article`,
        url,
        headline: dict.breakdownPage.techArticleHeadline,
        description: config.description,
        author: { "@id": ORG_ID },
        publisher: { "@id": ORG_ID },
        isPartOf: { "@id": WEBSITE_ID },
        about: { "@id": SOFTWARE_ID },
        datePublished: SITE_DATE_PUBLISHED,
        dateModified: SITE_DATE_MODIFIED,
        inLanguage: LOCALE_META[locale].htmlLang,
        proficiencyLevel: dict.breakdownPage.techArticleProficiency,
      },
      breadcrumbNode(
        [
          {
            name: dict.breadcrumbs.home,
            path: localizePath("/", locale),
          },
          {
            name: dict.breakdownPage.breadcrumbCurrent,
            path: localizePath("/breakdown", locale),
          },
        ],
        `${url}#breadcrumb`,
      ),
      glossaryNode(locale),
      faqPageNode(`${url}#faq`, dict.faqs.breakdown),
    ],
  };
}

function ecosystemItemListNode(id: string): JsonLdNode {
  return {
    "@type": "ItemList",
    "@id": id,
    name: "Bitcoin Quay ecosystem directory listings",
    numberOfItems: ECOSYSTEM_LISTINGS.length,
    itemListOrder: "https://schema.org/ItemListUnordered",
    itemListElement: ecosystemListingsInLaneOrder().map((listing, index) => ({
      "@type": "ListItem",
      position: index + 1,
      name: listing.name,
      item: {
        "@type": "SoftwareApplication",
        name: listing.name,
        description: listing.quayFit,
        applicationCategory: "FinanceApplication",
        softwareVersion: listing.status,
        license: listing.license,
        url: listing.websiteUrl ?? listing.githubUrl ?? listing.docsUrl,
      },
    })),
  };
}

export function ecosystemJsonLd(locale: Locale): JsonLdNode {
  const dict = getDictionary(locale);
  const config = dict.routes.ecosystem;
  const url = absoluteUrl(localizePath("/ecosystem", locale));
  return {
    "@context": "https://schema.org",
    "@graph": [
      organizationNode(locale),
      websiteNode(locale),
      softwareSourceCodeNode(locale),
      {
        "@type": "CollectionPage",
        "@id": `${url}#webpage`,
        url,
        name: config.title,
        description: config.description,
        isPartOf: { "@id": WEBSITE_ID },
        about: { "@id": SOFTWARE_ID },
        datePublished: SITE_DATE_PUBLISHED,
        dateModified: SITE_DATE_MODIFIED,
        inLanguage: LOCALE_META[locale].htmlLang,
      },
      breadcrumbNode(
        [
          {
            name: dict.breadcrumbs.home,
            path: localizePath("/", locale),
          },
          {
            name: dict.ecosystemPage.breadcrumbCurrent,
            path: localizePath("/ecosystem", locale),
          },
        ],
        `${url}#breadcrumb`,
      ),
      ecosystemItemListNode(`${url}#ecosystem-listings`),
      faqPageNode(`${url}#faq`, dict.faqs.ecosystem),
    ],
  };
}

export function contactJsonLd(locale: Locale): JsonLdNode {
  const dict = getDictionary(locale);
  const config = dict.routes.contact;
  const url = absoluteUrl(localizePath("/contact", locale));
  return {
    "@context": "https://schema.org",
    "@graph": [
      organizationNode(locale),
      websiteNode(locale),
      {
        "@type": "ContactPage",
        "@id": `${url}#webpage`,
        url,
        name: config.title,
        description: config.description,
        isPartOf: { "@id": WEBSITE_ID },
        about: { "@id": ORG_ID },
        datePublished: SITE_DATE_PUBLISHED,
        dateModified: SITE_DATE_MODIFIED,
        inLanguage: LOCALE_META[locale].htmlLang,
      },
      breadcrumbNode(
        [
          {
            name: dict.breadcrumbs.home,
            path: localizePath("/", locale),
          },
          {
            name: dict.contactPage.breadcrumbCurrent,
            path: localizePath("/contact", locale),
          },
        ],
        `${url}#breadcrumb`,
      ),
    ],
  };
}