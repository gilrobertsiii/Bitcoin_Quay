import { readFileSync } from "node:fs";
import { join } from "node:path";

export function pulseAsset(name: string) {
  return readFileSync(join(process.cwd(), "public", "pulse", name));
}

export function svgImage(name: string) {
  return `data:image/svg+xml;base64,${pulseAsset(name).toString("base64")}`;
}
