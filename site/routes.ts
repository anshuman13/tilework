import { readdirSync } from "node:fs";
import { join } from "node:path";
import { href } from "./component";
import { foundationHref, foundationPages, foundations } from "./foundations";
import { links, pictures, slug } from "./markdown";
import {
  changesPage,
  componentPages,
  componentsPage,
  homePage,
  licencesPage,
  notFound,
  patternHref,
  patternPages,
  startPage,
} from "./pages";
import { components, LIBS, type Mode, patterns, read, role } from "./read";

const VARS: Record<string, string> = {
  page: "page",
  side: "side",
  raised: "overlay",
  field: "field",
  hover: "hover",
  selected: "selected",
  rule: "border",
  edge: "outline",
  text: "text",
  strong: "strong",
  muted: "muted",
  accent: "accent",
  primary: "primary",
  "on-primary": "onPrimary",
  ok: "done",
  err: "failed",
  scrim: "scrim",
  "s-word": "synKeyword",
  "s-string": "synString",
  "s-number": "synNumber",
  "s-type": "synType",
};
const vars = (mode: Mode) =>
  `color-scheme:${mode};${Object.entries(VARS)
    .map(([name, from]) => `--${name}:${role(from, mode)}`)
    .join(";")}`;
const style = () => `:root{${vars("light")}}\n:root[data-theme=dark]{${vars("dark")}}\n${read("site/style.css")}`;

/** Words people look for that a page does not use as a heading. */
const ALSO: Record<string, string> = {
  sizing: "spacing padding gap margin height",
  colour: "color palette",
  corners: "radius rounded shadow",
  typography: "font text size",
  theming: "dark light accent",
};
const heads = (body: string) => [...body.matchAll(/^###? (.+)$/gm)].map(([, head]) => head);
/** The headings and code names of a made page, so search finds a colour or a size by its name. */
const named = (html: string) =>
  [...new Set([...html.matchAll(/<(h2|h3|code)[^>]*>([^<]{2,60})</g)].map(([, , name]) => name))].join(" ");

/** Every address of the site with what makes its content. */
export const routes = (): Map<string, () => string | Bun.BunFile> => {
  const all = components(),
    rules = patterns(),
    guides = foundations(),
    out = new Map<string, () => string | Bun.BunFile>();
  const file = (path: string) => () => Bun.file(join(import.meta.dir, path));
  links((name, hash) => {
    if (all.some((c) => c.slug === name)) return href(name) + hash;
    if (rules.some((d) => d.slug === name)) return patternHref(name);
    if (name === "foundations") return foundationHref(hash === "#themes" ? "theming" : "principles");
    const at = name === "surfaces" ? "corners" : name;
    if (guides.some((g) => g.slug === at)) return foundationHref(at);
    if (name === "components" || name === "patterns") return `/${name}/`;
  });
  out.set("/", () => homePage(all));
  out
    .set("/start/", startPage)
    .set("/changes/", changesPage)
    .set("/licences/", licencesPage)
    .set("/404.html", notFound)
    .set("/components/", () => componentsPage(all));
  for (const [path, make] of [...foundationPages(), ...patternPages(), ...all.flatMap((c) => componentPages(c, all))])
    out.set(path, make);
  out.set("/style.css", style).set("/script.js", file("script.js")).set("/mark.svg", file("mark.svg"));
  out.set("/search.json", () =>
    JSON.stringify([
      ...all.map((c) => ({
        title: c.title,
        href: href(c.slug),
        kind: c.group,
        line: (c.desktop ?? c.phone)!.summary,
        words: LIBS.flatMap((lib) => [
          ...(c[lib]?.names ?? []),
          ...(c[lib]?.also ?? []),
          ...heads(c[lib]?.body ?? ""),
        ]).join(" "),
        libs: LIBS.filter((lib) => c[lib]),
      })),
      ...guides.map((g) => ({
        title: g.title,
        href: foundationHref(g.slug),
        kind: "Foundations",
        line: g.lead,
        words: `${ALSO[g.slug] ?? ""} ${named(String(out.get(foundationHref(g.slug))!()))}`,
        libs: LIBS,
      })),
      ...rules.map((d) => ({
        title: d.title,
        href: patternHref(d.slug),
        kind: "Patterns",
        line: d.summary,
        words: [...d.also, ...heads(d.body)].join(" "),
        libs: LIBS,
      })),
      {
        title: "Get started",
        href: "/start/",
        kind: "",
        line: "Add a library and open a first window or screen.",
        words: "install set up",
        libs: LIBS,
      },
    ]),
  );
  for (const font of readdirSync(join(import.meta.dir, "fonts")).filter((x) => x.endsWith(".woff2")))
    out.set(`/fonts/${font}`, file(`fonts/${font}`));
  return out;
};
export { pictures, slug };
