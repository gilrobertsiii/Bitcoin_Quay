import { HeroOrbit } from "./hero-orbit";
import Link from "next/link";
import "./pulse-home.css";

import { IndustryConstellation } from "@/components/industry-constellation";
import { JsonLd } from "@/components/json-ld";
import { MailtoCta } from "@/components/mailto-cta";
import { QuayLexiconStrip } from "@/components/quay-lexicon-strip";
import { buildLocalizedMailtos, COMMONS_URL, QUAY_REPO_URL } from "@/lib/copy";
import { getDictionary } from "@/lib/i18n";
import type { Locale } from "@/lib/i18n/locales";
import { localizePath } from "@/lib/i18n/paths";
import { homeJsonLd } from "@/lib/json-ld";

type HomeViewProps = {
  locale: Locale;
};

export function HomeView({ locale }: HomeViewProps) {
  const dict = getDictionary(locale);
  const { home, industries, nonCertificationNotice } = dict;
  const mailtos = buildLocalizedMailtos(dict, locale);
  const verificationFirst = locale === "en";

  return (
    <>
      <JsonLd data={homeJsonLd(locale)} />

      <div className="pulse-home">
      {verificationFirst ? (
        <section className="pulse-hero" aria-labelledby="pulse-title">
          <div className="container pulse-hero-grid">
            <div className="pulse-hero-copy">
              <p className="kicker pulse-signal">Bitcoin node operations for institutions</p>
              <h1 id="pulse-title">Verify Bitcoin transactions for yourself.</h1>
              <p className="pulse-lede">A Bitcoin node checks transactions against Bitcoin’s rules. Quay helps your institution run that node and keep a record of the decisions about how it’s run.</p>
              <div className="cta-row">
                <Link href="/contact" className="action">Talk to Quay</Link>
                <Link href="#how-it-works" className="action action-secondary">See how it works</Link>
              </div>
            </div>
            <div className="pulse-orbit">
              <HeroOrbit />
              <button type="button" className="pulse-orbit-toggle" aria-pressed="false" aria-label="Pause orbit animation" hidden>
                <svg viewBox="0 0 20 20" width="16" height="16" fill="none" stroke="currentColor" strokeWidth="1.5" aria-hidden="true">
                  <path className="pulse-orbit-pause" d="M7 5v10m6-10v10" />
                  <path className="pulse-orbit-play" d="m7 5 8 5-8 5Z" />
                </svg>
              </button>
            </div>
          </div>
          <div className="container"><div className="pulse-foundation">
            <span>Built on the open-source BLVM node</span><span>Control you can show.</span>
          </div></div>
        </section>
      ) : (
      <section className="section hero">
        <div className="container hero-layout">
          <div className="hero-copy">
            <p className="kicker">{home.hero.kicker}</p>
            <h1>{home.hero.title}</h1>
            <p className="hero-subtitle">{home.hero.subtitle}</p>
            <p className="lede">{home.hero.catchphrase}</p>
            <div className="cta-row">
              <Link className="action" href={localizePath("/industries", locale)}>
                {home.hero.ctaUsersLabel}
              </Link>
              <Link
                className="action action-secondary"
                href={localizePath("/project", locale)}
              >
                {home.hero.ctaContributorsLabel}
              </Link>
            </div>
          </div>
          <IndustryConstellation locale={locale} />
        </div>
      </section>
      )}

      {verificationFirst && (
        <section id="how-it-works" className="section pulse-workflow" aria-labelledby="workflow-title">
          <div className="container pulse-pair">
            <div>
              <p className="kicker">The workflow</p>
              <h2 id="workflow-title">One change.<br />One record.</h2>
              <p className="pulse-lede">Keep the request, review and supporting evidence together so the next operator can see what changed and why.</p>
            </div>
            <article className="pulse-record" aria-labelledby="record-title">
              <div className="pulse-record-label"><span className="pulse-signal">Change record</span><span>Illustrative example</span></div>
              <h3 id="record-title">Outbound peer rule</h3>
              <p>A proposed change to which peers the node can connect to.</p>
              <ol>
                <li><span>Request</span><span>Scope documented</span></li>
                <li><span>Review</span><span>Second operator</span></li>
                <li><span>Evidence</span><span>Decision linked</span></li>
              </ol>
            </article>
          </div>
        </section>
      )}

      <section id="cu-updates" className="section section-divider pulse-institutions">
        <div className="container pulse-pair">
          <div>
            <p className="kicker">{home.sneakPeek.kicker}</p>
            <h2>{verificationFirst ? "Credit unions first." : home.sneakPeek.heading}</h2>
            {verificationFirst && (<>
              <p className="pulse-lede">Credit unions are where Quay starts. Other institutions with a Bitcoin use case can have the same need: a way to verify transactions for themselves.</p>
              <h3>{home.sneakPeek.heading}</h3>
            </>)}
            <p>{home.sneakPeek.body}</p>
          </div>
          <aside className="pulse-institution-cta">
            <p className="notice">{nonCertificationNotice}</p>
            <MailtoCta href={mailtos.cuUpdates} label={home.sneakPeek.ctaLabel} />
          </aside>
        </div>
      </section>

      {verificationFirst && (
        <section className="section section-divider pulse-origin" aria-labelledby="pulse-origin-title">
          <div className="container pulse-pair">
            <div>
              <p className="kicker">{home.hero.kicker}</p>
              <h2 id="pulse-origin-title">{home.hero.title}</h2>
              <p className="hero-subtitle">{home.hero.subtitle}</p>
              <p>{home.hero.catchphrase}</p>
              <div className="cta-row">
                <Link className="action" href={localizePath("/industries", locale)}>{home.hero.ctaUsersLabel}</Link>
                <Link className="action action-secondary" href={localizePath("/project", locale)}>{home.hero.ctaContributorsLabel}</Link>
              </div>
            </div>
            <IndustryConstellation locale={locale} />
          </div>
        </section>
      )}

      <QuayLexiconStrip locale={locale} />

      <section className="section section-divider pulse-editorial">
        <div className="container narrow">
          <p className="kicker">{home.helloWorld.kicker}</p>
          <h2>{home.helloWorld.heading}</h2>
          {home.helloWorld.paragraphs.map((text) => (
            <p key={text}>{text}</p>
          ))}
          <p className="peek-ahead">{home.helloWorld.peekAhead}</p>
        </div>
      </section>

      <section className="section section-divider pulse-architecture">
        <div className="container">
          <div className="narrow">
            <p className="kicker">{home.deeperDive.kicker}</p>
            <h2>{home.deeperDive.heading}</h2>
            <p>{home.deeperDive.intro}</p>
            <p>{home.deeperDive.orderNote}</p>
          </div>

          <div className="grid">
            {home.deeperDive.layers.map((layer) => (
              <article key={layer.name} className="card">
                <h3>{layer.name}</h3>
                <p>{layer.gloss}</p>
              </article>
            ))}
          </div>

          <ol className="order-strip" aria-label={home.deeperDive.heading}>
            {industries.map((sector) => (
              <li key={sector.slug}>
                <Link href={`${localizePath("/industries", locale)}#${sector.slug}`}>
                  <span className="order-num">{sector.rank}.</span>{" "}
                  {sector.shortName}
                </Link>
              </li>
            ))}
          </ol>

          <div className="cta-row">
            <Link className="action" href={localizePath("/breakdown", locale)}>
              {home.deeperDive.ctaLabel}
            </Link>
          </div>
        </div>
      </section>

      <section className="strip" aria-labelledby="commons-strip-heading">
        <div className="container strip-inner">
          <div className="strip-copy">
            <p className="kicker">{home.commonsStrip.kicker}</p>
            <h2 id="commons-strip-heading">{home.commonsStrip.heading}</h2>
            <p className="strip-text">{home.commonsStrip.paragraph}</p>
          </div>
          <div className="strip-cta">
            <a
              className="action"
              href={COMMONS_URL}
              target="_blank"
              rel="noopener noreferrer"
            >
              {home.commonsStrip.ctaLabel} ↗
            </a>
          </div>
        </div>
      </section>

      <section className="section pulse-contribute">
        <div className="container narrow">
          <p className="kicker">{home.contribute.kicker}</p>
          <h2>{home.contribute.heading}</h2>
          <p>{home.contribute.body}</p>
          <div className="cta-row">
            <a
              className="action"
              href={QUAY_REPO_URL}
              target="_blank"
              rel="noopener noreferrer"
            >
              {home.contribute.ctaInviteLabel} ↗
            </a>
            <Link
              className="action action-secondary"
              href={`${localizePath("/project", locale)}#contribute`}
            >
              {home.contribute.ctaProjectLabel}
            </Link>
          </div>
        </div>
      </section>
      </div>
    </>
  );
}