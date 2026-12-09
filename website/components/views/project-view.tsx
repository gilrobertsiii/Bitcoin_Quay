import Link from "next/link";

import { Breadcrumbs } from "@/components/breadcrumbs";
import { FaqSection } from "@/components/faq-section";
import { JsonLd } from "@/components/json-ld";
import { MailtoCta } from "@/components/mailto-cta";
import {
  buildLocalizedMailtos,
  COMMONS_SECURITY_URL,
  COMMONS_URL,
  QUAY_REPO_URL,
} from "@/lib/copy";
import { getDictionary } from "@/lib/i18n";
import type { Locale } from "@/lib/i18n/locales";
import { localizePath } from "@/lib/i18n/paths";
import { projectJsonLd } from "@/lib/json-ld";

type ProjectViewProps = {
  locale: Locale;
};

export function ProjectView({ locale }: ProjectViewProps) {
  const dict = getDictionary(locale);
  const {
    projectPage,
    repoMap,
    faqs,
    faqSection,
    nonCertificationNotice,
    breadcrumbs,
  } = dict;
  const mailtos = buildLocalizedMailtos(dict, locale);

  return (
    <div className="container page-body">
      <JsonLd data={projectJsonLd(locale)} />

      <Breadcrumbs
        ariaLabel={breadcrumbs.ariaLabel}
        items={[
          {
            label: breadcrumbs.home,
            href: localizePath("/", locale),
          },
          { label: projectPage.breadcrumbCurrent },
        ]}
      />

      <header className="page-head">
        <p className="kicker">{projectPage.kicker}</p>
        <h1>{projectPage.title}</h1>
        <p className="lede">{projectPage.lede}</p>
        <p className="notice">{nonCertificationNotice}</p>
      </header>

      <section className="page-section">
        <h2>{projectPage.reasonsHeading}</h2>
        <div className="grid">
          {projectPage.reasons.map((reason) => (
            <article key={reason.title} className="card">
              <h3>{reason.title}</h3>
              <p>{reason.body}</p>
            </article>
          ))}
        </div>
      </section>

      <section className="page-section">
        <h2>{projectPage.layoutHeading}</h2>
        <p className="section-intro">
          {projectPage.layoutIntroBeforeLink}{" "}
          <a href={COMMONS_URL} target="_blank" rel="noopener noreferrer">
            The Bitcoin Commons (BTCDecoded/blvm)
          </a>{" "}
          {projectPage.layoutIntroAfterLink}
        </p>

        <div className="table-wrap">
          <table className="data-table">
            <caption className="sr-only">{projectPage.layoutHeading}</caption>
            <thead>
              <tr>
                <th>{projectPage.tablePath}</th>
                <th>{projectPage.tableRole}</th>
                <th>{projectPage.tableDetails}</th>
              </tr>
            </thead>
            <tbody>
              {repoMap.map((row) => (
                <tr key={row.path}>
                  <td>
                    <code>{row.path}</code>
                  </td>
                  <td>
                    <strong>{row.role}</strong>
                  </td>
                  <td>{row.details}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>

        <p className="muted-note">{projectPage.upstreamNote}</p>
      </section>

      <section id="contribute" className="page-section callout-box">
        <p className="kicker">{projectPage.contributeKicker}</p>
        <h2>{projectPage.contributeTitle}</h2>
        <p>{projectPage.contributeBody}</p>
        <h3>{projectPage.contributeAreasHeading}</h3>
        <ul className="list">
          {projectPage.contributeAreas.map((area) => (
            <li key={area}>{area}</li>
          ))}
        </ul>
        <div className="cta-row">
          <a
            className="action"
            href={QUAY_REPO_URL}
            target="_blank"
            rel="noopener noreferrer"
          >
            {projectPage.contributeInviteCta} ↗
          </a>
          <Link
            className="action action-secondary"
            href={localizePath("/breakdown", locale)}
          >
            {projectPage.contributeBreakdownCta}
          </Link>
          <Link
            className="action action-secondary"
            href={localizePath("/ecosystem", locale)}
          >
            {projectPage.contributeEcosystemCta}
          </Link>
        </div>
      </section>

      <section id="security" className="page-section">
        <h2>{projectPage.securityHeading}</h2>
        <p>
          {projectPage.securityBodyBeforeContact}{" "}
          <Link href={localizePath("/contact", locale)}>contact address</Link>.{" "}
          {projectPage.securityBodyAfterContact}{" "}
          <a
            href={COMMONS_SECURITY_URL}
            target="_blank"
            rel="noopener noreferrer"
          >
            {projectPage.securityCommonsLink} ↗
          </a>
          .
        </p>
      </section>

      <FaqSection
        kicker={faqSection.kicker}
        heading={projectPage.faqHeading}
        intro={projectPage.faqIntro}
        items={faqs.project}
      />
    </div>
  );
}