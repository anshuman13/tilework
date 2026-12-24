import { PARTS } from "./covers";
import { bullets, esc, list, PICTURE, picture, rich } from "./markdown";
import { type Component, sections } from "./repo";
import { componentLinks, type Tab, tabbed } from "./shell";

const frame = (c: Component, all: Component[], tab: Tab, body: string) =>
  tabbed({
    title: c.title,
    lead: c.summary,
    top: "Components",
    side: componentLinks(all.filter((x) => x.group === c.group)),
    href: `/${c.id}/`,
    tab,
    body,
  });

const part = (title: string, html: string) => html && `<h2>${title}</h2>${html}`;

type Variant = { title: string; shown: string[]; more: string[] };

/** What stands under each `###` of Variants: a picture, its table and one plain sentence for the
 * overview, and the rest for the code. Without a picture, all of it is for the code. */
const variants = (c: Component): Variant[] => {
  const [lead = "", ...named] = (sections(c.body).Variants ?? "").split(/^### /m);
  return [`\n${lead}`, ...named].map((text) => {
    const end = text.indexOf("\n"),
      title = text.slice(0, end);
    const blocks = text
      .slice(end)
      .split(/(```\w*\n[\s\S]*?```)|\n{2,}/)
      .map((block) => block?.trim())
      .filter((block) => !!block) as string[];
    const at = blocks.findIndex((block) => PICTURE.test(block));
    if (!title || at < 0) return { title, shown: [], more: blocks };
    const words = blocks[0].split(/(?<=[.!?])\s+/),
      line = words.find((sentence) => !/`|^\||^!/.test(sentence));
    const table = blocks.find((block) => block.startsWith("|"));
    return {
      title,
      shown: [blocks[at], line, table].filter((block) => block !== undefined),
      more: [
        words.filter((sentence) => sentence !== line).join(" "),
        ...blocks.slice(1).filter((block, i) => i + 1 !== at && block !== table),
      ].filter((block) => block),
    };
  });
};

/** A sentence without its links. */
const plain = (line: string) => line.replace(/\[([^\]]+)\]\([^)]*\)/g, "$1");

const card = (title: string, line: string, html: string) =>
  `<figure><div class="stage">${html}</div><figcaption><strong>${esc(title)}</strong>${esc(line)}</figcaption></figure>`;

const cards = ({ title, shown }: Variant) => {
  const [, alt, name] = shown[0]?.match(PICTURE) ?? [];
  if (!name) return "";
  const rows = shown
    .find((block) => block.startsWith("|"))
    ?.split("\n")
    .slice(2)
    .map((row) => row.split("|").map((cell) => cell.trim()));
  if (rows)
    return rows.map(([, look, use], i) => card(look, use, picture(name, look, { cut: PARTS[name][i] }))).join("");
  return card(
    title,
    plain(shown.slice(1).find((block) => !block.startsWith("|")) ?? ""),
    picture(name, alt, { tall: 280 }),
  );
};

/** "For a value against a limit, use a Meter" as a need and the pages to go to. */
const instead = (c: Component, all: Component[]) => {
  const rows = bullets(sections(c.body)["When not to use"]).flatMap((rule) => {
    const pages = [...new Set([...rule.matchAll(/\]\(([\w-]+)\.md\)/g)].map((m) => m[1]))].map(
      (id) => all.find((x) => x.id === id)!,
    );
    const need = rule.split(/, (?:such as|use|keep|show|open|give) /)[0].replace(/^(For|To) /, "");
    if (!pages.length || /[`[]/.test(need)) return [];
    return `<p><span>${esc(need[0].toUpperCase() + need.slice(1))}</span><span>${pages.map((x) => `<a href="/${x.id}/">${esc(x.title)}</a>`).join(", ")}</span></p>`;
  });
  return rows.length ? `<div class="instead">${rows.slice(0, 4).join("")}</div>` : "";
};

export const componentOverview = (c: Component, all: Component[]) => {
  const [, alt, name] = c.body.match(PICTURE)!;
  const others = variants(c).slice(1).map(cards).join("");
  return frame(
    c,
    all,
    "Overview",
    [
      `<div class="stage hero">${picture(name, alt, { scale: 1.4, tall: 560, lazy: false })}</div>`,
      part("Variants", others && `<div class="variants">${others}</div>`),
      part("Use something else", instead(c, all)),
    ].join(""),
  );
};

const pair = (yes: string[], no: string[]) => {
  const side = (title: string, items: string[], kind: string) =>
    items.length ? `<div class="${kind}"><h3>${title}</h3>${list(items)}</div>` : "";
  return `<div class="pair">${side("Do", yes, "yes")}${side("Don't", no, "no")}</div>`;
};
const without = (word: string, items: string[]) =>
  items.map((item) => {
    const rest = item.replace(word, "");
    return rest[0].toUpperCase() + rest.slice(1);
  });

export const componentGuidelines = (c: Component, all: Component[]) => {
  const text = sections(c.body);
  const rules = bullets(text["Do and don't"]),
    isDont = (rule: string) => rule.startsWith("Don't ");
  const related = c.related.map((id) => all.find((x) => x.id === id)).filter((x) => x !== undefined);
  return frame(
    c,
    all,
    "Guidelines",
    [
      ...["When to use", "When not to use", "States"].map((title) => part(title, rich(text[title] ?? ""))),
      part(
        "Do and don't",
        pair(
          without(
            "Do ",
            rules.filter((rule) => !isDont(rule)),
          ),
          without("Don't ", rules.filter(isDont)),
        ),
      ),
      part("Accessibility", rich(text.Accessibility)),
      part(
        "Related",
        related.length
          ? `<div class="related">${related.map((x) => `<a href="/${x.id}/">${esc(x.title)}</a>`).join("")}</div>`
          : "",
      ),
    ].join(""),
  );
};

const api = (markdown: string) =>
  markdown
    .split(/^### /m)
    .slice(1)
    .map((entry) => {
      const end = entry.indexOf("\n");
      return `<section class="api"><h3>${esc(entry.slice(0, end))}</h3>${rich(entry.slice(end + 1))}</section>`;
    })
    .join("") || rich(markdown);

export const componentCode = (c: Component, all: Component[]) => {
  const text = sections(c.body),
    [lead, ...named] = variants(c);
  return frame(
    c,
    all,
    "Code",
    [
      part("Example", rich([text.Example, ...lead.more].join("\n\n"))),
      ...named.map(({ title, more }) => part(esc(title), rich(more.join("\n\n")))),
      part("Parameters", api(text.API)),
    ].join(""),
  );
};
