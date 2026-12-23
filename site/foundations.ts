import { ICONS, icon, realIcon } from "./icons";
import { esc, rich } from "./markdown";
import { COLOURS, colour, DOCS, type Mode, read, SIZES, sections } from "./repo";

const plain = (text: string) => esc(text.replace(/\[(\w+)\](\[[^\]]*\])?/g, "$1"));
const table = (head: string[], rows: string[][]) =>
  `<table><thead><tr>${head.map(cell => `<th>${cell}</th>`).join("")}</tr></thead><tbody>${rows.map(row => `<tr>${row.map(cell => `<td>${cell}</td>`).join("")}</tr>`).join("")}</tbody></table>`;
const demo = (items: [string, string, string][]) => `<div class="demo">${items.map(([drawing, title, text]) =>
  `<figure><div class="th"><div class="in">${drawing}</div></div><figcaption><strong>${title}</strong>${text}</figcaption></figure>`).join("")}</div>`;

const SETS: Record<string, string[]> = {
  "Surfaces": ["bg", "surface", "groupCard", "raised", "sunken", "hover", "selected", "scrim"],
  "Text and lines": ["fg", "fgStrong", "fgMuted", "fgFaint", "border", "borderCard", "borderStrong"],
  "Accent and main button": ["accent", "accentSoft", "primary", "onPrimary"],
  "States": ["ok", "okContainer", "warn", "warnContainer", "err", "errContainer", "info", "infoContainer"],
  "Kinds": Object.keys(COLOURS).filter(name => name.startsWith("hue")),
  "Charts": Object.keys(COLOURS).filter(name => /^(chart|gain|loss|heat)/.test(name)),
};
const OTHER = Object.keys(COLOURS).filter(name => !Object.values(SETS).flat().includes(name));

const value = (hex: string) => hex.length === 9 ? `${hex.slice(0, 7)} ${Math.round(parseInt(hex.slice(7), 16) / 2.55)}%` : hex;
const swatches = (names: string[]) => names.map(name => {
  const light = colour(name, "light"), dark = colour(name, "dark");
  return `<div class="swatch"><div class="two" title="Light, dark"><i style="background:${light}"></i><i style="background:${dark}"></i></div><div><code>${name}</code><span>${plain(DOCS.colours[name] ?? "")}</span></div><div class="hex">${value(light)}\n${value(dark)}</div></div>`;
}).join("");

const light = (hex: string) => {
  const [r, g, b] = [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16) / 255).map(v => v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4);
  return .2126 * r + .7152 * g + .0722 * b;
};
const ratio = (a: string, b: string) => {
  const [high, low] = [light(a), light(b)].sort((x, y) => y - x);
  return ((high + .05) / (low + .05)).toFixed(1);
};
const contrast = () => {
  const pairs = [["Text", "fg", "surface"], ["Muted text", "fgMuted", "surface"], ["Link", "accent", "surface"], ["Text on the main button", "onPrimary", "primary"], ["Went well", "ok", "surface"], ["Needs a look", "warn", "surface"], ["Failed", "err", "surface"]];
  return table(["Use", "Light", "Dark"], pairs.map(([use, front, back]) => [use, ...(["light", "dark"] as Mode[]).map(mode =>
    `<b class="aa" style="color:${colour(front, mode)};background:${colour(back, mode)}">Aa</b>${ratio(colour(front, mode), colour(back, mode))}`)]));
};

const link = (id: string, text: string) => `<a href="/${id}/">${text}</a>`;
const zone = (name: string, kind = "") => `<div class="z ${kind}"><b>${name}</b></div>`;
const screen = (html: string) => `<div class="scr">${html}</div>`;
const screens = () => demo([
  [screen(zone("1") + zone("2", "slim") + zone("3", "g") + zone("4")), "List", `1 ${link("page-header", "Page header")}<br>2 ${link("search-field", "Search field")} and ${link("chip", "chips")}, which scroll away<br>3 ${link("section", "Sections")} of ${link("list-row", "rows")}<br>4 ${link("nav-bar", "Navigation bar")}`],
  [screen(zone("1") + zone("2", "g")), "Detail", `1 ${link("page-header", "Page header")} with the way back<br>2 ${link("card", "Cards")}, ${link("key-value-list", "facts")} or ${link("markdown", "text")}`],
  [screen(zone("1") + zone("2", "g") + zone("3")), "Form", `1 Title and close<br>2 ${link("text-field", "Fields")}, one under the other<br>3 One button, above the keyboard. All in a ${link("form-sheet", "form sheet")}`],
  [`<div class="scr w">${zone("1", "side")}<div class="cl">${zone("2") + zone("3", "g")}</div></div>`, "Tablet or phone on its side", `1 ${link("nav-rail", "Navigation rail")}<br>2 ${link("page-header", "Page header")}<br>3 Page, at most 760dp wide`],
]);

const bar = (width: number) => `<div class="ln" style="width:${width}px"></div>`;
const states = () => demo([
  [`<div class="b fill">Save</div>`, "On", "Ready to tap."],
  [`<div class="b fill" style="opacity:.38">Save</div>`, "Off", "38% for buttons, 50% for fields and choices."],
  [`<div class="f" style="width:180px;box-shadow:0 0 0 1px var(--fg)"><span>Garden<span class="caret"></span></span></div>`, "Has the focus", "An outline in the colour of the text."],
  [`<div class="col" style="gap:5px"><div class="f" style="width:180px;box-shadow:0 0 0 1px var(--err)">32 March</div><span style="color:var(--err);font-size:12px">There is no such day</span></div>`, "Wrong", "A red outline and the reason under it."],
  [`<div class="seg"><div class="on">Day</div><div>Week</div></div>`, "Chosen", "A fill and an outline."],
  [`<div class="col">${bar(180) + bar(150) + bar(120)}</div>`, "Loading", "Grey shapes in the place of what loads."],
]);

const touch = () => demo([
  [`<div class="tt">${icon("star-empty", 22)}</div>`, "48 by 48dp", "The icon is small, the area around it is not."],
  [`<div class="tt" style="width:auto;padding:0 10px"><div class="b sm" style="height:32px">Small</div></div>`, "Small buttons too", "32dp to look at, 48dp to tap."],
]);

const sizes = (names: string[], corner = false) => names.map(name => {
  const dp = SIZES.dp[name], text = DOCS.sizes[name] ?? "";
  const use = /step \d+\.$/.test(text) ? "" : `<small>${plain(text.replace(/^Spacing, step \d+; (.)/, (_, first) => first.toUpperCase()))}</small>`;
  const shape = corner ? `<i class="corner" style="border-radius:${dp}px"></i>` : `<i style="width:${dp}px"></i>`;
  return `<div class="size"><code>${name}</code><span>${dp === 999 ? "round" : `${dp}dp`}</span><div>${shape}${use}</div></div>`;
}).join("");

const styles = () => Object.entries<any>(SIZES.type).map(([name, type]) =>
  `<div class="type"><p style="font-size:${type.size}px;line-height:${type.line}px;font-weight:${type.weight}">Water the lemon tree</p><div><code>${name}</code><span>${type.size}/${type.line}sp, ${type.weight}</span><span>${plain(DOCS.sizes[name] ?? "")}</span></div></div>`).join("");
const fonts = `<div class="type"><p style="font-size:24px">Inter, for everything people read</p></div><div class="type"><p style="font-size:20px;font-family:JB">JetBrains Mono, for code</p></div>`;

const motion = () => {
  const rows = [["motionEaseIn", "motionDuration", "Comes in", "Sheets and the next page."], ["motionEaseOut", "motionDuration", "Goes away", "Closing a drawer, going back."], ["", "dur", "Fade", "Small changes in place."], ["", "durFast", "Short fade", "The smallest changes."]];
  const lanes = rows.map(([ease, duration, title, text]) => {
    const ms = SIZES.ms[duration], move = ease ? `left ${ms}ms cubic-bezier(${SIZES.easing[ease]})` : `opacity ${ms}ms linear`;
    return `<div><div><strong>${title}</strong><span>${text}</span><small><code>${duration}</code> ${ms} ms</small></div><div class="lane${ease ? "" : " fade"}"><i style="transition:${move}"></i></div></div>`;
  });
  return `<div class="motion">${lanes.join("")}</div><button class="btn" id="play" type="button">Play</button>`;
};

const words = () => table(["For", "Write", "Avoid"], [
  ["A button", "Copy link", "Copy Link To Clipboard"],
  ["Work in progress", "Saving…", "Please wait"],
  ["Before deleting", "Delete this note? It cannot be brought back.", "Are you sure?"],
  ["The button under it", "Delete", "OK"],
  ["Something failed", "Could not load the notes. Try again", "Error 500"],
  ["An empty page", "No notes yet. Write the first one.", "No data"],
]);

const icons = () => `<input class="filter" type="search" placeholder="Search icons" aria-label="Search icons"><div class="icons">${ICONS.map(name =>
  `<button type="button" data-name="${name}">${realIcon(name, 22)}<span>${name}</span></button>`).join("")}</div>`;

const rules = (name: string) => rich(sections(read("docs/foundations.md"))[name]);
const example = () => rich(sections(read("docs/components/theme.md")).Example);

type Foundation = { lead: string; parts: () => Record<string, string> };
export const FOUNDATIONS: Record<string, Foundation> = {
  Colour: {
    lead: "Every colour comes from the theme, in light and in dark.",
    parts: () => ({
      "Rules": rules("Colour"),
      "Themes": rules("Theming") + example(),
      ...Object.fromEntries(Object.entries(SETS).map(([title, names]) => [title, swatches(names)])),
      "Code, terminal and other": swatches(OTHER),
    }),
  },
  Text: {
    lead: `${Object.keys(SIZES.type).length} text styles in Inter, with JetBrains Mono for code.`,
    parts: () => ({ "Styles": styles(), "Rules": rules("Text"), "Fonts": fonts }),
  },
  Layout: {
    lead: "How a screen is built, and the space between its parts.",
    parts: () => ({
      "Screens": screens(),
      "Rules": rules("Layout"),
      "Space": rules("Spacing") + sizes(Object.keys(SIZES.dp).filter(name => /^sp\d/.test(name))),
      "Corners": sizes(["radiusSm", "radius", "radiusLg", "radiusSheet", "radiusPill"], true),
      "Sizes": sizes(["iconSm", "icon", "iconMd", "controlSm", "controlMd", "buttonMd", "touch", "buttonLg", "fab", "rowOne", "rowTwo", "rowThree"]),
    }),
  },
  Icons: {
    lead: `${ICONS.length} icons. Tap one to copy its name.`,
    parts: () => ({ "Rules": rules("Icons"), "All icons": icons() }),
  },
  Motion: {
    lead: "How long things move, and when they stand still.",
    parts: () => ({ "Speeds": motion(), "Rules": rules("Motion") }),
  },
  Accessibility: {
    lead: "What every screen needs so everyone can use it.",
    parts: () => ({ "Rules": rules("Accessibility"), "Touch size": touch(), "Contrast": contrast(), "States": states() + rules("States") }),
  },
  Writing: {
    lead: "Short, plain words that say what happens.",
    parts: () => ({ "Rules": rules("Writing"), "Examples": words() }),
  },
};
