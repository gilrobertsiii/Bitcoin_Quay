import Script from "next/script";
import type { ReactNode } from "react";

import "@/app/globals.css";
import "@/components/pulse-chrome.css";
import { Shell } from "@/components/shell";
import type { Locale } from "@/lib/i18n/locales";
import { LOCALE_META } from "@/lib/i18n/locales";
import { FONT_CLASS_NAMES } from "@/lib/fonts";

type DocumentShellProps = {
  locale: Locale;
  children: ReactNode;
};

export function DocumentShell({ locale, children }: DocumentShellProps) {
  const { htmlLang } = LOCALE_META[locale];
  return (
    <html lang={htmlLang} className={FONT_CLASS_NAMES}>
      <body>
        <Shell locale={locale}>{children}</Shell>
        <Script src="/pulse/quay-motion.js" strategy="afterInteractive" />
      </body>
    </html>
  );
}