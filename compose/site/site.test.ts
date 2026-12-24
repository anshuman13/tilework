import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { busy, extraMenus, repeated } from "./calm";
import { brokenLinks } from "./links";
import { COLOURS, components } from "./repo";
import { TABS } from "./shell";

const OUT = join(import.meta.dir, "build");
const WIDTH = 360,
  GAP = 64;
const file = (path: string) => join(OUT, path.endsWith("/") ? `${path}index.html` : path);

// Names with a capital inside, such as ListRow. Others, such as Button, are plain words too.
const NAMES = [...components().flatMap((c) => c.names), ...Object.keys(COLOURS)].filter((name) =>
  /[a-z][A-Z]/.test(name),
);

const pages = new Map<string, string>(),
  text = new Map<string, string>();
const problems = (check: (html: string, path: string) => string[]) =>
  [...pages].flatMap(([path, html]) => check(html, path).map((problem) => `${path} ${problem}`));

beforeAll(() => {
  const build = Bun.spawnSync(["bun", join(import.meta.dir, "build.ts")]);
  if (!build.success) throw new Error(build.stderr.toString());
  for (const name of readdirSync(OUT, { recursive: true }) as string[]) {
    if (!/\.(html|css|json)$/.test(name)) continue;
    const path = `/${name.replace(/index\.html$/, "")}`,
      content = readFileSync(join(OUT, name), "utf8");
    text.set(path, content);
    if (name.endsWith(".html")) pages.set(path, content);
  }
}, 60_000);

describe("the site", () => {
  test("has calm overviews", () => {
    expect(pages.size).toBeGreaterThan(components().length * 3);
    expect(
      problems((html, path) => {
        if (/\/(guidelines|code)\/$/.test(path) || path === "/start/") return [];
        const home = path === "/";
        return busy(html, NAMES, { words: home || path === "/foundations/icons/", sections: home });
      }),
    ).toEqual([]);
  });

  test("has no menus in a page beside its tabs", () => {
    expect(problems((html) => (extraMenus(html) ? ["has one more menu"] : []))).toEqual([]);
  });

  test("has no broken link", () => {
    expect(brokenLinks(text, { has: (path) => existsSync(file(path)) })).toEqual([]);
  });

  test("says nothing on two tabs", () => {
    expect(
      problems((_, path) => {
        if (!pages.has(`${path}code/`)) return [];
        return repeated(Object.values(TABS).map((tab) => pages.get(path + tab)!)).map(
          (sentence) => `repeats "${sentence}"`,
        );
      }),
    ).toEqual([]);
  });
});

describe("in a browser as wide as a small phone", () => {
  let server: ReturnType<typeof Bun.serve>, view: Bun.WebView;
  beforeAll(async () => {
    server = Bun.serve({
      hostname: "localhost",
      port: 0,
      fetch(request) {
        const path = new URL(request.url).pathname;
        if (path === "/frame") return new Response("<!doctype html>", { headers: { "content-type": "text/html" } });
        return existsSync(file(path)) ? new Response(Bun.file(file(path))) : new Response("Not found", { status: 404 });
      },
    });
    view = new Bun.WebView({ width: 800, height: 800 });
    await view.navigate(new URL("/frame", server.url).href);
  });
  afterAll(() => {
    view?.close();
    server?.stop(true);
  });

  // In a frame, because Chrome has no window as narrow as a phone.
  const measure = async (from: { src: string } | { srcdoc: string }): Promise<string[]> => {
    const { screen, page, gaps } = (await view.evaluate(`new Promise(done => {
      const frame = Object.assign(document.createElement("iframe"), ${JSON.stringify(from)});
      frame.style.cssText = "width:${WIDTH}px;height:800px;border:0";
      frame.onload = done.bind(null, frame);
      document.body.replaceChildren(frame);
    }).then(async ({ contentWindow, contentDocument }) => {
      await contentDocument.fonts.ready;
      return {
        screen: contentWindow.innerWidth,
        page: contentDocument.documentElement.scrollWidth,
        gaps: [...contentDocument.querySelectorAll("main h2")].filter(h => !h.previousElementSibling.matches(".tabs2"))
          .map(h => Math.round(h.getBoundingClientRect().top - h.previousElementSibling.getBoundingClientRect().bottom)),
      };
    })`)) as { screen: number; page: number; gaps: number[] };
    if (screen !== WIDTH) throw new Error(`The page is shown ${screen}px wide`);
    return [
      page > WIDTH && `is ${page}px wide`,
      gaps.some((gap) => gap < GAP) && `has ${Math.min(...gaps)}px between two sections`,
    ].filter((problem) => problem !== false);
  };

  test("every page fits and has room between its sections", async () => {
    const found: string[] = [];
    for (const path of pages.keys()) {
      for (const problem of await measure({ src: path })) found.push(`${path} ${problem}`);
    }
    expect(found).toEqual([]);
  }, 120_000);

  test("a page that is too wide or too tight is found", async () => {
    const bad = (body: string) => measure({ srcdoc: `<!doctype html><main>${body}</main>` });
    expect(await bad(`<div style="width:500px">Wide</div>`)).toEqual([expect.stringMatching(/^is 50\dpx wide$/)]);
    expect(await bad(`<p style="margin:0">One</p><h2 style="margin:20px 0">Two</h2>`)).toEqual([
      "has 20px between two sections",
    ]);
  });
});

describe("a busy page is found", () => {
  const page = (body: string) => `<main><h1>Title</h1>${body}</main>`;
  const words = (count: number) => page(`<p>${"word ".repeat(count - 1)}</p>`);

  test.each([
    ["121 words", words(121)],
    ["four sections", page("<h2>One</h2>".repeat(4))],
    ["a table", page("<table><tr><td>1</td></tr></table>")],
    ["bullets", page("<ul><li>One</li></ul>")],
    ["code", page("<code>x</code>")],
    ["a code name", page("<p>Use a ListRow here</p>")],
    ["a hex value", page("<p>#ff91ac</p>")],
    ["two large pictures", page(`<div class="stage hero"></div>`.repeat(2))],
    ["no title", "<main></main>"],
  ])("%s", (_, html) => expect(busy(html, NAMES)).toHaveLength(1));

  test("120 words are fine", () => expect(busy(words(120), NAMES)).toEqual([]));

  test("one more menu", () => {
    expect(extraMenus(page(`<nav class="tabs2"></nav>`))).toBe(0);
    expect(extraMenus(page(`<nav class="tabs2"></nav><nav aria-label="On this page"></nav>`))).toBe(1);
  });

  test("a sentence on two tabs", () => {
    const tabs = [
      page("<p>Give it one action at most.</p>"),
      page("<ul><li>Keep it short. Give it <code>one</code> action at most.</li></ul>"),
    ];
    expect(repeated(tabs)).toEqual(["Give it one action at most."]);
  });

  test("a link to no page or no heading", () => {
    const links = new Map([["/", `<a href="/gone/">1</a><a href="#gone">2</a><a href="#here" id="here">3</a>`]]);
    expect(brokenLinks(links, links)).toEqual(["/ links to /gone/", "/ links to #gone"]);
  });
});
