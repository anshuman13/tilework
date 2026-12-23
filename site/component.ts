import { bullets, esc, list, PICTURE, picture, rich } from "./markdown";
import { type Component, sections } from "./repo";
import { componentLinks, page } from "./shell";

/** Components whose first picture is not the one that shows them best. */
const COVER: Record<string, string> = { "search-field": "search-field-empty-and-filled" };
const cover = (c: Component) => {
  const pattern = COVER[c.id] ? PICTURE.source.replace("[\\w-]+", COVER[c.id]) : PICTURE.source;
  const found = c.body.match(new RegExp(pattern));
  if (!found) throw new Error(`${c.id}.md has no picture`);
  return found;
};

const frame = (c: Component, all: Component[], tab: "Usage" | "Code", body: string) => {
  const tabs = [["Usage", `/${c.id}/`], ["Code", `/${c.id}/code/`]].map(([title, href]) =>
    `<a href="${href}"${title === tab ? ' aria-current="page"' : ""}>${title}</a>`).join("");
  return page({
    title: tab === "Code" ? `${c.title} code` : c.title,
    top: "Components",
    side: componentLinks(all.filter(x => x.group === c.group)),
    current: `/${c.id}/`,
    body: `<article><h1>${esc(c.title)}</h1><p class="lead">${esc(c.summary)}</p><nav class="tabs2" aria-label="${esc(c.title)}">${tabs}</nav>${body}</article>`,
  });
};

const part = (title: string, html: string) => `<h2>${title}</h2>${html}`;
const pair = (yes: [string, string[]], no: [string, string[]]) => {
  const side = ([title, items]: [string, string[]], kind: string) =>
    items.length ? `<div class="${kind}"><h3>${title}</h3>${list(items)}</div>` : "";
  return `<div class="pair">${side(yes, "yes")}${side(no, "no")}</div>`;
};
const without = (word: string, items: string[]) => items.map(item => {
  const rest = item.replace(word, "");
  return rest[0].toUpperCase() + rest.slice(1);
});

export const componentUsage = (c: Component, all: Component[]) => {
  const [markdown, alt, name] = cover(c), text = sections(c.body.replace(markdown, ""));
  const rules = bullets(text["Do and don't"]), isDont = (rule: string) => rule.startsWith("Don't ");
  const related = c.related.map(id => all.find(x => x.id === id)).filter(x => x !== undefined);
  return frame(c, all, "Usage", [
    `<figure><div class="stage hero">${picture(name, alt, false)}</div><figcaption>${esc(alt)}</figcaption></figure>`,
    part("When to use", pair(["Use it", bullets(text["When to use"])], ["Use something else", bullets(text["When not to use"])])),
    ...["Variants", "States"].filter(title => text[title]).map(title => part(title, rich(text[title]))),
    part("Do and don't", pair(
      ["Do", without("Do ", rules.filter(rule => !isDont(rule)))],
      ["Don't", without("Don't ", rules.filter(isDont))],
    )),
    part("Accessibility", rich(text.Accessibility)),
    related.length ? part("Related", `<div class="related">${related.map(x => `<a href="/${x.id}/">${esc(x.title)}</a>`).join("")}</div>`) : "",
  ].join(""));
};

const api = (markdown: string) => markdown.split(/^### /m).slice(1).map(entry => {
  const end = entry.indexOf("\n");
  return `<section class="api"><h3>${esc(entry.slice(0, end))}</h3>${rich(entry.slice(end + 1))}</section>`;
}).join("") || rich(markdown);

export const componentCode = (c: Component, all: Component[]) => {
  const text = sections(c.body);
  return frame(c, all, "Code", part("Example", rich(text.Example)) + part("API", api(text.API)));
};
