import { Breadcrumbs } from "@/components/breadcrumbs";
import { JsonLd } from "@/components/json-ld";
import { MailtoCta } from "@/components/mailto-cta";
import { buildLocalizedMailtos, CONTACT_EMAIL, QUAY_REPO_URL } from "@/lib/copy";
import { getDictionary } from "@/lib/i18n";
import type { Locale } from "@/lib/i18n/locales";
import { localizePath } from "@/lib/i18n/paths";
import { contactJsonLd } from "@/lib/json-ld";

type ContactViewProps = {
  locale: Locale;
};

export function ContactView({ locale }: ContactViewProps) {
  const dict = getDictionary(locale);
  const { contactPage, nonCertificationNotice, breadcrumbs } = dict;
  const mailtos = buildLocalizedMailtos(dict, locale);

  return (
    <div className="container page-body">
      <JsonLd data={contactJsonLd(locale)} />

      <Breadcrumbs
        ariaLabel={breadcrumbs.ariaLabel}
        items={[
          {
            label: breadcrumbs.home,
            href: localizePath("/", locale),
          },
          { label: contactPage.breadcrumbCurrent },
        ]}
      />

      <header className="page-head">
        <p className="kicker">{contactPage.kicker}</p>
        <h1>{contactPage.title}</h1>
        <p className="lede">
          {contactPage.lede} <code>{CONTACT_EMAIL}</code>.
        </p>
      </header>

      <div className="grid">
        <article className="card">
          <h3>{contactPage.cuCardTitle}</h3>
          <p>{contactPage.cuCardBody}</p>
          <MailtoCta href={mailtos.cuUpdates} label={contactPage.cuCardCta} />
        </article>

        <article className="card">
          <h3>{contactPage.contributorCardTitle}</h3>
          <p>{contactPage.contributorCardBody}</p>
          <a
            className="action"
            href={QUAY_REPO_URL}
            target="_blank"
            rel="noopener noreferrer"
          >
            {contactPage.contributorCardCta} ↗
          </a>
        </article>

        <article className="card">
          <h3>{contactPage.generalCardTitle}</h3>
          <p>{contactPage.generalCardBody}</p>
          <MailtoCta
            href={mailtos.general}
            label={contactPage.generalCardCta}
            variant="secondary"
          />
        </article>
      </div>

      <p className="notice" style={{ marginTop: "2rem" }}>
        {nonCertificationNotice}
      </p>
    </div>
  );
}