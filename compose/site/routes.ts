import { readdirSync } from "node:fs";
import { componentCode, componentGuidelines, componentOverview } from "./component";
import { FOUNDATIONS } from "./foundations";
import { esc, rich } from "./markdown";
import { type Component, components, FONTS, GROUPS, IMAGES, type Mode, read, role, sections } from "./repo";
import { foundationHref, foundationLinks, GROUP_LINKS, groupHref, page, TABS, type Tab, tabbed } from "./shell";
import { thumb } from "./thumbs";

const VARIABLES: Record<string, string> = {
  page: "page",
  field: "field",
  hover: "hover",
  sel: "selected",
  line: "border",
  line2: "outline",
  fg: "text",
  muted: "muted",
  accent: "accent",
  soft: "accentSoft",
  ink: "primary",
  onink: "onPrimary",
  ok: "done",
  err: "failed",
  warn: "waiting",
  okc: "doneContainer",
  errc: "failedContainer",
  warnc: "waitingContainer",
  infc: "infoContainer",
  kw: "synKeyword",
  str: "synString",
  num: "synNumber",
  ty: "synType",
  ctl: "control",
  card: "groupCard",
  over: "overlay",
  snack: "snackbar",
  onsnack: "onSnackbar",
  snacka: "snackbarAction",
  c1: "chart1",
};
const variables = (mode: Mode) =>
  [
    `color-scheme:${mode}`,
    // In the dark palette `side` is the page itself, so pictures would have no edge.
    `--side:${mode === "dark" ? role("card", mode) : role("side", mode)}`,
    ...Object.entries(VARIABLES).map(([name, from]) => `--${name}:${role(from, mode)}`),
  ].join(";");
const style = () =>
  `:root,.light-colours{${variables("light")}}\n:root[data-theme=dark],.dark-colours{${variables("dark")}}\n${read("site/style.css")}${read("site/thumbs.css")}`;

const cards = (all: Component[]) =>
  `<div class="cards">${all
    .map((c) => `<a href="/${c.id}/">${thumb(c.id)}<strong>${esc(c.title)}</strong></a>`)
    .join("")}</div>`;

const overview = (all: Component[]) =>
  page({
    title: "Tilework",
    top: "Components",
    side: GROUP_LINKS,
    current: "/",
    body: `<h1>Components</h1>${Object.keys(GROUPS)
      .map((group) => `<h2>${group}</h2>${cards(all.filter((c) => c.group === group))}`)
      .join("")}`,
  });

const group = (title: string, all: Component[]) =>
  page({
    title,
    top: "Components",
    side: GROUP_LINKS,
    current: groupHref(title),
    body: `<h1>${title}</h1><p class="lead">${GROUPS[title]}</p>${cards(all.filter((c) => c.group === title))}`,
  });

/** Turns the code name of a component into a link to its page. */
const linked = (html: string, all: Component[]) =>
  html.replace(/<code>(\w+)<\/code>/g, (code, name) => {
    const found = all.find((c) => c.names.includes(name));
    return found ? `<a href="/${found.id}/">${code}</a>` : code;
  });

const foundation = (title: string, tab: Tab, all: Component[]) => {
  const { lead, [tab.toLowerCase() as Lowercase<Tab>]: parts } = FOUNDATIONS[title];
  return tabbed({
    title,
    lead,
    top: "Foundations",
    side: foundationLinks(),
    href: foundationHref(title),
    tab,
    body: Object.entries(parts())
      .map(([name, html]) => `${name && `<h2>${name}</h2>`}${linked(html, all)}`)
      .join(""),
  });
};

const start = () =>
  page({
    title: "Start",
    top: "Start",
    body: `<article class="start"><h1>Start</h1><p class="lead">Three steps to the first screen.</p>${rich(sections(read("README.md"))["Use it"]).replace("docs/foundations.md#themes", foundationHref("Colour"))}</article>`,
  });

/** What people need, from the table in docs/components.md, with each component that does it. */
const needs = (all: Component[]) => {
  const rows = sections(read("docs/components.md"))
    ["Choosing a control"].split("\n")
    .slice(2)
    .map((row) => row.split("|").map((cell) => cell.trim()));
  return rows.flatMap(([, need, use]) => {
    const found = [...use.matchAll(/`(\w+)`/g)].map(([, name]) => all.find((c) => c.names.includes(name)));
    if (!found.length || found.includes(undefined))
      throw new Error(`docs/components.md names an unknown component for "${need}"`);
    return [...new Set(found)].map((c, i) => ({
      title: need,
      href: `/${c!.id}/`,
      kind: c!.title,
      words: "",
      ...(i ? {} : { help: true }),
    }));
  });
};

const searchIndex = (all: Component[]) =>
  JSON.stringify([
    ...all.map((c) => ({ title: c.title, href: `/${c.id}/`, kind: c.group, words: c.names.join(" ") })),
    ...foundationLinks().map((link) => ({ ...link, kind: "Foundations", words: FOUNDATIONS[link.title].words })),
    { title: "Start", href: "/start/", kind: "", words: "install set up" },
    ...needs(all),
  ]);

/** Every address of the site with what makes its content. A page is only made when it is asked for. */
export const routes = (): Map<string, () => string | Bun.BunFile> => {
  const all = components(),
    out = new Map<string, () => string | Bun.BunFile>();
  out.set("/", () => overview(all));
  out.set("/start/", start);
  for (const title of Object.keys(GROUPS)) out.set(groupHref(title), () => group(title, all));
  for (const title of Object.keys(FOUNDATIONS)) {
    for (const tab of Object.keys(TABS) as Tab[])
      out.set(foundationHref(title) + TABS[tab], () => foundation(title, tab, all));
  }
  for (const c of all) {
    out.set(`/${c.id}/`, () => componentOverview(c, all));
    out.set(`/${c.id}/guidelines/`, () => componentGuidelines(c, all));
    out.set(`/${c.id}/code/`, () => componentCode(c, all));
  }
  out.set("/style.css", style);
  out.set("/script.js", () => read("site/script.js"));
  out.set("/search.json", () => searchIndex(all));
  for (const font of ["inter", "jetbrains_mono", "codicon"])
    out.set(`/fonts/${font}.ttf`, () => Bun.file(`${FONTS}/tilework_${font}.ttf`));
  for (const file of readdirSync(IMAGES).filter((name) => name.endsWith(".png")))
    out.set(`/images/${file}`, () => Bun.file(`${IMAGES}/${file}`));
  return out;
};
