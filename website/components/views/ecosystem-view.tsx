import Link from "next/link";

import { Breadcrumbs } from "@/components/breadcrumbs";
import { FaqSection } from "@/components/faq-section";
import { JsonLd } from "@/components/json-ld";
import { ECOSYSTEM_LISTINGS } from "@/lib/ecosystem-listings";
import { getDictionary } from "@/lib/i18n";
import type { Locale } from "@/lib/i18n/locales";
import { localizePath } from "@/lib/i18n/paths";
import { ecosystemJsonLd } from "@/lib/json-ld";

type EcosystemViewProps = {
  locale: Locale;
};

export function EcosystemView({ locale }: EcosystemViewProps) {
  const dict = getDictionary(locale);
  const { ecosystemPage, nonCertificationNotice, breadcrumbs, faqs, faqSection } =
    dict;
  const listings = ECOSYSTEM_LISTINGS;

  return (
    <div className="container page-body">
      <JsonLd data={ecosystemJsonLd(locale)} />

      <Breadcrumbs
        ariaLabel={breadcrumbs.ariaLabel}
        items={[
          {
            label: breadcrumbs.home,
            href: localizePath("/", locale),
          },
          { label: ecosystemPage.breadcrumbCurrent },
        ]}
      />

      <header className="page-head">
        <p className="kicker">{ecosystemPage.kicker}</p>
        <h1>{ecosystemPage.title}</h1>
        <p className="lede">{ecosystemPage.lede}</p>
        <p className="notice">{nonCertificationNotice}</p>
      </header>

      <section className="page-section">
        <h2>{ecosystemPage.catalogHeading}</h2>
        <p className="section-intro">{ecosystemPage.catalogIntro}</p>
        <p className="muted-note">{ecosystemPage.allowlistNote}</p>
        {locale !== "en" && ecosystemPage.listingsEnglishOnly ? (
          <p className="notice">{ecosystemPage.listingsEnglishOnly}</p>
        ) : null}

        {listings.length === 0 ? (
          <p>{ecosystemPage.emptyState}</p>
        ) : (
          <div className="grid">
            {listings.map((listing) => (
              <article key={listing.id} className="card">
                <h3>{listing.name}</h3>
                <p>
                  <span className="pill">
                    {ecosystemPage.statusLabels[listing.status]}
                  </span>
                </p>
                <p>{listing.tagline}</p>
                <p>
                  <strong>{ecosystemPage.labelLicense}:</strong> {listing.license}
                </p>
                <p>
                  <strong>{ecosystemPage.labelQuayFit}:</strong> {listing.quayFit}
                </p>
                {listing.note ? (
                  <p className="muted-note">{listing.note}</p>
                ) : null}
                <div className="cta-row">
                  {listing.githubUrl ? (
                    <a
                      className="action"
                      href={listing.githubUrl}
                      target="_blank"
                      rel="noopener noreferrer"
                    >
                      {ecosystemPage.linkGitHub} ↗
                    </a>
                  ) : null}
                  {listing.websiteUrl ? (
                    <a
                      className="action action-secondary"
                      href={listing.websiteUrl}
                      target="_blank"
                      rel="noopener noreferrer"
                    >
                      {ecosystemPage.linkWebsite} ↗
                    </a>
                  ) : null}
                  {listing.docsUrl ? (
                    <a
                      className="action action-secondary"
                      href={listing.docsUrl}
                      target="_blank"
                      rel="noopener noreferrer"
                    >
                      {ecosystemPage.linkDocs} ↗
                    </a>
                  ) : null}
                </div>
              </article>
            ))}
          </div>
        )}

        <p className="section-intro">
          <Link href={localizePath("/project", locale)}>
            {dict.projectPage.breadcrumbCurrent}
          </Link>
          {" · "}
          <Link href={localizePath("/contact", locale)}>
            {dict.contactPage.breadcrumbCurrent}
          </Link>
        </p>
      </section>

      <FaqSection
        kicker={faqSection.kicker}
        heading={ecosystemPage.faqHeading}
        intro={ecosystemPage.faqIntro}
        items={faqs.ecosystem}
      />
    </div>
  );
}