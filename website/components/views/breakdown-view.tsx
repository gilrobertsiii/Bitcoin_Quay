import Link from "next/link";

import { Breadcrumbs } from "@/components/breadcrumbs";
import { FaqSection } from "@/components/faq-section";
import { JsonLd } from "@/components/json-ld";
import { MailtoCta } from "@/components/mailto-cta";
import { buildLocalizedMailtos, COMMONS_URL, QUAY_REPO_URL } from "@/lib/copy";
import { getDictionary } from "@/lib/i18n";
import type { Locale } from "@/lib/i18n/locales";
import { localizePath } from "@/lib/i18n/paths";
import { breakdownJsonLd } from "@/lib/json-ld";

type BreakdownViewProps = {
  locale: Locale;
};

export function BreakdownView({ locale }: BreakdownViewProps) {
  const dict = getDictionary(locale);
  const {
    breakdownPage,
    industries,
    difficultyLabels,
    sharedControls,
    outOfScope,
    glossaryTerms,
    faqs,
    faqSection,
    nonCertificationNotice,
    breadcrumbs,
  } = dict;
  const mailtos = buildLocalizedMailtos(dict, locale);

  return (
    <div className="container page-body">
      <JsonLd data={breakdownJsonLd(locale)} />

      <Breadcrumbs
        ariaLabel={breadcrumbs.ariaLabel}
        items={[
          {
            label: breadcrumbs.home,
            href: localizePath("/", locale),
          },
          { label: breakdownPage.breadcrumbCurrent },
        ]}
      />

      <header className="page-head">
        <p className="kicker">{breakdownPage.kicker}</p>
        <h1>{breakdownPage.title}</h1>
        <p className="lede">{breakdownPage.lede}</p>
        <p className="notice">{nonCertificationNotice}</p>
      </header>

      <section className="page-section">
        <h2>{breakdownPage.archHeading}</h2>
        <p className="section-intro">{breakdownPage.archIntro}</p>

        <figure className="arch-diagram" aria-label={breakdownPage.archFigureAria}>
          <div className="arch-tier arch-tier-sdk">
            <div className="arch-tier-head">
              <span className="arch-badge">{breakdownPage.archSdkBadge}</span>
              <h3>{breakdownPage.archSdkTitle}</h3>
            </div>
            <div className="arch-chips">
              {breakdownPage.archSdkChips.map((chip) => (
                <span key={chip}>{chip}</span>
              ))}
            </div>
            <p className="arch-note">{breakdownPage.archSdkNote}</p>
          </div>

          <div className="arch-connector" aria-hidden="true">
            {breakdownPage.archConnectorProfiles}
          </div>

          <div className="arch-tier arch-tier-profiles">
            <div className="arch-tier-head">
              <span className="arch-badge">{breakdownPage.archProfilesBadge}</span>
              <h3>{breakdownPage.archProfilesTitle}</h3>
            </div>
            <div className="arch-chips">
              {industries.map((sector) => (
                <span key={sector.slug}>
                  {sector.shortName}
                  {sector.rank === 1 ? " (#1)" : ""}
                </span>
              ))}
            </div>
            <p className="arch-note">{breakdownPage.archProfilesNote}</p>
          </div>

          <div className="arch-connector" aria-hidden="true">
            {breakdownPage.archConnectorNode}
          </div>

          <div className="arch-tier arch-tier-node">
            <div className="arch-tier-head">
              <span className="arch-badge">{breakdownPage.archNodeBadge}</span>
              <h3>{breakdownPage.archNodeTitle}</h3>
            </div>
            <div className="arch-chips">
              {breakdownPage.archNodeChips.map((chip) => (
                <span key={chip}>{chip}</span>
              ))}
            </div>
            <p className="arch-note">
              {breakdownPage.archNodeNoteBefore}{" "}
              <a href={COMMONS_URL} target="_blank" rel="noopener noreferrer">
                {breakdownPage.archNodeCommonsLink} ↗
              </a>
              {breakdownPage.archNodeNoteAfter}
            </p>
          </div>
        </figure>
      </section>

      <section className="page-section">
        <h2>{breakdownPage.industriesHeading}</h2>
        <p className="section-intro">{breakdownPage.industriesIntro}</p>

        <div className="table-wrap">
          <table className="data-table">
            <caption className="sr-only">
              {breakdownPage.industriesTableCaption}
            </caption>
            <thead>
              <tr>
                <th>{breakdownPage.tableOrder}</th>
                <th>{breakdownPage.tableSector}</th>
                <th>{breakdownPage.tableMeter}</th>
                <th>{breakdownPage.tableStatus}</th>
                <th>{breakdownPage.tableWhy}</th>
              </tr>
            </thead>
            <tbody>
              {industries.map((sector) => (
                <tr key={sector.slug}>
                  <td>
                    <code>#{String(sector.rank).padStart(2, "0")}</code>
                  </td>
                  <td>
                    <strong>
                      <Link href={`${localizePath("/industries", locale)}#${sector.slug}`}>
                        {sector.name}
                      </Link>
                    </strong>
                  </td>
                  <td>
                    <div className="meter-cell">
                      <span className="meter-label">
                        {difficultyLabels[sector.difficulty]}
                      </span>
                      <div
                        className="meter-track"
                        role="img"
                        aria-label={breakdownPage.meterAriaTemplate.replace(
                          "{score}",
                          String(sector.difficultyScore),
                        )}
                      >
                        <div
                          className="meter-fill"
                          style={{
                            width: `${Math.round((sector.difficultyScore / 9) * 100)}%`,
                          }}
                        />
                      </div>
                    </div>
                  </td>
                  <td>{sector.readiness}</td>
                  <td>{sector.whyBehindTheWall}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      <section className="page-section">
        <h2>{breakdownPage.matrixHeading}</h2>
        <p className="section-intro">{breakdownPage.matrixIntro}</p>

        <div className="table-wrap">
          <table className="data-table matrix-table">
            <caption className="sr-only">{breakdownPage.matrixTableCaption}</caption>
            <thead>
              <tr>
                <th>{breakdownPage.matrixColSector}</th>
                <th>{breakdownPage.matrixColFinancial}</th>
                <th>{breakdownPage.matrixColPrivacy}</th>
                <th>{breakdownPage.matrixColPublic}</th>
                <th>{breakdownPage.matrixColCritical}</th>
              </tr>
            </thead>
            <tbody>
              {industries.map((sector) => (
                <tr key={sector.slug}>
                  <td>
                    <strong>{sector.shortName}</strong>
                  </td>
                  <td>{sector.matrix.financial}</td>
                  <td>{sector.matrix.privacy}</td>
                  <td>{sector.matrix.publicSector}</td>
                  <td>{sector.matrix.criticalInfra}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      <section id="controls" className="page-section">
        <h2>{breakdownPage.controlsHeading}</h2>
        <p className="section-intro">{breakdownPage.controlsIntro}</p>

        <div className="table-wrap">
          <table className="data-table">
            <caption className="sr-only">{breakdownPage.controlsTableCaption}</caption>
            <thead>
              <tr>
                <th>{breakdownPage.controlsColName}</th>
                <th>{breakdownPage.controlsColDoes}</th>
                <th>{breakdownPage.controlsColMatters}</th>
              </tr>
            </thead>
            <tbody>
              {sharedControls.map((ctrl) => (
                <tr key={ctrl.name}>
                  <td>
                    <strong>{ctrl.name}</strong>
                  </td>
                  <td>{ctrl.whatItDoes}</td>
                  <td>{ctrl.whyItMatters}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      <section className="page-section">
        <h2>{breakdownPage.outOfScopeHeading}</h2>
        <p className="section-intro">{breakdownPage.outOfScopeIntro}</p>

        <dl className="def-list">
          {outOfScope.map((entry) => (
            <div key={entry.item} className="def-row">
              <dt>{entry.item}</dt>
              <dd>{entry.reason}</dd>
            </div>
          ))}
        </dl>
      </section>

      <section id="glossary" className="page-section">
        <p className="kicker">{breakdownPage.glossaryKicker}</p>
        <h2>{breakdownPage.glossaryHeading}</h2>
        <p className="section-intro">{breakdownPage.glossaryIntro}</p>

        <dl className="glossary-grid">
          {glossaryTerms.map((item) => (
            <div
              key={item.slug}
              id={`term-${item.slug}`}
              className="glossary-item"
            >
              <dt>{item.term}</dt>
              <dd>{item.definition}</dd>
            </div>
          ))}
        </dl>
      </section>

      <FaqSection
        kicker={faqSection.kicker}
        heading={breakdownPage.faqHeading}
        intro={breakdownPage.faqIntro}
        items={faqs.breakdown}
      />

      <section className="page-section callout-box">
        <h2>{breakdownPage.calloutTitle}</h2>
        <p>{breakdownPage.calloutBody}</p>
        <div className="cta-row">
          <a
            className="action"
            href={QUAY_REPO_URL}
            target="_blank"
            rel="noopener noreferrer"
          >
            {breakdownPage.calloutInviteCta} ↗
          </a>
          <MailtoCta
            href={mailtos.cuUpdates}
            label={breakdownPage.calloutCuCta}
            variant="secondary"
          />
          <Link
            className="action action-secondary"
            href={localizePath("/project", locale)}
          >
            {breakdownPage.calloutProjectCta}
          </Link>
        </div>
      </section>
    </div>
  );
}