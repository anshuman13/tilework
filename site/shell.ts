import { at, esc, line, slug } from "./markdown";
import { LIBS, type Lib } from "./read";

const icon = (drawing: string) => `<svg viewBox="0 0 16 16" aria-hidden="true">${drawing}</svg>`;
export const ICON = {
  next: icon('<path d="m6 3.5 4.5 4.5L6 12.5"/>'),
  back: icon('<path d="M10 3.5 5.5 8l4.5 4.5"/>'),
  find: icon('<circle cx="7" cy="7" r="4.5"/><path d="m10.5 10.5 3.5 3.5"/>'),
  theme: icon('<circle cx="8" cy="8" r="5.5"/><path d="M8 2.5a5.5 5.5 0 0 1 0 11z" fill="currentColor"/>'),
  menu: icon('<path d="M2.5 4.5h11M2.5 8h11M2.5 11.5h11"/>'),
  yes: icon('<path d="m3 8.5 3.2 3.2L13 5"/>'),
  no: icon('<path d="m4 4 8 8M12 4l-8 8"/>'),
};
const LOGO =
  '<svg class="logo" viewBox="0 0 22 22" aria-hidden="true"><rect width="10" height="10" rx="3"/><rect x="12" width="10" height="10" rx="5"/><rect y="12" width="10" height="10" rx="5"/><rect class="v" x="12" y="12" width="10" height="10" rx="3"/></svg>';

export type Item = { href: string; title: string; libs?: Lib[] };
export type Group = { title: string; items: Item[] };
export const TOP: Item[] = [
  { href: "/start/", title: "Get started" },
  { href: "/foundations/", title: "Foundations" },
  { href: "/components/", title: "Components" },
  { href: "/patterns/", title: "Patterns" },
  { href: "/changes/", title: "Changes" },
];
const mark = (item: Item) => (item.libs?.length === 1 ? ` data-only="${item.libs[0]}"` : "");
const link = (item: Item, current: string) =>
  `<a href="${at(item.href)}"${item.href === current ? ' aria-current="page"' : ""}${mark(item)}>${esc(item.title)}</a>`;

const side = (first: Item | undefined, groups: Group[], current: string) =>
  `${first ? link(first, current) : ""}${groups
    .map(({ title, items }) =>
      title
        ? `<details${items.some((x) => x.href === current) ? " open" : ""}><summary>${title}${ICON.next}</summary>${items.map((x) => link(x, current)).join("")}</details>`
        : items.map((x) => link(x, current)).join(""),
    )
    .join("")}`;

/** The pages before and after one, in the order of the list. Pages of only one library are passed over in the other. */
const turn = (all: Item[], current: string) => {
  const here = all.findIndex((x) => x.href === current);
  if (here < 0) return "";
  const both = (lib: Lib) => {
    const shown = (x: Item) => !x.libs || x.libs.includes(lib),
      before = all.slice(0, here).findLast(shown),
      after = all.slice(here + 1).find(shown);
    const card = (item: Item | undefined, kind: string, word: string) =>
      item
        ? `<a class="${kind}" href="${at(item.href)}"><small>${word}</small><b>${kind === "before" ? ICON.back : ""}${esc(item.title)}${kind === "after" ? ICON.next : ""}</b></a>`
        : "";
    return card(before, "before", "Previous") + card(after, "after", "Next");
  };
  const [desktop, phone] = LIBS.map(both);
  return desktop === phone
    ? `<nav class="turn" aria-label="Pages">${desktop}</nav>`
    : LIBS.map((lib, i) => `<nav class="turn" aria-label="Pages" data-only="${lib}">${[desktop, phone][i]}</nav>`).join(
        "",
      );
};

export type Page = {
  title: string;
  section: string;
  href: string;
  body: string;
  lead?: string;
  leads?: Partial<Record<Lib, string>>;
  current?: string;
  first?: Item;
  groups?: Group[];
  path?: Item[];
  tabs?: Item[];
  heads?: { title: string; lib?: Lib }[];
  wide?: boolean;
  home?: boolean;
};
export const h2 = (title: string) => `<h2 id="${slug(title)}">${esc(title)}</h2>`;

/** The headings of a page, with the library they belong to. */
const headings = (body: string) => {
  const found: { title: string; id: string; lib?: string; under: boolean }[] = [];
  let lib: string | undefined;
  for (const m of body.matchAll(/<div data-only="(\w+)">|<!--end-->|<h([23]) id="([^"]*)">(.*?)<\/h\2>/g)) {
    if (m[1]) lib = m[1];
    else if (!m[2]) lib = undefined;
    else found.push({ id: m[3], title: m[4], lib, under: m[2] === "3" });
  }
  return found;
};

/** Gives a heading that comes twice an address of its own. */
const once = (body: string) => {
  const seen = new Map<string, number>();
  return body.replace(/<h([23]) id="([^"]*)"/g, (_, level, id) => {
    const n = (seen.get(id) ?? 0) + 1;
    seen.set(id, n);
    return `<h${level} id="${n > 1 ? `${id}-${n}` : id}"`;
  });
};

/** One sentence under the title, for each library its own when they differ. */
const lead = ({ lead, leads }: Page) =>
  leads && new Set(Object.values(leads)).size > 1
    ? LIBS.map((lib) => (leads[lib] ? `<p class="lead" data-only="${lib}">${line(leads[lib]!)}</p>` : "")).join("")
    : lead
      ? `<p class="lead">${line(lead)}</p>`
      : "";

export const page = (given: Page) => {
  const p = { ...given, body: once(given.body) };
  const { groups = [], current = p.href } = p,
    listed = p.first || groups.length;
  const all = [...(p.first ? [p.first] : []), ...groups.flatMap((g) => g.items)],
    heads = p.wide ? [] : headings(p.body);
  const title = p.home ? "Tilework" : `${p.title} · Tilework`;
  const main = TOP.map((x) => link(x, p.section)).join("");
  const libs = (extra = "") =>
    `<div class="libs ${extra}" role="group" aria-label="Library">${LIBS.map((lib) => `<button type="button" data-lib="${lib}">${lib === "desktop" ? "Desktop" : "Phone"}</button>`).join("")}</div>`;
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>${esc(title)}</title>
<meta name="description" content="${esc(p.lead ?? "One design system for desktop apps in Rust and Android apps in Kotlin.")}">
<link rel="icon" href="${at("/mark.svg")}">
<link rel="stylesheet" href="${at("/style.css")}">
<script>(d=>{d.theme=localStorage.theme||(matchMedia("(prefers-color-scheme:dark)").matches?"dark":"light");const q=new URLSearchParams(location.search).get("lib");d.lib=/^(desktop|phone)$/.test(q)?localStorage.lib=q:localStorage.lib||"desktop"})(document.documentElement.dataset)</script>
<script src="${at("/script.js")}" defer data-base="${at("")}"></script>
</head>
<body>
<a class="skip" href="#main">Go to the content</a>
<header class="top">
<a class="brand" href="${at("/")}">${LOGO}Tilework</a>
<nav aria-label="Main">${main}</nav>
${libs()}
<button type="button" class="find" id="search">${ICON.find}<span>Search</span><kbd>⌘K</kbd></button>
<button type="button" class="round" id="theme" aria-label="Switch between light and dark">${ICON.theme}</button>
<button type="button" class="round" id="menu" aria-label="Menu" aria-expanded="false" aria-controls="side">${ICON.menu}</button>
</header>
<div class="shell${listed ? "" : " alone"}${p.home ? " home" : ""}">
<aside id="side"><nav class="small" aria-label="Main">${main}</nav>${listed ? `<nav aria-label="${esc(TOP.find((x) => x.href === p.section)?.title ?? "Pages")}">${side(p.first, groups, current)}</nav>` : ""}</aside>
<main id="main" class="${p.wide ? "whole" : ""}">
<article>
${p.path ? `<nav class="path" aria-label="Path">${p.path.map((x) => `<a href="${at(x.href)}">${esc(x.title)}</a>${ICON.next}`).join("")}<span>${esc(p.title)}</span></nav>` : ""}
${p.home ? "" : `<h1>${esc(p.title)}</h1>${lead(p)}`}
${listed ? libs("under") : ""}
${p.tabs ? `<nav class="tabs" aria-label="${esc(p.title)}">${p.tabs.map((x) => link(x, p.href)).join("")}</nav>` : ""}
${p.body.replace(/<!--end-->/g, "")}
${listed ? turn(all, current) : ""}
</article>
${heads.length > 1 ? `<nav class="toc" aria-label="On this page"${heads[0].lib && heads.every((h) => h.lib === heads[0].lib) ? ` data-only="${heads[0].lib}"` : ""}>${heads.map((h) => `<a href="#${h.id}"${h.under ? ' class="under"' : ""}${h.lib ? ` data-only="${h.lib}"` : ""}>${h.title}</a>`).join("")}</nav>` : ""}
</main>
</div>
<footer class="foot"><span>Tilework is open source under the MIT licence.</span><a href="${at("/licences/")}">Licences</a></footer>
<dialog id="find" aria-label="Search">
<div class="ask">${ICON.find}<input type="search" placeholder="Find a component, guide or pattern" aria-label="Search" autocomplete="off" spellcheck="false"><button type="button">Close</button></div>
<div class="found"></div><p role="status"></p>
</dialog>
</body>
</html>
`;
};
