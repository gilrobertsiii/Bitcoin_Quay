import { ImageResponse } from "next/og";

import { getDictionary } from "@/lib/i18n";
import type { Locale } from "@/lib/i18n/locales";
import { pulseAsset, svgImage } from "@/lib/share-art";

export const ogSize = { width: 1200, height: 630 };
export const ogContentType = "image/png";

export function renderLocalizedOgImage(locale: Locale) {
  const { ogCard } = getDictionary(locale);
  const summary = locale === "en"
    ? "Open-source tools to verify Bitcoin transactions and keep a record of how your node is run. Starting with credit unions and CDFIs."
    : ogCard.subheadline;

  return new ImageResponse(
    (
      <div style={{
        width: "100%", height: "100%", display: "flex", flexDirection: "column",
        justifyContent: "space-between", padding: "52px 68px 42px",
        background: "linear-gradient(120deg,#171022 40%,#2d1d42 100%)",
        color: "#f6f2ff", fontFamily: "Outfit",
        borderTop: "8px solid #b5ff24",
      }}>
        <img alt="" src={svgImage("BQ-Hero-Orbits.svg")} width={550} height={369}
          style={{ position: "absolute", right: -55, top: 138, opacity: 0.60 }} />
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
          <img alt="Bitcoin Quay" src={svgImage("BQ-Bitcoin-Quay-Pulse.svg")} width={254} height={49} />
          <div style={{ fontFamily: "Plex", fontSize: 18, color: "#b5ff24", padding: "9px 15px",
            border: "1px solid #604777", borderRadius: 6 }}>{ogCard.badge}</div>
        </div>
        <div style={{ display: "flex", flexDirection: "column", gap: 22, maxWidth: 775 }}>
          <div style={{ fontSize: locale === "en" ? 76 : 62, lineHeight: 1.02, letterSpacing: "-0.045em" }}>
            {ogCard.headline}
          </div>
          <div style={{ fontSize: 27, lineHeight: 1.27, maxWidth: 678, color: "#e2d5ee" }}>{summary}</div>
        </div>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 16,
          borderTop: "1px solid #604777", paddingTop: 22, fontSize: 18, color: "#e2d5ee",
          fontFamily: "Plex" }}>
          <span>{ogCard.nonCertShort}</span>
          <span style={{ color: "#b5ff24" }}>{ogCard.domain}</span>
        </div>
      </div>
    ),
    { ...ogSize, fonts: [
      { name: "Outfit", data: pulseAsset("Outfit-Social.ttf"), weight: 400, style: "normal" },
      { name: "Plex", data: pulseAsset("PlexMono.ttf"), weight: 400, style: "normal" },
    ] },
  );
}
