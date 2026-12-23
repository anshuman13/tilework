import { readdirSync } from "fs";
import { componentCode, componentGuidelines, componentOverview } from "./component";
import { FOUNDATIONS } from "./foundations";
import { esc, rich } from "./markdown";
import { type Component, components, FONTS, GROUPS, IMAGES, type Mode, read, role, sections } from "./repo";
import { foundationHref, foundationLinks, GROUP_LINKS, groupHref, page } from "./shell";
import { thumb } from "./thumbs";

const VARIABLES: Record<string, string> = {
  page: "page", field: "field", hover: "hover", sel: "selected", line: "border", line2: "outline", fg: "text",
  muted: "muted", accent: "accent", soft: "accentSoft", ink: "primary", onink: "onPrimary", ok: "done", err: "failed",
  warn: "waiting", okc: "doneContainer", errc: "failedContainer", warnc: "waitingContainer", infc: "infoContainer",
  kw: "synKeyword", str: "synString", num: "synNumber", ty: "synType", ctl: "control", card: "groupCard", over: "overlay",
  snack: "snackbar", onsnack: "onSnackbar", snacka: "snackbarAction", c1: "chart1",
};
const variables = (mode: Mode) => [
  `color-scheme:${mode}`,
  // In the dark palette `side` is the page itself, so pictures would have no edge.
  `--side:${mode === "dark" ? role("card", mode) : role("side", mode)}`,
  ...Object.entries(VARIABLES).map(([name, from]) => `--${name}:${role(from, mode)}`),
].join(";");
const style = () => `:root{${variables("light")}}\n:root[data-theme=dark]{${variables("dark")}}\n${read("site/style.css")}${read("site/thumbs.css")}`;

const cards = (all: Component[]) => `<div class="cards">${all.map(c =>
  `<a href="/${c.id}/">${thumb(c.id)}<strong>${esc(c.title)}</strong></a>`).join("")}</div>`;

const overview = (all: Component[]) => page({
  title: "Tilework",
  top: "Components",
  side: GROUP_LINKS,
  current: "/",
  body: `<h1>Components</h1>${Object.keys(GROUPS).map(group =>
    `<h2>${group}</h2>${cards(all.filter(c => c.group === group))}`).join("")}`,
});

const group = (title: string, all: Component[]) => page({
  title,
  top: "Components",
  side: GROUP_LINKS,
  current: groupHref(title),
  body: `<h1>${title}</h1><p class="lead">${GROUPS[title]}</p>${cards(all.filter(c => c.group === title))}`,
});

/** Turns the code name of a component into a link to its page. */
const linked = (html: string, all: Component[]) => html.replace(/<code>(\w+)<\/code>/g, (code, name) => {
  const found = all.find(c => c.names.includes(name));
  return found ? `<a href="/${found.id}/">${code}</a>` : code;
});

const foundation = (title: string, all: Component[]) => {
  const { lead, parts } = FOUNDATIONS[title];
  return page({
    title,
    top: "Foundations",
    side: foundationLinks(),
    current: foundationHref(title),
    body: `<article><h1>${title}</h1><p class="lead">${lead}</p>${Object.entries(parts()).map(([name, html]) =>
      `<h2>${name}</h2>${linked(html, all)}`).join("")}</article>`,
  });
};

const start = (all: Component[]) => {
  const readme = sections(read("README.md")), choosing = sections(read("docs/components.md"))["Choosing a control"];
  return page({
    title: "Start",
    top: "Start",
    body: `<article><h1>Start</h1><p class="lead">Add the library to an app and wrap the app in its theme.</p>
<h2>Add it to your app</h2>${rich(readme["Use it"])}
<h2>Icons</h2>${rich(readme.Icons)}
<h2>Choosing a control</h2>${linked(rich(choosing), all)}</article>`,
  });
};

const searchIndex = (all: Component[]) => JSON.stringify([
  ...all.map(c => ({ title: c.title, href: `/${c.id}/`, kind: c.group, words: c.names.join(" ") })),
  ...foundationLinks().map(link => ({ ...link, kind: "Foundations", words: "" })),
  { title: "Start", href: "/start/", kind: "", words: "install set up" },
]);

/** Every address of the site with what makes its content. A page is only made when it is asked for. */
export const routes = (): Map<string, () => string | Bun.BunFile> => {
  const all = components(), out = new Map<string, () => string | Bun.BunFile>();
  out.set("/", () => overview(all));
  out.set("/start/", () => start(all));
  for (const title of Object.keys(GROUPS)) out.set(groupHref(title), () => group(title, all));
  for (const title of Object.keys(FOUNDATIONS)) out.set(foundationHref(title), () => foundation(title, all));
  for (const c of all) {
    out.set(`/${c.id}/`, () => componentOverview(c, all));
    out.set(`/${c.id}/guidelines/`, () => componentGuidelines(c, all));
    out.set(`/${c.id}/code/`, () => componentCode(c, all));
  }
  out.set("/style.css", style);
  out.set("/script.js", () => read("site/script.js"));
  out.set("/search.json", () => searchIndex(all));
  for (const font of ["inter", "jetbrains_mono", "codicon"]) out.set(`/fonts/${font}.ttf`, () => Bun.file(`${FONTS}/tilework_${font}.ttf`));
  for (const file of readdirSync(IMAGES).filter(name => name.endsWith(".png"))) out.set(`/images/${file}`, () => Bun.file(`${IMAGES}/${file}`));
  return out;
};
