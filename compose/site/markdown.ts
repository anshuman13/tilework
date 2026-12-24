import { existsSync } from "node:fs";
import type { Cut } from "./covers";
import { measure } from "./png";
import { IMAGES } from "./repo";

export const esc = (text: string) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/"/g, "&quot;");
export const slug = (text: string) => text.toLowerCase().replace(/[^a-z]+/g, "-");
export const PICTURE = /!\[([^\]]*)\]\(images\/([\w-]+)-light\.png\)/;

type Look = { cut?: Cut; scale?: number; tall?: number; lazy?: boolean };

/** Both themes of a picture; the style sheet hides one. Content that starts at the left is moved to the middle. */
export const picture = (name: string, alt: string, { cut, scale = 1, tall = Infinity, lazy = true }: Look = {}) =>
  ["light", "dark"]
    .map((mode) => {
      const file = `${name}-${mode}.png`;
      if (!existsSync(`${IMAGES}/${file}`)) return "";
      const { width, height, left, right } = measure(`${IMAGES}/${file}`);
      const part = { x: 0, y: 0, width, height, ...cut };
      const shift = cut?.width ? 0 : (1 - left - right) * 50;
      const move = Math.abs(shift) > 3 && left > 0.002 ? `;transform:translateX(${shift.toFixed(1)}%)` : "";
      const of = (value: number) => `${((value / part.width) * 100).toFixed(2)}%`;
      const wide = Math.min(part.width * scale, (tall * part.width) / part.height);
      return (
        `<div class="shot ${mode}" style="width:${Math.round(wide)}px;aspect-ratio:${part.width}/${part.height}">` +
        `<img style="width:${of(width)};margin:-${of(part.y)} 0 0 -${of(part.x)}${move}" src="/images/${file}" width="${width}" height="${height}" alt="${esc(alt)}"${lazy ? ' loading="lazy"' : ""}></div>`
      );
    })
    .join("");

const TOKENS =
  /(\/\/[^\n]*)|(&quot;(?:(?!&quot;).)*&quot;)|\b(val|var|by|fun|if|else|when|in|is|null|true|false|return|object|class|import|private)\b|\b(\d+(?:\.\d+)?f?)\b|\b([A-Z]\w*)\b/g;
const kotlin = (source: string) =>
  esc(source).replace(
    TOKENS,
    (all, comment, string, keyword, number) =>
      `<i class="${comment ? "c" : string ? "s" : keyword ? "k" : number ? "n" : "t"}">${all}</i>`,
  );

const code = (source: string) =>
  `<div class="code"><button type="button" class="copy">Copy</button><pre tabindex="0"><code>${kotlin(source.trimEnd())}</code></pre></div>`;

const pictures = (markdown: string) => {
  const all = [...markdown.matchAll(new RegExp(PICTURE, "g"))];
  const figures = all.map(
    (m) =>
      `<figure><div class="stage">${picture(m[2], m[1], { tall: 420 })}</div><figcaption>${esc(m[1])}</figcaption></figure>`,
  );
  return `<div class="stages${all.length > 1 ? " two" : ""}">${figures.join("")}</div>`;
};

export const inline = (markdown: string) =>
  Bun.markdown
    .html(markdown)
    .replace(/href="\.\.\/foundations\.md#([\w-]+)"/g, 'href="/foundations/$1/guidelines/"')
    .replace(/href="(?:components\/)?([\w-]+)\.md(#[^"]*)?"/g, 'href="/$1/$2"');

/** Markdown of the docs, with coloured code and pictures in both themes. */
export const rich = (markdown: string) =>
  markdown
    .split(/(```\w*\n[\s\S]*?```|(?:!\[[^\]]*\]\([^)]*\)\s*)+)/)
    .map((part) => {
      const block = part.match(/^```\w*\n([\s\S]*?)```$/);
      if (block) return code(block[1]);
      if (PICTURE.test(part)) return pictures(part);
      return part.trim() ? inline(part) : "";
    })
    .join("");

export const bullets = (markdown = "") =>
  markdown
    .split(/\n(?=- )/)
    .map((line) => line.replace(/^- /, ""))
    .filter(Boolean);
export const list = (items: string[]) =>
  `<ul>${items
    .map(
      (item) =>
        `<li>${inline(item)
          .trim()
          .replace(/^<p>|<\/p>$/g, "")}</li>`,
    )
    .join("")}</ul>`;
