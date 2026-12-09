import {
  COMMONS_SECURITY_URL,
  CONTACT_EMAIL,
  QUAY_SECURITY_ADVISORY_URL,
  absoluteUrl,
} from "@/lib/copy";

export const dynamic = "force-static";

const BODY = `# Bitcoin Quay security disclosure contact (RFC 9116)
# Quay-authored code (quay/, mint/, website/): report privately via the contacts below.
# Upstream BLVM node / consensus bugs: report to Bitcoin Commons (${COMMONS_SECURITY_URL}).

Contact: mailto:${CONTACT_EMAIL}
Contact: ${QUAY_SECURITY_ADVISORY_URL}
Policy: ${absoluteUrl("/project#security")}
Canonical: ${absoluteUrl("/.well-known/security.txt")}
Preferred-Languages: en-US, es, pt, fr, de, it, nl, fi, sv, ga, cs, pl, ru
Expires: 2027-11-28T00:00:00.000Z
`;

export function GET() {
  return new Response(BODY, {
    headers: {
      "Content-Type": "text/plain; charset=utf-8",
      "Cache-Control": "public, max-age=3600, s-maxage=3600",
    },
  });
}
