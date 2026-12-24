import { readFileSync } from "node:fs";
import { join } from "node:path";
import colours from "../tokens/colours.json";
import docs from "../tokens/docs.json";
import sizes from "../tokens/sizes.json";

export const ROOT = join(import.meta.dir, "..");
export const IMAGES = join(ROOT, "docs/components/images");
export const FONTS = join(ROOT, "tilework/src/main/res/font");
export const read = (path: string) => readFileSync(join(ROOT, path), "utf8");
type Named<T> = Record<string, T>;
export const SIZES: {
  dp: Named<number>;
  ms: Named<number>;
  easing: Named<number[]>;
  type: Named<{ size: number; line: number; weight: number }>;
} = sizes;
export const DOCS: { sizes: Record<string, string>; colours: Record<string, string> } = docs;
export type Mode = "light" | "dark";

type Role = { light: string; dark: string; phone?: string[] };
const ROLES: Record<string, Role> = colours.roles;
export const role = (name: string, mode: Mode): string => ROLES[name][mode];

/** The name of a colour in code, such as `fgMuted`, with the role it comes from. */
export const COLOURS: Record<string, string> = Object.fromEntries(
  Object.entries(ROLES).flatMap(([name, value]) => (value.phone ?? []).map((n) => [n, name])),
);
export const colour = (name: string, mode: Mode) => role(COLOURS[name], mode);

export const GROUPS: Record<string, string> = {
  Actions: "Start something or open another page.",
  Input: "Type, pick and turn things on or off.",
  Navigation: "Move between the pages of an app.",
  Content: "Show lists, numbers, text and pictures.",
  Feedback: "Say what happened, what is loading and what went wrong.",
  Overlays: "Ask, pick or show details over the page.",
  Layout: "Set the theme, frame a screen and divide it.",
};

export type Component = {
  id: string;
  title: string;
  group: string;
  summary: string;
  names: string[];
  related: string[];
  body: string;
};

const names = (list = "") =>
  list
    .replace(/[[\]]/g, "")
    .split(",")
    .map((n) => n.trim())
    .filter(Boolean);

const component = (id: string): Component => {
  const text = read(`docs/components/${id}.md`);
  const head = text.match(/^---\n([\s\S]*?)\n---\n/)!;
  const field = Object.fromEntries(
    head[1].split("\n").map((line) => {
      const colon = line.indexOf(":");
      return [line.slice(0, colon), line.slice(colon + 1).trim()];
    }),
  );
  if (!GROUPS[field.group]) throw new Error(`${id}.md has an unknown group: ${field.group}`);
  return {
    id,
    title: field.title,
    group: field.group,
    summary: field.summary,
    names: names(field.names),
    related: names(field.related),
    body: text.slice(head[0].length).replace(/<!--.*?-->\n?/g, ""),
  };
};

export const components = (): Component[] => JSON.parse(read("docs/components/index.json")).map(component);

/** The text under each `##` heading of a page. */
export const sections = (markdown: string): Record<string, string> =>
  Object.fromEntries(
    markdown
      .split(/^## /m)
      .slice(1)
      .map((part) => {
        const end = part.indexOf("\n");
        return [part.slice(0, end).trim(), part.slice(end + 1).trim()];
      }),
  );
