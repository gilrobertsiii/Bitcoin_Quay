import {
  COMMONS_SECURITY_URL,
  COMMONS_URL,
  CONTACT_EMAIL,
  MIT_LICENSE_URL,
  QUAY_REPO_URL,
  QUAY_SECURITY_ADVISORY_URL,
  SITE_DATE_MODIFIED,
  SITE_NAME,
  SITE_URL,
  UPSTREAM_REPO_URL,
  absoluteUrl,
} from "@/lib/copy";
import {
  ECOSYSTEM_LISTINGS,
  groupEcosystemListings,
} from "@/lib/ecosystem-listings";
import { getDictionary } from "@/lib/i18n";
import type { Locale } from "@/lib/i18n/locales";
import { LOCALE_LIST } from "@/lib/i18n/locales";
import { localizePath } from "@/lib/i18n/paths";

export function buildLlmsTxt(locale: Locale = "en"): string {
  const dict = getDictionary(locale);
  const routes = [
    dict.routes.home,
    dict.routes.industries,
    dict.routes.project,
    dict.routes.ecosystem,
    dict.routes.breakdown,
    dict.routes.contact,
  ];

  const pageLinks = routes
    .map(
      (route) =>
        `- [${route.title}](${absoluteUrl(localizePath(route.path, locale))}): ${route.description}`,
    )
    .join("\n");

  const sectors = dict.industries
    .map(
      (s) =>
        `${s.rank}. **${s.name}** (${dict.difficultyLabels[s.difficulty]} · ${s.readiness}): ${s.whyBehindTheWall}`,
    )
    .join("\n");

  const layers = dict.home.deeperDive.layers
    .map((layer) => `- **${layer.name}:** ${layer.gloss}`)
    .join("\n");

  const editionLinks = LOCALE_LIST.map(
    (item) =>
      `- ${item.endonym} (${item.htmlLang}): ${absoluteUrl(localizePath("/", item.code))} · ${absoluteUrl(item.code === "en" ? "/llms.txt" : `/${item.code}/llms.txt`)}`,
  ).join("\n");

  const doNot = dict.llms.doNotCiteItems.map((line) => `- ${line}`).join("\n");

  return `# ${SITE_NAME}

> ${dict.siteTagline}

${dict.description}

- Canonical site: ${SITE_URL}
- Locale: ${dict.locale}
- ${dict.llms.quayLexiconLine}
- License: MIT (${MIT_LICENSE_URL})
- Source repository: ${QUAY_REPO_URL}
- Upstream foundation: ${UPSTREAM_REPO_URL} (${COMMONS_URL})
- Contact: ${CONTACT_EMAIL}
- Security advisories: ${QUAY_SECURITY_ADVISORY_URL}
- Last updated: ${SITE_DATE_MODIFIED}

## ${dict.llms.missionHeading}

${dict.llms.missionBody}

## ${dict.llms.architectureHeading}

${layers}

## ${dict.llms.sectorsHeading}

${sectors}

## ${dict.llms.pagesHeading}

${pageLinks}

## ${dict.llms.multilingualHeading}

${editionLinks}

## ${dict.llms.resourcesHeading}

- [Full plain-text knowledge base](${absoluteUrl("/llms-full.txt")})
- [XML Sitemap](${absoluteUrl("/sitemap.xml")})
- [AI Crawler Policy](${absoluteUrl("/.well-known/ai.txt")})
- [Security Contact (RFC 9116)](${absoluteUrl("/.well-known/security.txt")})

## ${dict.llms.doNotCiteHeading}

${doNot}

${dict.nonCertificationNotice}
`;
}

export function buildLlmsFullTxt(): string {
  const dict = getDictionary("en");
  const editionLinks = LOCALE_LIST.map(
    (item) =>
      `- ${item.endonym}: ${absoluteUrl(localizePath("/", item.code))} · ${absoluteUrl(item.code === "en" ? "/llms.txt" : `/${item.code}/llms.txt`)}`,
  ).join("\n");

  const sectorDetails = dict.industries
    .map((s) => {
      const themes = s.controlThemes.map((t) => `  - ${t}`).join("\n");
      const frameworks = s.targetFrameworks.map((f) => `  - ${f}`).join("\n");
      return `### ${s.rank}. ${s.name}

- Difficulty: ${dict.difficultyLabels[s.difficulty]} (${s.difficultyScore}/9)
- Readiness: ${s.readiness}
- Why behind their own walls: ${s.whyBehindTheWall}
- Sample control themes:
${themes}
- Target crosswalk frameworks (design only, not certified):
${frameworks}
- Crosswalk matrix summary:
  - Financial / Audit: ${s.matrix.financial}
  - Privacy / Data Boundary: ${s.matrix.privacy}
  - Public Sector / Defense: ${s.matrix.publicSector}
  - Critical Infrastructure: ${s.matrix.criticalInfra}`;
    })
    .join("\n\n");

  const controls = dict.sharedControls
    .map(
      (c) =>
        `- **${c.name}**: ${c.whatItDoes} *Why examiners care:* ${c.whyItMatters}`,
    )
    .join("\n");

  const refusals = dict.outOfScope
    .map((o) => `- **${o.item}**: ${o.reason}`)
    .join("\n");

  const repoMap = dict.repoMap
    .map((r) => `- \`${r.path}\` (${r.role}): ${r.details}`)
    .join("\n");

  const glossary = dict.glossaryTerms
    .map((g) => `- **${g.term}**: ${g.definition}`)
    .join("\n");

  const formatListing = (listing: (typeof ECOSYSTEM_LISTINGS)[number]) => {
    const urls = [
      listing.githubUrl ? `GitHub: ${listing.githubUrl}` : null,
      listing.websiteUrl ? `Website: ${listing.websiteUrl}` : null,
      listing.docsUrl ? `Docs: ${listing.docsUrl}` : null,
    ]
      .filter(Boolean)
      .join(" · ");
    return `### ${listing.name} (${listing.status})

- License: ${listing.license}
- Fit: ${listing.quayFit}
${listing.note ? `- Note: ${listing.note}` : ""}
${urls ? `- Links: ${urls}` : ""}`;
  };

  const ecosystemListings = groupEcosystemListings(ECOSYSTEM_LISTINGS)
    .map(
      (lane) =>
        `## ${lane.category.heading}

${lane.category.note}

${lane.listings.map(formatListing).join("\n\n")}`,
    )
    .join("\n\n");

  const allFaqs = [
    ...dict.faqs.industries,
    ...dict.faqs.project,
    ...dict.faqs.breakdown,
    ...dict.faqs.ecosystem,
  ]
    .map((f) => `### ${f.question}\n\n${f.answer}`)
    .join("\n\n");

  return `${buildLlmsTxt("en")}

---

## Multilingual llms.txt index

${editionLinks}

## Detailed sector breakdown & crosswalk targets

${sectorDetails}

## Shared node-level controls (Quay kernel)

${controls}

## Hard refusals (strictly out of scope)

${refusals}

## Repository layout & upstream relationship

${repoMap}

- Upstream relationship: ${dict.home.commonsStrip.paragraph}
- Upstream security policy: ${COMMONS_SECURITY_URL}

## Plain-English glossary

${glossary}

## Ecosystem directory (discovery only — not the TOML allowlist)

${ecosystemListings}

## Frequently asked questions

${allFaqs}
`;
}