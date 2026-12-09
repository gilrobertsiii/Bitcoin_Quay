import type { NextConfig } from "next";

const isDev = process.env.NODE_ENV === "development";

// Next.js App Router emits first-party inline scripts for the RSC payload
// (`self.__next_f`) and hydration. `script-src 'self'` blocks those, the
// client unmounts the SSR tree, and the page goes blank. `'unsafe-inline'`
// is the static-site pattern from Next.js CSP docs; nonce-based CSP would
// force dynamic rendering of every page. Do not add third-party script
// origins. `'unsafe-eval'` is only for `next dev` (React refresh).
const contentSecurityPolicy = [
  "default-src 'self'",
  "base-uri 'self'",
  "object-src 'none'",
  "frame-ancestors 'none'",
  "form-action 'none'",
  `script-src 'self' 'unsafe-inline'${isDev ? " 'unsafe-eval'" : ""}`,
  "style-src 'self' 'unsafe-inline'",
  "img-src 'self' data:",
  "font-src 'self'",
  "connect-src 'self'",
].join("; ");

const nextConfig: NextConfig = {
  reactStrictMode: true,
  poweredByHeader: false,
  async redirects() {
    return [
      {
        source: "/en",
        destination: "/",
        permanent: true,
      },
      {
        source: "/en/:path*",
        destination: "/:path*",
        permanent: true,
      },
      {
        source: "/product",
        destination: "/breakdown",
        permanent: true,
      },
      {
        source: "/security",
        destination: "/project#security",
        permanent: true,
      },
    ];
  },
  async headers() {
    const localizedLlmsLinkHeaders = [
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
    ].map((lang) => ({
      source: `/${lang}/:path*`,
      headers: [
        {
          key: "Link",
          value: `<https://www.bitcoinquay.com/${lang}/llms.txt>; rel="describedby"; type="text/plain"`,
        },
      ],
    }));

    return [
      {
        source: "/:path*",
        headers: [
          {
            key: "X-Content-Type-Options",
            value: "nosniff",
          },
          {
            key: "Referrer-Policy",
            value: "strict-origin-when-cross-origin",
          },
          {
            key: "Content-Security-Policy",
            value: contentSecurityPolicy,
          },
          {
            key: "Permissions-Policy",
            value: "camera=(), microphone=(), geolocation=(), payment=()",
          },
        ],
      },
      {
        source: "/",
        headers: [
          {
            key: "Link",
            value:
              '<https://www.bitcoinquay.com/llms.txt>; rel="describedby"; type="text/plain"',
          },
        ],
      },
      ...localizedLlmsLinkHeaders,
    ];
  },
};

export default nextConfig;