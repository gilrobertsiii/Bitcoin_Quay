import { ImageResponse } from "next/og";
import { svgImage } from "@/lib/share-art";

export const size = { width: 180, height: 180 };
export const contentType = "image/png";

export default function Icon() {
  return new ImageResponse(
    <img alt="" src={svgImage("BQ-Touch-Icon.svg")} width={size.width} height={size.height} />,
    { ...size },
  );
}
