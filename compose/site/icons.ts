import own from "../tokens/icons.json";
import lucide from "../tokens/lucide.json";
import { read } from "./repo";

const LUCIDE: Record<string, { d: string; filled?: boolean }> = lucide.icons;
const OWN: Record<string, { d?: string; solid?: string }> = own.icons;
const GLYPHS: Record<string, string> = Object.fromEntries(
  [...read("tokens/codicon.css").matchAll(/\.codicon-([\w-]+):before\s*\{\s*content:\s*"\\([0-9a-f]+)"/g)].map((m) => [
    m[1],
    m[2],
  ]),
);

/** Lines on a grid of 24 for the drawings, where the library itself takes the icon from its font. */
const LINES: Record<string, string> = {
  "arrow-left": "M19 12H5M11 6l-6 6 6 6",
  bell: "M6 9a6 6 0 0 1 12 0c0 5 2 6 2 8H4c0-2 2-3 2-8M10 20h4",
  calendar: "M5 5h14a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1M4 10h16M8 3v4M16 3v4",
  check: "M5 13l4 4L19 7",
  "chevron-down": "M6 9l6 6 6-6",
  "chevron-right": "M9 6l6 6-6 6",
  "chevron-up": "M6 15l6-6 6 6",
  clock: "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0M12 7v5l3 2",
  edit: "M4 20l1-5L16 4l4 4L9 19zM13 7l4 4",
  file: "M13 3H6v18h12V8zM13 3v5h5",
  gear: "M6 12a6 6 0 1 0 12 0a6 6 0 1 0-12 0M10 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0M12 3v3M12 18v3M3 12h3M18 12h3M6 6l2 2M16 16l2 2M18 6l-2 2M8 16l-2 2",
  heart: "M12 20C7 16 3 13 3 9a4 4 0 0 1 9-2a4 4 0 0 1 9 2c0 4-4 7-9 11z",
  info: "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0M12 11v5M12 8v.1",
  note: "M5 4h14v10l-6 6H5zM13 20v-6h6",
  person: "M8 8a4 4 0 1 0 8 0a4 4 0 1 0-8 0M4 20c0-4 4-6 8-6s8 2 8 6",
  remove: "M5 12h14",
  "star-empty": "M12 3l2.700 5.700 6.300.8-4.600 4.300 1.200 6.200L12 17l-5.600 3 1.200-6.200L3 9.500l6.300-.8z",
  trash: "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5",
  warning: "M12 4L3 20h18zM12 10v5M12 17v.1",
};

const svg = (d: string | undefined, size: number, solid?: string) => {
  const line = `fill="none" stroke="currentColor" stroke-width="${(33 / size).toFixed(2)}" stroke-linecap="round" stroke-linejoin="round"`;
  const parts =
    (solid ? `<path d="${solid}" fill="currentColor" fill-rule="evenodd"/>` : "") +
    (d ? `<path d="${d}" ${line}/>` : "");
  return `<svg class="ic" width="${size}" height="${size}" viewBox="1 1 22 22" aria-hidden="true">${parts}</svg>`;
};

/** An icon of a drawing, always as lines. */
export const icon = (name: string, size = 18) => {
  const found = LUCIDE[name];
  if (found) return found.filled ? svg(undefined, size, found.d) : svg(found.d, size);
  if (OWN[name]) return svg(OWN[name].d, size, OWN[name].solid);
  if (!LINES[name]) throw new Error(`No drawing for the icon ${name}`);
  return svg(LINES[name], size);
};

/** An icon exactly as the library shows it. */
export const realIcon = (name: string, size: number) =>
  LUCIDE[name] || OWN[name]
    ? icon(name, size)
    : `<i class="ic cd" style="font-size:${size}px" aria-hidden="true">&#x${GLYPHS[name]};</i>`;

export const ICONS = [...new Set([...Object.keys(GLYPHS), ...Object.keys(LUCIDE), ...Object.keys(OWN)])].sort();
