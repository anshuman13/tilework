import { expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { BASE, pictures } from "./markdown";
import { components, GROUPS } from "./read";
import { routes } from "./routes";

const pages = new Map(
  [...routes()].filter(([path]) => path.endsWith("/")).map(([path, make]) => [path, make() as string]),
);
const words = (html: string) =>
  html.replace(/<(pre|script)[\s\S]*?<\/\1>|<code[\s\S]*?<\/code>/g, "").replace(/<[^>]+>/g, " ");

test("every component has its group and three pages", () => {
  for (const c of components()) {
    expect(Object.keys(GROUPS)).toContain(c.group);
    for (const tab of ["", "guidelines/", "api/"]) expect(pages.has(`/components/${c.slug}/${tab}`)).toBeTrue();
  }
});
test("no page shows raw Markdown or an empty value", () => {
  for (const [path, html] of pages)
    expect(words(html).match(/(^|\s)(#{2,} |!\[|```|\*\*\w|undefined|NaN|\[object)/)?.[0] ?? "", path).toBe("");
});
test("no page asks another host for anything", () => {
  for (const [path, html] of pages)
    expect(html.match(/ (src|srcset)="(?!\/)[^"]*"|<link[^>]*href="https?:/)?.[0] ?? "", path).toBe("");
});
test("every picture is there and has a text or stands beside its name", () => {
  for (const file of pictures.values()) expect(existsSync(file)).toBeTrue();
  for (const [path, html] of pages)
    if (/^\/(components|patterns)\/[^/]+\//.test(path)) expect(html, path).not.toContain('alt=""');
});
test("an id stands once on a page", () => {
  for (const [path, html] of pages) {
    const ids = [...html.replace(/<svg[\s\S]*?<\/svg>/g, "").matchAll(/ id="([^"]+)"/g)].map((m) => m[1]);
    expect(
      ids.filter((id, i) => ids.indexOf(id) !== i),
      path,
    ).toEqual([]);
  }
});
test("every link leads to a page of the site", () => {
  for (const [path, html] of pages)
    for (const [, to] of html.matchAll(/ href="(\/[^"#?]*)/g))
      expect(pages.has(to.slice(BASE.length)) || /\.(css|svg)$/.test(to), `${path} to ${to}`).toBeTrue();
});
