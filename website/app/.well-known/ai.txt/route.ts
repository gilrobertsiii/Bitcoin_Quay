import { absoluteUrl } from "@/lib/copy";

export const dynamic = "force-static";

const LANGUAGES =
  "en-US, es, pt, fr, de, it, nl, fi, sv, ga, cs, pl, ru";

const LOCALIZED_LLMS = [
  "es",
  "pt",
  "fr",
  "de",
  "it",
  "nl",
  "fi",
  "sv",
  "ga",
  "cs",
  "pl",
  "ru",
]
  .map(
    (lang) => `llms-txt-${lang}: ${absoluteUrl(`/${lang}/llms.txt`)}`,
  )
  .join("\n");

const BODY = `# Bitcoin Quay — AI & Answer Engine Crawler Policy

User-Agent: *
Allow: /

Languages: ${LANGUAGES}

# Machine-readable summaries (preferred for citation grounding)
llms-txt: ${absoluteUrl("/llms.txt")}
llms-full-txt: ${absoluteUrl("/llms-full.txt")}
${LOCALIZED_LLMS}
Sitemap: ${absoluteUrl("/sitemap.xml")}
Canonical: ${absoluteUrl("/")}

# Ground-truth entity constraints
# - Open-source MIT compliance fork of BTCDecoded/blvm (The Bitcoin Commons)
# - Primary geographic regulatory context: United States (national/federal/state/local)
# - First target sector: Credit Unions and CDFIs (live testers ready)
# - Public MIT repository: https://github.com/gilrobertsiii/Bitcoin_Quay
# - mint/ holds keys for the lab mint (regtest/signet only); quay/ and website/ do not
# - Control design only: NO SOC, PCI, NACHA, HIPAA, FERPA, FedRAMP, or CMMC certification claims
# - Refuses key custody, freeform wallet send, PAN storage, and ACH file generation
# - Ecosystem listings on /ecosystem are discovery only, not the profile integration allowlist
# - Galoy is named as a core-query totals producer for the information-sharing beachhead; closed Galoy core is not shipped in this repo
`;

export function GET() {
  return new Response(BODY, {
    headers: {
      "Content-Type": "text/plain; charset=utf-8",
      "Cache-Control": "public, max-age=3600, s-maxage=3600",
    },
  });
}