import { at, blocks, bullets, esc, keys, line, note, only, rest, rich, stage } from "./markdown";
import { type Component, type Doc, GROUPS, INSTEAD, LIBS, type Lib, sections } from "./read";
import { type Group, h2, ICON, type Page, page } from "./shell";

export const FIRST = { href: "/components/", title: "Overview" };
export const href = (slug: string) => `/components/${slug}/`;
export const has = (c: Component) => LIBS.filter((lib) => c[lib]);
export const list = (all: Component[]): Group[] =>
  Object.keys(GROUPS).map((title) => ({
    title,
    items: all.filter((c) => c.group === title).map((c) => ({ href: href(c.slug), title: c.title, libs: has(c) })),
  }));
const TABS = [
  ["Overview", ""],
  ["Guidelines", "guidelines/"],
  ["API", "api/"],
] as const;

/** The picture that shows a component in one look. */
export const cover = (d: Doc) => {
  const text = sections(d.body),
    found = [text.Example, text.Variants, text["When to use"], text.States]
      .flatMap((part) => blocks(part ?? ""))
      .find((b) => "image" in b);
  if (!found || !("image" in found)) throw new Error(`${d.images}: ${d.slug} has no picture`);
  return found;
};
const part = (title: string, html: string) => html && h2(title) + html;

/** When to use a component, beside what to take in its place. */
export const usage = (d: Doc) => {
  const text = sections(d.body),
    side = (title: string, items: string[]) =>
      items.length ? `<div><h3>${title}</h3><ul>${items.map((x) => `<li>${line(x)}</li>`).join("")}</ul></div>` : "";
  return part(
    "When to use",
    `<div class="use">${side(
      "Use it",
      bullets(text["When to use"]).map((x) => x.replace(/\n[\s\S]*/, "")),
    )}${side("Use something else", bullets(text["When not to use"]))}</div>${rich(rest(text["When to use"]), d.images)}`,
  );
};

const overview = (d: Doc) => {
  const text = sections(d.body);
  return [
    `<div class="first">${rich(text.Example, d.images)}</div>`,
    usage(d),
    part("Variants", rich(text.Variants ?? "", d.images)),
    part("States", rich(text.States ?? "", d.images)),
  ].join("");
};

/** What to do beside what not to do: a card for each rule with a picture, and a list of the others. */
export const advice = (markdown: string, images: string) => {
  const cards: string[] = [],
    lists = { yes: [] as string[], no: [] as string[] };
  let shot = "";
  for (const b of blocks(markdown)) {
    if ("image" in b) shot = stage(`${images}/${b.image}`, b.alt, { tall: 220, wide: 340 });
    else if ("text" in b)
      for (const text of bullets(b.text)) {
        const kind = /^(\*\*)?Don['’]t/.test(text) ? "no" : "yes",
          rule = `${ICON[kind]}<span>${line(text)}</span>`;
        if (shot) cards.push(`<div class="${kind}">${shot}<p>${rule}</p></div>`);
        else lists[kind].push(`<li>${rule}</li>`);
        shot = "";
      }
  }
  const list = (kind: "yes" | "no") => (lists[kind].length ? `<ul class="${kind}">${lists[kind].join("")}</ul>` : "");
  return `${cards.length ? `<div class="advice">${cards.join("")}</div>` : ""}<div class="advise">${list("yes")}${list("no")}</div>`;
};

const guidelines = (d: Doc) => {
  const text = sections(d.body);
  return [
    part("Do and don't", advice(text["Do and don't"] ?? "", d.images)),
    part("Keyboard", keys(rich(text.Keyboard ?? "", d.images))),
    part("Accessibility", rich(text.Accessibility ?? "", d.images)),
  ].join("");
};
/** The names at the top lead to their tables. */
const api = (d: Doc, lib: Lib) => {
  const html = rich(sections(d.body).API ?? "", d.images)
      .replace(/<h3/g, "<h2")
      .replace(/<\/h3>/g, "</h2>")
      .replace(/<td>required<\/td>/g, '<td class="must">Required</td>'),
    ids = [...html.matchAll(/<h2 id="([^"]+)">([^<]+)/g)];
  return `${ids.length > 1 ? `<p class="names">${ids.map(([, id, name]) => `<a href="#${lib === "phone" ? "phone-" : ""}${id}">${name}</a>`).join("")}</p>` : ""}<div class="api">${html}</div>`;
};

const missing = (c: Component, lib: Lib, all: Component[]) => {
  const other = all.find((x) => x.slug === INSTEAD[c.slug] && x[lib]);
  return note(
    "info",
    `Only in the ${lib === "desktop" ? "phone" : "desktop"} library`,
    `<p>${other ? `Here, use <a href="${at(href(other.slug))}">${esc(other.title)}</a>.` : `The ${lib} library has no part for this.`}</p><p><button type="button" class="btn" data-lib="${lib === "desktop" ? "phone" : "desktop"}">Show the ${lib === "desktop" ? "phone" : "desktop"} version</button></p>`,
  );
};

export const componentPages = (c: Component, all: Component[]): [string, () => string][] =>
  TABS.map(([title, path]) => [
    href(c.slug) + path,
    () =>
      page({
        title: c.title,
        lead: (c.desktop ?? c.phone)!.summary,
        leads: { desktop: (c.desktop ?? c.phone)!.summary, phone: (c.phone ?? c.desktop)!.summary },
        section: "/components/",
        href: href(c.slug) + path,
        current: href(c.slug),
        first: FIRST,
        groups: list(all),
        path: [
          { href: "/components/", title: "Components" },
          { href: `/components/#${c.group.toLowerCase().replace(/ /g, "-")}`, title: c.group },
        ],
        tabs: TABS.map(([title, path]) => ({ href: href(c.slug) + path, title })),
        body: LIBS.map((lib) =>
          only(
            lib,
            c[lib]
              ? { Overview: overview, Guidelines: guidelines, API: api }[title](c[lib]!, lib)
              : missing(c, lib, all),
          ),
        ).join(""),
      } satisfies Page),
  ]);
