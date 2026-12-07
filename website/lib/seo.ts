import type { Metadata } from "next";

import {
  DESCRIPTION,
  SITE_DATE_MODIFIED,
  SITE_NAME,
  SITE_URL,
  absoluteUrl,
} from "@/lib/copy";
import { getDictionary } from "@/lib/i18n";
import type { Locale } from "@/lib/i18n/locales";
import { LOCALE_META, NON_DEFAULT_LOCALES } from "@/lib/i18n/locales";
import { buildHreflangAlternates, localizePath, type RoutePath } from "@/lib/i18n/paths";
import type { RouteKey, RouteSeo } from "@/lib/i18n/types";

export type { RouteKey };

export type RouteSeoConfig = RouteSeo;

export function getRouteConfig(locale: Locale, key: RouteKey): RouteSeoConfig {
  return getDictionary(locale).routes[key];
}

export function getAllRoutes(locale: Locale): readonly RouteSeoConfig[] {
  const routes = getDictionary(locale).routes;
  return [
    routes.home,
    routes.industries,
    routes.project,
    routes.ecosystem,
    routes.breakdown,
    routes.contact,
  ];
}

export const ALL_ROUTES: readonly RouteSeoConfig[] = getAllRoutes("en");

const homeShareDescription = "Open-source tools for institutions to run a Bitcoin node, verify transactions for themselves, and record how the node is run. Starting with credit unions and CDFIs.";

function shareImageUrl(locale: Locale) {
  return absoluteUrl(locale === "en" ? "/opengraph-image" : `/${locale}/opengraph-image`) + "?v=pulse-5-5";
}

export function buildRootMetadata(locale: Locale = "en"): Metadata {
  const dict = getDictionary(locale);
  const home = dict.routes.home;
  const ogImageUrl = shareImageUrl(locale);

  const alternatesLanguages = buildHreflangAlternates("/", absoluteUrl);

  return {
    metadataBase: new URL(SITE_URL),
    title: {
      default: home.title,
      template: `%s · ${SITE_NAME}`,
    },
    description: dict.description,
    applicationName: SITE_NAME,
    authors: [{ name: `${SITE_NAME} Contributors` }],
    creator: SITE_NAME,
    publisher: SITE_NAME,
    category: "technology",
    keywords: [...home.keywords],
    alternates: {
      canonical: absoluteUrl(localizePath("/", locale)),
      languages: alternatesLanguages,
    },
    openGraph: {
      type: "website",
      locale: LOCALE_META[locale].ogLocale,
      alternateLocale: NON_DEFAULT_LOCALES.filter((code) => code !== locale).map(
        (code) => LOCALE_META[code].ogLocale,
      ),
      url: absoluteUrl(localizePath("/", locale)),
      siteName: SITE_NAME,
      title: home.ogTitle,
      description: locale === "en" ? homeShareDescription : dict.description,
      images: [
        {
          url: ogImageUrl,
          width: 1200,
          height: 630,
          alt: `${SITE_NAME} — ${dict.siteTagline}`,
        },
      ],
    },
    twitter: {
      card: "summary_large_image",
      title: home.ogTitle,
      description: locale === "en" ? homeShareDescription : dict.description,
      images: [ogImageUrl],
    },
    robots: {
      index: true,
      follow: true,
      googleBot: {
        index: true,
        follow: true,
        "max-snippet": -1,
        "max-image-preview": "large",
        "max-video-preview": -1,
      },
    },
    other: {
      "article:modified_time": SITE_DATE_MODIFIED,
    },
  };
}

export function buildPageMetadata(
  key: RouteKey,
  locale: Locale = "en",
): Metadata {
  const dict = getDictionary(locale);
  const config = dict.routes[key];
  const url = absoluteUrl(localizePath(config.path, locale));
  const ogImageUrl = shareImageUrl(locale);

  return {
    title:
      key === "home"
        ? {
            absolute: config.title,
          }
        : config.title,
    description: config.description,
    keywords: [...config.keywords],
    alternates: {
      canonical: url,
      languages: buildHreflangAlternates(
        config.path === "/" ? "/" : (config.path as RoutePath),
        absoluteUrl,
      ),
    },
    openGraph: {
      type: key === "breakdown" ? "article" : "website",
      locale: LOCALE_META[locale].ogLocale,
      alternateLocale: NON_DEFAULT_LOCALES.filter((code) => code !== locale).map(
        (code) => LOCALE_META[code].ogLocale,
      ),
      url,
      siteName: SITE_NAME,
      title: config.ogTitle,
      description: key === "home" && locale === "en" ? homeShareDescription : config.description,
      images: [
        {
          url: ogImageUrl,
          width: 1200,
          height: 630,
          alt: `${SITE_NAME} — ${config.ogTitle}`,
        },
      ],
    },
    twitter: {
      card: "summary_large_image",
      title: config.ogTitle,
      description: key === "home" && locale === "en" ? homeShareDescription : config.description,
      images: [ogImageUrl],
    },
    robots: {
      index: true,
      follow: true,
      googleBot: {
        index: true,
        follow: true,
        "max-snippet": -1,
        "max-image-preview": "large",
        "max-video-preview": -1,
      },
    },
    other: {
      "article:modified_time": SITE_DATE_MODIFIED,
    },
  };
}