import { FOUNDATIONS } from "./foundations";
import { esc, slug } from "./markdown";
import { type Component, GROUPS } from "./repo";

export type Link = { href: string; title: string };

const TOP: Link[] = [
  { href: "/start/", title: "Start" },
  { href: "/foundations/colour/", title: "Foundations" },
  { href: "/", title: "Components" },
];
export const groupHref = (group: string) => `/group/${slug(group)}/`;
export const foundationHref = (title: string) => `/foundations/${slug(title)}/`;

export const GROUP_LINKS: Link[] = [
  { href: "/", title: "All" },
  ...Object.keys(GROUPS).map((title) => ({ href: groupHref(title), title })),
];
export const foundationLinks = (): Link[] =>
  Object.keys(FOUNDATIONS).map((title) => ({ href: foundationHref(title), title }));
export const componentLinks = (all: Component[]): Link[] => all.map((c) => ({ href: `/${c.id}/`, title: c.title }));

const links = (items: Link[], current: string) =>
  items
    .map(({ href, title }) => `<a href="${href}"${href === current ? ' aria-current="page"' : ""}>${esc(title)}</a>`)
    .join("");

const LOGO = `<svg viewBox="0 0 22 22" width="22" fill="currentColor" aria-hidden="true"><rect width="10" height="10" rx="3"/><rect x="12" width="10" height="10" rx="5"/><rect y="12" width="10" height="10" rx="5"/><rect x="12" y="12" width="10" height="10" rx="3" fill="var(--accent)"/></svg>`;
const SEARCH = `<svg viewBox="0 0 16 16" width="18" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true"><circle cx="7" cy="7" r="4.5"/><path d="M10.5 10.5L14 14"/></svg>`;
const HALF = `<svg viewBox="0 0 16 16" width="18" aria-hidden="true"><circle cx="8" cy="8" r="6.5" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M8 1.5a6.5 6.5 0 0 1 0 13z" fill="currentColor"/></svg>`;

type Page = {
  title: string;
  top: "Start" | "Foundations" | "Components";
  side?: Link[];
  current?: string;
  body: string;
};

export const page = ({ title, top, side = [], current = "", body }: Page) => {
  const main = links(TOP, TOP.find((link) => link.title === top)!.href);
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>${esc(title === "Tilework" ? title : `${title} · Tilework`)}</title>
<link rel="stylesheet" href="/style.css">
<script>document.documentElement.dataset.theme=localStorage.theme||(matchMedia("(prefers-color-scheme:dark)").matches?"dark":"light")</script>
<script src="/script.js" defer></script>
</head>
<body>
<header>
<a class="logo" href="/">${LOGO}Tilework</a>
<nav aria-label="Main">${main}</nav>
<button class="half" id="search" type="button" aria-label="Search" title="Search">${SEARCH}</button>
<button class="half" id="theme" type="button" aria-label="Switch between light and dark" title="Switch between light and dark">${HALF}</button>
<button id="menu" type="button" aria-expanded="false" aria-controls="side">Menu</button>
</header>
<div class="shell${side.length ? "" : " alone"}">
<aside id="side"><nav class="phone" aria-label="Main">${main}</nav>${side.length ? `<nav aria-label="${top}">${links(side, current)}</nav>` : ""}</aside>
<main>${body}</main>
</div>
<dialog id="find" aria-label="Search">
<div class="ask"><input type="search" placeholder="Search" aria-label="Search" autocomplete="off" spellcheck="false"><button type="button">Close</button></div>
<div class="found"></div>
<p role="status"></p>
</dialog>
</body>
</html>
`;
};

export const TABS = { Overview: "", Guidelines: "guidelines/", Code: "code/" };
export type Tab = keyof typeof TABS;
type Tabbed = { title: string; lead: string; top: Page["top"]; side: Link[]; href: string; tab: Tab; body: string };

/** One of the three tabs of a page. */
export const tabbed = ({ title, lead, top, side, href, tab, body }: Tabbed) => {
  const tabs = links(
    Object.entries(TABS).map(([name, path]) => ({ href: href + path, title: name })),
    href + TABS[tab],
  );
  return page({
    title: tab === "Overview" ? title : `${title} ${tab.toLowerCase()}`,
    top,
    side,
    current: href,
    body: `<article><h1>${esc(title)}</h1><p class="lead">${esc(lead)}</p><nav class="tabs2" aria-label="${esc(title)}">${tabs}</nav>${body}</article>`,
  });
};
