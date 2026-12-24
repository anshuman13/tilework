import { existsSync } from "node:fs";
import { join } from "node:path";
import { type Drawn, measure } from "./png";
import { type Lib, ROOT } from "./read";

/** GitHub Pages serves the site from a folder. `BASE=/tilework bun site/build.ts` puts it before every address. */
export const BASE = (process.env.BASE ?? "").replace(/\/$/, "");
export const at = (path: string) => BASE + path;
export const esc = (text: string) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/"/g, "&quot;");
export const slug = (text: string) =>
  text
    .toLowerCase()
    .replace(/&\w+;|[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");

/** Pictures that pages show, by their address in the site. */
export const pictures = new Map<string, string>();
const address = (file: string) => {
  const path = `/pictures/${file.replace(/\/(docs|images|pictures)(?=\/)/g, "").replace(/\/components/, "")}`;
  pictures.set(path, join(ROOT, file));
  return at(path);
};

type Look = { tall?: number; wide?: number; lazy?: boolean; whole?: boolean };
/** Both themes of a picture, cut to what is drawn in it unless it is wanted whole. The style sheet hides one. */
export const picture = (
  base: string,
  alt: string,
  { tall = 620, wide = 750, lazy = true, whole = false }: Look = {},
) => {
  const modes = (["light", "dark"] as const).filter((mode) => existsSync(join(ROOT, `${base}-${mode}.png`)));
  if (!modes.length) throw new Error(`No picture ${base}`);
  const box = modes.map((mode) => measure(join(ROOT, `${base}-${mode}.png`)));
  const x = whole ? 0 : Math.floor(Math.min(...box.map((b) => b.x))),
    y = whole ? 0 : Math.floor(Math.min(...box.map((b) => b.y)));
  const w = Math.ceil(Math.max(...box.map((b) => (whole ? b.width : b.x + b.w)))) - x,
    h = Math.ceil(Math.max(...box.map((b) => (whole ? b.height : b.y + b.h)))) - y;
  const scale = Math.min(1, tall / h, wide / w),
    of = (value: number, whole: number) => `${+((value / whole) * 100).toFixed(3)}%`;
  return modes
    .map(
      (mode, i) =>
        `<span class="pic ${modes.length > 1 ? mode : ""}" style="width:${Math.round(w * scale)}px;aspect-ratio:${w}/${h}">` +
        `<img src="${address(`${base}-${mode}.png`)}" alt="${esc(alt)}" style="width:${of(box[i].width, w)};left:-${of(x, w)};top:-${of(y, h)}"${lazy ? ' loading="lazy"' : ""}></span>`,
    )
    .join("");
};
const measured = (base: string): Drawn[] =>
  (["light", "dark"] as const).map((mode) =>
    measure(join(ROOT, `${base}-${existsSync(join(ROOT, `${base}-${mode}.png`)) ? mode : "light"}.png`)),
  );
/** The space around a picture has the colour that the picture has at its edge, so no seam shows. */
export const stage = (base: string, alt: string, look: Look = {}) => {
  const [light, dark] = measured(base);
  return `<div class="stage" style="--light:${light.around};--dark:${dark.around}">${picture(base, alt, look)}</div>`;
};

/** A picture as an example of a page: a phone one stands in a screen, so what belongs to the phone and what to the page is clear. */
const shown = (base: string, alt: string, look: Look) => {
  const [light, dark] = measured(base);
  if (!base.startsWith("compose/")) return stage(base, alt, look);
  return `<div class="stage phones"><div class="screen" style="--light:${light.around};--dark:${dark.around}">${picture(base, alt, { tall: 560, wide: 393, ...look, whole: true })}</div></div>`;
};

const WORDS =
  "val|var|by|fun|if|else|when|in|is|null|true|false|return|object|class|import|private|let|use|fn|struct|impl|for|mut|self|Self|const|match|move|pub|static";
const TOKENS = new RegExp(
  `(//[^\\n]*)|(&quot;(?:(?!&quot;).)*&quot;)|\\b(${WORDS})\\b|\\b(\\d+(?:\\.\\d+)?f?)\\b|\\b([A-Z]\\w*)\\b`,
  "g",
);
const coloured = (source: string) =>
  esc(source).replace(
    TOKENS,
    (all, comment, string, word, number) =>
      `<i class="${comment ? "c" : string ? "s" : word ? "k" : number ? "n" : "t"}">${all}</i>`,
  );
const COPY =
  '<button type="button" class="copy" aria-label="Copy the code"><svg viewBox="0 0 16 16" aria-hidden="true"><rect x="5.5" y="2.5" width="8" height="8" rx="1.5"/><path d="M10.5 13.5h-6a2 2 0 0 1-2-2v-6"/></svg><span>Copy</span></button>';
const pre = (source: string) => `<pre tabindex="0"><code>${coloured(source.trimEnd())}</code></pre>`;
export const code = (source: string) => `<div class="code">${COPY}${pre(source)}</div>`;
/** An example with its code folded away under it. */
export const demo = (drawing: string, source: string, open = false) =>
  `<div class="demo">${drawing}<details${open ? " open" : ""}><summary><span class="show">Show code</span><span class="hide">Hide code</span></summary>${pre(source)}</details>${COPY}</div>`;

/** Turns the file a page links to into its address, or gives nothing for a file the site does not show. */
type Resolve = (file: string, hash: string) => string | undefined;
let resolve: Resolve = () => undefined;
export const links = (to: Resolve) => {
  resolve = to;
};

export const note = (kind: string, title: string, html: string) =>
  `<div class="note ${kind}"><svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="6"/><path d="M8 7.2v3.6M8 5v.2"/></svg><div><b>${title}</b>${html}</div></div>`;
export const inline = (markdown: string) =>
  Bun.markdown
    .html(markdown, { tables: true })
    .replace(/href="https:\/\/github\.com\/anshuman13\/tilework-\w+\/(?:tree|blob)\/main\/(docs\/[^"]*)"/g, 'href="$1"')
    .replace(/<a href="(?!https?:|#|\/|mailto:)([^"#]*)(#[^"]*)?">([\s\S]*?)<\/a>/g, (_, file, hash = "", text) => {
      const to = resolve(file.split("/").pop()!.replace(/\.md$/, ""), hash);
      const name = file.split("/").pop()!.replace(/\.md$/, "").replace(/-/g, " ");
      return to
        ? `<a href="${at(to)}">${/^<code>[A-Z]\w*<\/code>$/.test(text) && !hash ? name[0].toUpperCase() + name.slice(1) : text}</a>`
        : text;
    })
    .replace(/<blockquote>\s*<p><strong>(.*?)<\/strong>\s*([\s\S]*?)<\/blockquote>/g, (_, title, text) =>
      note("info", title, `<p>${text}`),
    )
    .replace(/<table>/g, '<div class="wide"><table>')
    .replace(/<\/table>/g, "</table></div>");
export const line = (markdown: string) =>
  inline(markdown)
    .trim()
    .replace(/^<p>|<\/p>$/g, "");

type Block = { image: string; alt: string } | { code: string } | { heading: string } | { text: string };
export const blocks = (markdown: string): Block[] =>
  markdown
    .split(/(^```[^\n]*\n[\s\S]*?^```$|^!\[[^\]]*\]\([^)]*\)$|^### .*$)/m)
    .map((x) => x.trim())
    .filter(Boolean)
    .map((part) => {
      const image = part.match(/^!\[([^\]]*)\]\(images\/([\w-]+)-light\.png\)$/),
        fence = part.match(/^```[^\n]*\n([\s\S]*?)```$/);
      return image
        ? { image: image[2], alt: image[1] }
        : fence
          ? { code: fence[1] }
          : part.startsWith("### ")
            ? { heading: part.slice(4) }
            : { text: part };
    });

/** Markdown of a page: a picture and the code after it become one example. */
export const rich = (markdown: string, images: string, look: Look = {}) => {
  const all = blocks(markdown),
    out: string[] = [];
  for (let i = 0; i < all.length; i++) {
    const block = all[i],
      next = all[i + 1];
    if ("image" in block) {
      const drawing = shown(`${images}/${block.image}`, block.alt, look);
      if (next && "code" in next) {
        out.push(demo(drawing, next.code));
        i++;
      } else out.push(`<div class="demo">${drawing}</div>`);
    } else if ("code" in block) out.push(code(block.code));
    else if ("heading" in block) out.push(`<h3 id="${slug(block.heading)}">${line(block.heading)}</h3>`);
    else out.push(inline(block.text));
  }
  return out.join("");
};
const KEYS =
  /\b(?:(?:Cmd|Ctrl|Shift|Alt|Option)(?:\+| and )?)*(?:Tab|Enter|Space|Escape|Backspace|Delete|Home|End|Page Up|Page Down)\b|\b(?:Up|Down|Left|Right)\b(?= |,|\.)/g;
/** Draws the names of keys as keys, outside of tags and code. */
export const keys = (html: string) =>
  html
    .split(/(<(?:code|kbd)[\s\S]*?<\/(?:code|kbd)>|<[^>]+>)/)
    .map((part, i) => (i % 2 ? part : part.replace(KEYS, "<kbd>$&</kbd>")))
    .join("");
/** What a part says beside its bullets, such as a table. */
export const rest = (markdown = "") =>
  markdown
    .split(/\n(?=- )/)
    .map((x, _i) =>
      x.startsWith("- ")
        ? x
            .split(/\n\s*\n/)
            .slice(1)
            .join("\n\n")
        : x,
    )
    .join("\n\n")
    .trim();
export const bullets = (markdown = "") =>
  markdown
    .replace(/^!\[.*$/gm, "")
    .split(/\n(?=- )/)
    .filter((x) => x.startsWith("- "))
    .map((x) => x.slice(2).replace(/\n\s*/g, " ").trim());
/** Shows a part only while its library is picked. Its headings get their own addresses, as both libraries have the same ones. */
export const only = (lib: Lib, html: string) =>
  html &&
  `<div data-only="${lib}">${lib === "phone" ? html.replace(/<h([23]) id="/g, '<h$1 id="phone-') : html}<!--end--></div>`;
