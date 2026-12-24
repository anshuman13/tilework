const WORDS = 120,
  SECTIONS = 3;

const inside = (html: string) => (html.match(/<main>([\s\S]*)<\/main>/)?.[1] ?? "").replace(/<svg[\s\S]*?<\/svg>/g, "");
const count = (html: string, tag: RegExp) => html.match(tag)?.length ?? 0;

type Allowed = { words?: boolean; sections?: boolean };

/** What makes an overview too busy. `names` are the names in code that must not show on it. */
export const busy = (html: string, names: string[], allowed: Allowed = {}): string[] => {
  const main = inside(html),
    text = main.replace(/<[^>]*>/g, " ");
  const words = count(text, /[\p{L}\p{N}]\S*/gu),
    parts = count(main, /<h2[ >]/g);
  const shown = text.match(/\w+/g) ?? [];
  return [
    count(main, /<h1[ >]/g) !== 1 && "does not have one title",
    count(main, /class="lead"/g) > 1 && "has more than one line under the title",
    count(main, /class="[^"]*\bhero\b/g) > 1 && "has more than one large picture",
    !allowed.words && words > WORDS && `has ${words} words, and ${WORDS} is the most`,
    !allowed.sections && parts > SECTIONS && `has ${parts} sections, and ${SECTIONS} is the most`,
    /<table[ >]/.test(main) && "has a table",
    /<[uo]l[ >]/.test(main) && "has a list with bullets or numbers",
    /<(code|pre)[ >]/.test(main) && "has code",
    ...names.filter((name) => shown.includes(name)).map((name) => `has the code name ${name}`),
    /#[0-9a-f]{6}\b/i.test(text) && "has a hex value",
  ].filter((problem) => problem !== false);
};

/** Menus in the page beside its tabs, such as breadcrumbs, a list of its sections or links to the next page. */
export const extraMenus = (html: string) => count(inside(html), /<nav(?![^>]*class="tabs2")/g);

/** The sentences of a tab. The line under the title is on every tab, and headings, code and drawings are no sentences. */
export const sentences = (html: string) =>
  new Set(
    inside(html)
      .replace(/<p class="lead">.*?<\/p>|<pre[\s\S]*?<\/pre>|<(h[1-3]|strong|th)[ >].*?<\/\1>/g, "\n")
      .replace(/<div class="(?:th|stage)\b[\s\S]*?(?=<figcaption|<h2|$)/g, "\n")
      .replace(/<\/?(a|code|em|b|i)( [^>]*)?>/g, "")
      .split(/<[^>]*>|\n|(?<=[.!?])\s+/)
      .map((sentence) => sentence.trim())
      .filter((sentence) => sentence.split(/\s+/).length > 3),
  );

export const repeated = (tabs: string[]) => {
  const all = tabs.flatMap((html) => [...sentences(html)]);
  return [...new Set(all.filter((sentence, i) => all.indexOf(sentence) !== i))];
};
