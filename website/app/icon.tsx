import { ImageResponse } from "next/og";
import { svgImage } from "@/lib/share-art";

export const size = { width: 32, height: 32 };
export const contentType = "image/png";

export default function Icon() {
  return new ImageResponse(
    <img alt="" src={svgImage("BQ-Favicon.svg")} width={size.width} height={size.height} />,
    { ...size },
  );
}
