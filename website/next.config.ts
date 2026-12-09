import type { NextConfig } from "next";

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
            value:
              "default-src 'self'; base-uri 'self'; object-src 'none'; frame-ancestors 'none'; form-action 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self'",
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