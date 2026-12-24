import { advice, componentPages, cover, FIRST, href, list, usage } from "./component";
import { at, code, esc, line, only, rich, stage } from "./markdown";
import { type Component, type Doc, GROUPS, LIBS, patterns, read, sections } from "./read";
import { type Group, h2, ICON, type Page, page } from "./shell";

const card = (to: string, base: string, title: string, text: string) =>
  `<a class="card" href="${at(to)}">${stage(base, "", { tall: 140, wide: 318 })}<b>${esc(title)}</b><span>${line(text)}</span></a>`;
const cards = (items: string[]) => `<div class="cards">${items.join("")}</div>`;

export const componentsPage = (all: Component[]) =>
  page({
    title: "Components",
    lead: "Every part, by what it is for.",
    section: "/components/",
    href: "/components/",
    first: FIRST,
    groups: list(all),
    wide: true,
    body: LIBS.map((lib) =>
      only(
        lib,
        Object.entries(GROUPS)
          .map(
            ([group, about]) =>
              `${h2(group)}<p class="about">${about}</p>${cards(
                all
                  .filter((c) => c.group === group && c[lib])
                  .map((c) => {
                    const d = c[lib]!;
                    return card(href(c.slug), `${d.images}/${cover(d).image}`, d.title, d.summary);
                  }),
              )}`,
          )
          .join(""),
      ),
    ).join(""),
  });

const PATTERNS = { href: "/patterns/", title: "Overview" };
export const patternHref = (slug: string) => `/patterns/${slug}/`;
const KINDS: Record<string, string[]> = {
  "Forms and changes": ["forms", "choosing-a-field", "validation", "saving", "deleting"],
  "Lists and data": ["finding", "selecting", "reordering", "tables", "dashboards"],
  Messages: ["empty-and-loading", "error-messages", "status", "help"],
};
export const patternList = (all: Doc[]): Group[] => {
  const left = all.filter((d) => !Object.values(KINDS).flat().includes(d.slug));
  if (left.length) throw new Error(`Patterns without a group: ${left.map((d) => d.slug)}`);
  return Object.entries(KINDS).map(([title, slugs]) => ({
    title,
    items: slugs.map((s) => ({ href: patternHref(s), title: all.find((d) => d.slug === s)!.title })),
  }));
};
const first = (d: Doc) => d.body.match(/!\[([^\]]*)\]\(images\/([\w-]+)-light\.png\)/)!;

/** A whole Markdown page. What to do and what not to do stand beside each other. */
export const guide = (d: Doc) =>
  Object.entries(sections(d.body))
    .filter(([title]) => title !== "When not to use")
    .map(([title, text], _, _all) =>
      title === "When to use" && sections(d.body)["When not to use"]
        ? usage(d)
        : h2(title) + (title === "Do and don't" ? advice(text, d.images) : rich(text, d.images)),
    )
    .join("");

export const patternPages = (): [string, () => string][] => {
  const all = patterns(),
    groups = patternList(all),
    base = { section: "/patterns/", first: PATTERNS, groups };
  return [
    [
      "/patterns/",
      () =>
        page({
          ...base,
          title: "Patterns",
          lead: "Components that work together, with three rules for each.",
          href: "/patterns/",
          wide: true,
          body: groups
            .map(
              (g) =>
                h2(g.title) +
                cards(
                  g.items.map((x) => {
                    const d = all.find((d) => patternHref(d.slug) === x.href)!;
                    return card(x.href, `${d.images}/${first(d)[2]}`, d.title, d.summary);
                  }),
                ),
            )
            .join(""),
        }),
    ],
    ...all.map(
      (d) =>
        [
          patternHref(d.slug),
          () =>
            page({
              ...base,
              title: d.title,
              lead: d.summary,
              href: patternHref(d.slug),
              path: [{ href: "/patterns/", title: "Patterns" }],
              body:
                only(
                  "phone",
                  '<p class="hint">The rules hold on a phone too. The examples are from the desktop library.</p>',
                ) + guide(d),
            }),
        ] as [string, () => string],
    ),
  ];
};

/** A README points to files of the repo, which this site shows as pages. */
const withoutFiles = (text: string) => text.replace(/(^|(?<=\.)\s)\[docs\/[^\]]*\]\([^)]*\)[\s\S]*?\.(?=\s|$)/g, "");
const start = (lib: "desktop" | "phone") => {
  const text = sections(read(`${lib === "desktop" ? "gpui" : "compose"}/README.md`)),
    pick =
      lib === "desktop"
        ? ["Start", "Your own colours", "Icons", "Features"]
        : ["Use it", "Icons", "Change the library and your app together"];
  return pick
    .map((title) => {
      if (!text[title]) throw new Error(`The README of ${lib} has no part ${title}`);
      return (
        h2(title === "Start" || title === "Use it" ? "Install" : title) +
        rich(withoutFiles(text[title]).replace(/^```(\w+)[^\n]*/gm, "```$1"), "")
      );
    })
    .join("");
};
export const startPage = () =>
  page({
    title: "Get started",
    lead: "From an empty folder to a first window or screen.",
    section: "/start/",
    href: "/start/",
    body: `<div class="ways">${LIBS.map((lib) => `<button type="button" data-lib="${lib}"><b>${lib === "desktop" ? "Desktop" : "Phone"}</b><span>${lib === "desktop" ? "Rust with GPUI, for macOS, Windows and Linux" : "Kotlin with Jetpack Compose, for Android 8 and later"}</span></button>`).join("")}</div>${LIBS.map((lib) => only(lib, start(lib))).join("")}`,
  });

export const changesPage = () =>
  page({
    title: "Changes",
    lead: "What is new in each version.",
    section: "/changes/",
    href: "/changes/",
    body: LIBS.map((lib) =>
      only(
        lib,
        Object.entries(sections(read(`${lib === "desktop" ? "gpui" : "compose"}/CHANGELOG.md`)))
          .map(([title, text]) => h2(title.replace(/[[\]]/g, "")) + rich(text, "").replace(/<h3 id="[^"]*"/g, "<h3"))
          .join(""),
      ),
    ).join(""),
  });

export const licencesPage = () =>
  page({
    title: "Licences",
    lead: "What Tilework and this site are made of.",
    section: "",
    href: "/licences/",
    body: `${h2("Tilework")}${code(read("LICENSE"))}${h2("Inter")}${code(read("site/fonts/Inter-LICENSE.txt"))}${h2("Fonts and icons in the desktop library")}${code(read("gpui/NOTICES"))}${h2("Fonts and icons in the phone library")}${code(read("compose/NOTICES"))}`,
  });

const MOST = ["button", "text-field", "dialog", "table", "tabs", "menu", "toast", "charts"];
export const homePage = (all: Component[]) =>
  page({
    title: "Tilework",
    section: "/",
    href: "/",
    home: true,
    wide: true,
    body: `<section class="hello"><h1>One look for the desktop and the phone</h1><p>Tilework is a calm, dense set of components for apps you work in all day. Desktop apps use it in Rust, Android apps in Kotlin.</p>
<p class="go"><a class="btn main" href="${at("/start/")}">Get started</a><a class="btn" href="${at("/components/")}">See all components</a></p>
<div class="scene"><div class="window">${stage("gpui/docs/patterns/images/dashboards-example", "A desktop page with numbers and a chart", { lazy: false, wide: 680 })}</div><div class="phone">${stage("compose/gallery/pictures/home", "A phone screen with a list", { lazy: false, wide: 236, tall: 900 })}</div></div></section>
<section>${h2("Start with these")}${LIBS.map((lib) =>
      only(
        lib,
        cards(
          MOST.map((slug) => {
            const d = all.find((c) => c.slug === slug)![lib]!;
            return card(href(slug), `${d.images}/${cover(d).image}`, d.title, d.summary);
          }),
        ),
      ),
    ).join("")}</section>
<section class="three">${[
      ["/foundations/", "Foundations", "Colour, size, type and motion, with the same names in both libraries."],
      ["/patterns/", "Patterns", "Forms, tables, saving and errors, each with an example and its rules."],
      ["/start/", "Get started", "Add a library and open a first window or screen."],
    ]
      .map(([to, t, d]) => `<a href="${at(to)}"><b>${t}${ICON.next}</b><span>${d}</span></a>`)
      .join("")}</section>`,
  } satisfies Page);
export const notFound = () =>
  page({
    title: "Page not found",
    lead: "Nothing is at this address. It may have moved.",
    section: "",
    href: "/404",
    body: `<p><a class="btn" href="${at("/components/")}">See all components</a></p>`,
  });
export { componentPages };
