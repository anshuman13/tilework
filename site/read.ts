import { readFileSync } from "node:fs";
import { join } from "node:path";

export const ROOT = join(import.meta.dir, "..");
export const read = (path: string) => readFileSync(join(ROOT, path), "utf8");
export const LIBS = ["desktop", "phone"] as const;
export type Lib = (typeof LIBS)[number];
export type Mode = "light" | "dark";
const FOLDER = { desktop: "gpui", phone: "compose" };

/** One Markdown page of a library, or a shared guide. */
export type Doc = {
  slug: string;
  title: string;
  summary: string;
  group: string;
  names: string[];
  also: string[];
  body: string;
  images: string;
};

const list = (text = "") =>
  text
    .replace(/[[\]]/g, "")
    .split(",")
    .map((x) => x.trim())
    .filter(Boolean);
export const doc = (folder: string, slug: string): Doc => {
  const text = read(`${folder}/${slug}.md`),
    head = text.match(/^---\n([\s\S]*?)\n---\n/)!;
  const field = Object.fromEntries(
    head[1].split("\n").map((line) => [line.slice(0, line.indexOf(":")), line.slice(line.indexOf(":") + 1).trim()]),
  );
  return {
    slug,
    title: field.title,
    summary: field.summary,
    group: field.group,
    names: list(field.names),
    also: list(field.also),
    body: text.slice(head[0].length).replace(/<!--.*?-->\n?|<\/?details>\n?|<summary>.*?<\/summary>\n?/g, ""),
    images: `${folder}/images`,
  };
};

/** The text under each `##` heading of a page, in its order. */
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

export const GROUPS: Record<string, string> = {
  Controls: "Press, pick and turn on or off.",
  Fields: "Type or choose a value.",
  Navigation: "Move between pages and parts of a page.",
  "Over the page": "Ask, pick or show something above the page.",
  Content: "Show text, numbers and what is going on.",
  Layout: "Frame a window or screen and divide it.",
};
/** Where a component stands that only the phone library has. */
const PHONE_GROUPS: Record<string, string> = {
  fab: "Controls",
  "swipe-row": "Controls",
  "inline-field": "Fields",
  "nav-bar": "Navigation",
  "nav-rail": "Navigation",
  "floating-bar": "Navigation",
  "floating-header": "Navigation",
  "side-drawer": "Navigation",
  "pull-to-refresh": "Navigation",
  "text-dialog": "Over the page",
  "page-sheet": "Over the page",
  "form-sheet": "Over the page",
  "filter-sheet": "Over the page",
  picker: "Over the page",
  "stat-tile": "Content",
  "key-value-list": "Content",
  meter: "Content",
  "round-card": "Content",
  markdown: "Content",
  carousel: "Content",
  steps: "Content",
  "status-dot": "Content",
  "page-header": "Layout",
  theme: "Layout",
  "app-scaffold": "Layout",
  "page-layout": "Layout",
};
/** What to take when a component is only in the other library. */
export const INSTEAD: Record<string, string> = {
  "floating-header": "page-header",
  "round-card": "card",
  fab: "button",
  "inline-field": "text-field",
  "nav-bar": "sidebar",
  "nav-rail": "sidebar",
  "floating-bar": "sidebar",
  "filter-sheet": "filter-bar",
  "filter-bar": "filter-sheet",
  picker: "search-menu",
  "search-menu": "picker",
  "side-drawer": "sidebar",
  "swipe-row": "menu",
  "stat-tile": "stat",
  "key-value-list": "description-list",
  meter: "progress",
  "status-dot": "badge",
  steps: "timeline",
  "text-dialog": "dialog",
  "page-sheet": "sheet",
  "form-sheet": "sheet",
  "app-scaffold": "page",
  "page-header": "page",
  toolbar: "page-header",
  sidebar: "nav-bar",
  "document-tabs": "tabs",
  pagination: "load-more",
  "hover-card": "popover",
  note: "banner",
  "changed-elsewhere": "banner",
  "description-list": "key-value-list",
  stat: "stat-tile",
  page: "app-scaffold",
  "window-bar": "page-header",
  "setting-row": "list-row",
  "long-list": "list-row",
  "command-palette": "search-field",
};

export type Component = { slug: string; title: string; group: string } & Partial<Record<Lib, Doc>>;
export const components = (): Component[] => {
  const order = LIBS.map((lib) => JSON.parse(read(`${FOLDER[lib]}/docs/components/index.json`)) as string[]);
  const all = new Map<string, Component>();
  for (const [i, lib] of LIBS.entries())
    for (const slug of order[i]) {
      const page = doc(`${FOLDER[lib]}/docs/components`, slug),
        group = all.get(slug)?.group ?? (lib === "desktop" ? page.group : PHONE_GROUPS[slug]);
      if (!GROUPS[group]) throw new Error(`${slug} has no group: add it to PHONE_GROUPS`);
      all.set(slug, { slug, title: page.title, group, ...all.get(slug), [lib]: page });
    }
  return Object.keys(GROUPS).flatMap((group) => [...all.values()].filter((c) => c.group === group));
};

export const patterns = () =>
  (JSON.parse(read("gpui/docs/patterns/index.json")) as string[]).map((slug) => doc("gpui/docs/patterns", slug));

type Role = { desktop?: string[]; phone?: string[]; names?: Record<string, string>; light: string; dark: string };
const ROLES: Record<string, Role> = JSON.parse(read("tokens/colours.json")).roles;
export const role = (name: string, mode: Mode) => ROLES[name][mode];
const BY_NAME = new Map(
  Object.values(ROLES).flatMap((r) =>
    [...(r.desktop ?? []), ...Object.keys(r.names ?? {})].map((name) => [name, r] as const),
  ),
);
/** A colour by its name in the desktop library, with its name on the phone. */
export const token = (name: string) => BY_NAME.get(name);
