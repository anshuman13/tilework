import colours from "../tokens/colours.json";
import file from "../tokens/themes.json";
import { ICONS, icon, realIcon } from "./icons";
import { esc, rich } from "./markdown";
import { COLOURS, colour, DOCS, type Mode, read, role, SIZES, sections } from "./repo";
import { drawing } from "./thumbs";

const plain = (text: string) => esc(text.replace(/\[(\w+)\](\[[^\]]*\])?/g, "$1"));
const table = (head: string[], rows: string[][]) =>
  `<table><thead><tr>${head.map((cell) => `<th>${cell}</th>`).join("")}</tr></thead><tbody>${rows.map((row) => `<tr>${row.map((cell) => `<td>${cell}</td>`).join("")}</tr>`).join("")}</tbody></table>`;
const cards = (items: [string, string, string?][], kind = "three") =>
  `<div class="demo ${kind}">${items
    .map(
      ([drawing, title, text]) =>
        `<figure><div class="th"><div class="in">${drawing}</div></div><figcaption><strong>${title}</strong>${text ?? ""}</figcaption></figure>`,
    )
    .join("")}</div>`;
const hero = (drawing: string) => `<div class="stage hero th big"><div class="in">${drawing}</div></div>`;

const SETS: Record<string, string[]> = {
  Surfaces: ["bg", "surface", "groupCard", "raised", "sunken", "hover", "selected", "scrim"],
  "Text and lines": ["fg", "fgStrong", "fgMuted", "fgFaint", "border", "borderCard", "borderStrong"],
  "Accent and main button": ["accent", "accentSoft", "primary", "onPrimary"],
  States: ["ok", "okContainer", "warn", "warnContainer", "err", "errContainer", "info", "infoContainer"],
  Kinds: Object.keys(COLOURS).filter((name) => name.startsWith("hue")),
  Charts: Object.keys(COLOURS).filter((name) => /^(chart|gain|loss|heat)/.test(name)),
};
const OTHER = Object.keys(COLOURS).filter((name) => !Object.values(SETS).flat().includes(name));

const value = (hex: string) =>
  hex.length === 9 ? `${hex.slice(0, 7)} ${Math.round(parseInt(hex.slice(7), 16) / 2.55)}%` : hex;
const swatches = (names: string[]) =>
  names
    .map((name) => {
      const light = colour(name, "light"),
        dark = colour(name, "dark");
      return `<div class="swatch"><div class="two" title="Light, dark"><i style="background:${light}"></i><i style="background:${dark}"></i></div><div><code>${name}</code><span>${plain(DOCS.colours[name] ?? "")}</span></div><div class="hex">${value(light)}\n${value(dark)}</div></div>`;
    })
    .join("");

const light = (hex: string) => {
  const [r, g, b] = [1, 3, 5]
    .map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
    .map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const ratio = (a: string, b: string) => {
  const [high, low] = [light(a), light(b)].sort((x, y) => y - x);
  return ((high + 0.05) / (low + 0.05)).toFixed(1);
};
const contrast = () => {
  const pairs = [
    ["Text", "fg", "surface"],
    ["Muted text", "fgMuted", "surface"],
    ["Link", "accent", "surface"],
    ["Text on the main button", "onPrimary", "primary"],
    ["Went well", "ok", "surface"],
    ["Needs a look", "warn", "surface"],
    ["Failed", "err", "surface"],
  ];
  return table(
    ["Use", "Light", "Dark"],
    pairs.map(([use, front, back]) => [
      use,
      ...(["light", "dark"] as Mode[]).map(
        (mode) =>
          `<b class="aa" style="color:${colour(front, mode)};background:${colour(back, mode)}">Aa</b>${ratio(colour(front, mode), colour(back, mode))}`,
      ),
    ]),
  );
};

type Shade = string | Record<Mode, string>;
type Theme = {
  id: string;
  name: string;
  shades?: Record<string, Shade>;
  roles?: Record<string, Record<Mode, string>>;
};
const themes = file.themes as Theme[];
/** The value of a role in a theme: its own, else the one of its shade, else that of Violet. */
const inTheme = (theme: Theme, name: string, mode: Mode) => {
  const shades = colours.roles[name as keyof typeof colours.roles].from.split(" / ");
  const shade = theme.shades?.[shades[mode === "dark" ? 0 : shades.length - 1]];
  return theme.roles?.[name]?.[mode] ?? (typeof shade === "object" ? shade[mode] : shade) ?? role(name, mode);
};

const picker = () =>
  `<div class="pick" role="group" aria-label="Theme">${themes
    .map((theme, i) => {
      const data = (["light", "dark"] as Mode[])
        .map(
          (mode) =>
            `data-${mode}="${inTheme(theme, "accent", mode)}" data-${mode}-soft="${inTheme(theme, "accentSoft", mode)}"`,
        )
        .join(" ");
      return `<button type="button" aria-pressed="${i === 0}" ${data}><i style="background:linear-gradient(90deg,${inTheme(theme, "accent", "light")} 50%,${inTheme(theme, "accent", "dark")} 50%)"></i>${theme.name}</button>`;
    })
    .join("")}</div>`;

const phone = (mode: Mode) => {
  const article = (title: string, text: string) =>
    `<div class="rw"><i></i><div><strong>${title}</strong><small>${text}</small></div></div>`;
  return (
    `<div class="reader ${mode}-colours"><div class="ttl">Reading list</div><div class="chips"><em class="on">All</em><em>Unread</em><em>Saved</em></div>` +
    `<div class="grp">${article("Rivers of the north", "12 min left")}${article("A short history of bread", "Finished")}</div>` +
    `<div class="more">Show all 24</div><div class="set">Remind me daily<i></i></div><div class="cta">Add an article</div></div>`
  );
};
const preview = () =>
  `<div class="preview" role="img" aria-label="A reading list in the chosen theme, light and dark">${phone("light")}${phone("dark")}</div>`;

const halves = (items: [string, string][]) =>
  `<div class="halves">${items
    .map(
      ([title, name]) =>
        `<div><div><i style="background:${role(name, "light")}"></i><i style="background:${role(name, "dark")}"></i></div><strong>${title}</strong></div>`,
    )
    .join("")}</div>`;

const link = (id: string, text: string) => `<a href="/${id}/">${text}</a>`;
const zone = (name: string, kind = "") => `<div class="z ${kind}"><b>${name}</b></div>`;
const screen = (html: string) => `<div class="scr">${html}</div>`;
const LIST = screen(zone("1") + zone("2", "slim") + zone("3", "g") + zone("4"));
const DETAIL = screen(zone("1") + zone("2", "g"));
const FORM = screen(zone("1") + zone("2", "g") + zone("3"));
const WIDE = `<div class="scr w">${zone("1", "side")}<div class="cl">${zone("2") + zone("3", "g")}</div></div>`;
const screens = () =>
  cards(
    [
      [
        LIST,
        "List",
        `1 ${link("page-header", "Page header")}<br>2 ${link("search-field", "Search field")} and ${link("chip", "chips")}, which scroll away<br>3 ${link("section", "Sections")} of ${link("list-row", "rows")}<br>4 ${link("nav-bar", "Navigation bar")}`,
      ],
      [
        DETAIL,
        "Detail",
        `1 ${link("page-header", "Page header")} with the way back<br>2 ${link("card", "Cards")}, ${link("key-value-list", "facts")} or ${link("markdown", "text")}`,
      ],
      [
        FORM,
        "Form",
        `1 Title and close<br>2 ${link("text-field", "Fields")}, one under the other<br>3 One button, above the keyboard. All in a ${link("form-sheet", "form sheet")}`,
      ],
      [
        WIDE,
        "Tablet or phone on its side",
        `1 ${link("nav-rail", "Navigation rail")}<br>2 ${link("page-header", "Page header")}<br>3 Page, at most 760dp wide`,
      ],
    ],
    "",
  );

const bar = (width: number | string) =>
  `<div class="ln" style="width:${typeof width === "number" ? `${width}px` : width}"></div>`;
const page = `<div class="scr full"><div class="hd">Garden</div><div class="f">${icon("search", 14)}<span class="mu">Search</span></div><div class="grow col">${[
  ["Seeds", "4 packets"],
  ["Tools", "Changed today"],
  ["Watering", "Every third day"],
]
  .map(([title, text]) => `<div><div class="t">${title}</div><div class="m">${text}</div></div>`)
  .join("")}</div><div class="navs">${icon("note", 18)}${icon("calendar", 18)}${icon("gear", 18)}</div></div>`;
const gap = (space: number) => `<div class="gap"><i></i><b style="height:${space}px"></b><i></i></div>`;

const FIELD = `<div class="f ring"><span>Garden<span class="caret"></span></span></div>`;
const WRONG = `<div class="col" style="gap:5px"><div class="f ring bad">32 March</div><span class="bad">There is no such day</span></div>`;
const OFF = `<div class="b fill" style="opacity:.38">Save</div>`;
const CHOSEN = `<div class="seg"><div class="on">Day</div><div>Week</div></div>`;
const states = () =>
  cards([
    [`<div class="b fill">Save</div>`, "On"],
    [OFF, "Off"],
    [FIELD, "Has the focus"],
    [WRONG, "Wrong"],
    [CHOSEN, "Chosen"],
    [`<div class="col">${bar(150) + bar(125) + bar(100)}</div>`, "Loading"],
  ]);
const tap = `<div class="tt">${icon("star-empty", 56)}</div>`;
const aa = (front: string, back: string) =>
  `<div class="aas">${(["light", "dark"] as Mode[]).map((mode) => `<b style="color:${colour(front, mode)};background:${colour(back, mode)}">Aa</b>`).join("")}</div>`;

const sizes = (names: string[], corner = false) =>
  names
    .map((name) => {
      const dp = SIZES.dp[name],
        text = DOCS.sizes[name] ?? "";
      const use = /step \d+\.$/.test(text)
        ? ""
        : `<small>${plain(text.replace(/^Spacing, step \d+; (.)/, (_, first) => first.toUpperCase()))}</small>`;
      const shape = corner ? `<i class="corner" style="border-radius:${dp}px"></i>` : `<i style="width:${dp}px"></i>`;
      return `<div class="size"><code>${name}</code><span>${dp === 999 ? "round" : `${dp}dp`}</span><div>${shape}${use}</div></div>`;
    })
    .join("");

const styles = () =>
  Object.entries(SIZES.type)
    .map(
      ([name, type]) =>
        `<div class="type"><p style="font-size:${type.size}px;line-height:${type.line}px;font-weight:${type.weight}">Water the lemon tree</p><div><code>${name}</code><span>${type.size}/${type.line}sp, ${type.weight}</span><span>${plain(DOCS.sizes[name] ?? "")}</span></div></div>`,
    )
    .join("");
const sample = (name: string, text: string, muted = false) => {
  const { size, line, weight } = SIZES.type[name];
  return `<p style="font-size:${size}px;line-height:${line}px;font-weight:${weight}${muted ? ";color:var(--muted)" : ""}">${text}</p>`;
};
const specimen = `<div class="spec">${sample("largeTitle", "Lemon tree")}${sample("title", "Watering")}${sample("body", "Every third day while it is warm. Once a week in winter.")}${sample("caption", "Changed today", true)}</div>`;

const LANES = [
  ["motionEaseIn", "motionDuration", "Comes in", "Sheets and the next page."],
  ["motionEaseOut", "motionDuration", "Goes away", "Closing a drawer, going back."],
  ["", "dur", "Fades", "Small changes in place."],
];
const motion = () =>
  `<div class="stage hero motion">${LANES.map(([ease, duration, title]) => {
    const ms = SIZES.ms[duration],
      move = ease ? `left ${ms}ms cubic-bezier(${SIZES.easing[ease]})` : `opacity ${ms}ms linear`;
    return `<div><strong>${title}</strong><div class="lane${ease ? "" : " fade"}"><i style="transition:${move}"></i></div></div>`;
  }).join("")}<button class="btn" id="play" type="button">Play</button></div>`;
const speeds = () =>
  table(
    ["Name", "Value", "For"],
    [...LANES, ["", "durFast", "", "The smallest changes."]].map(([ease, duration, , text]) => [
      `<code>${duration}</code>${ease && `<br><code>${ease}</code>`}`,
      `${SIZES.ms[duration]} ms${ease && `<br>${SIZES.easing[ease].join(", ")}`}`,
      text,
    ]),
  );

const question = `<div class="dlg ask2"><div class="t">Delete this note?</div><div class="m">It cannot be brought back.</div><div class="r"><div class="b">Cancel</div><div class="b bad">Delete</div></div></div>`;

const words = () =>
  table(
    ["For", "Write", "Avoid"],
    [
      ["A button", "Copy link", "Copy Link To Clipboard"],
      ["Work in progress", "Saving…", "Please wait"],
      ["Before deleting", "Delete this note? It cannot be brought back.", "Are you sure?"],
      ["The button under it", "Delete", "OK"],
      ["Something failed", "Could not load the notes. Try again", "Error 500"],
      ["An empty page", "No notes yet. Write the first one.", "No data"],
    ],
  );

const icons = () =>
  `<input class="filter" type="search" placeholder="Search icons" aria-label="Search icons"><div class="icons">${ICONS.map(
    (name) => `<button type="button" data-name="${name}">${realIcon(name, 22)}<span>${name}</span></button>`,
  ).join("")}</div><p class="none" role="status" hidden>No icon has that name.</p>`;

const topic = (title: string) => {
  const [lead, ...named] = sections(read("docs/foundations.md"))[title].split(/^### /m);
  return {
    lead: lead.trim(),
    named: Object.fromEntries(
      named.map((part) => [part.slice(0, part.indexOf("\n")), part.slice(part.indexOf("\n")).trim()]),
    ),
  };
};
const CODE = "In code";
const rules = (title: string): Parts => {
  const { lead, named } = topic(title);
  return Object.fromEntries(
    [["Rules", lead], ...Object.entries(named)]
      .filter(([name, text]) => text && name !== CODE)
      .map(([name, text]) => [name, rich(text)]),
  );
};
const own = (title: string) => rich(topic(title).named[CODE]);
const example = (id: string) => rich(sections(read(`docs/components/${id}.md`)).Example);

/** The sections of a tab by their titles. What stands above the first title has the title "". */
type Parts = Record<string, string>;
type Foundation = { lead: string; words: string; overview: () => Parts; guidelines: () => Parts; code: () => Parts };
export const FOUNDATIONS: Record<string, Foundation> = {
  Colour: {
    lead: "Pick a theme. Every one is readable in light and dark.",
    words: "theming themes accent palette dark light",
    overview: () => ({
      "": picker() + preview(),
      Status: halves([
        ["Done", "done"],
        ["Attention", "waiting"],
        ["Failed", "failed"],
      ]),
      "Surfaces and text": halves([
        ["Page", "page"],
        ["Field", "field"],
        ["Text", "text"],
      ]),
    }),
    guidelines: () => rules("Colour"),
    code: () => ({
      Example: example("theme"),
      ...Object.fromEntries(Object.entries(SETS).map(([title, names]) => [title, swatches(names)])),
      "Code, terminal and other": swatches(OTHER),
    }),
  },
  Text: {
    lead: "A few styles, each with one job.",
    words: "typography fonts type styles",
    overview: () => ({
      "": hero(specimen),
      Styles: cards([
        [sample("title", "Lemon tree"), "Title", "Names a page."],
        [sample("body", "Water it today"), "Body", "What people read."],
        [sample("caption", "Changed today", true), "Caption", "Small facts beside it."],
      ]),
      Fonts: cards(
        [
          [`<p style="font-size:44px;font-weight:600">Inter</p>`, "Inter", "For everything people read."],
          [`<p style="font-size:26px;font-family:JB">JetBrains</p>`, "JetBrains Mono", "For code."],
        ],
        "",
      ),
    }),
    guidelines: () => rules("Text"),
    code: () => ({ Example: example("text"), Styles: styles() }),
  },
  Layout: {
    lead: "One thing at a time, with room around it.",
    words: "spacing space screens corners sizes grid",
    overview: () => ({
      "": hero(page),
      Space: cards([
        [gap(8), "Together", "Things that belong together."],
        [gap(24), "Apart", "Two groups."],
        [
          `<div class="edge">${bar("100%") + bar("100%") + bar("60%")}</div>`,
          "At the sides",
          "The same margin on every page.",
        ],
      ]),
      Corners: cards(
        [
          ["radius", "Fields"],
          ["radiusLg", "Cards"],
          ["radiusPill", "Buttons"],
        ].map(([name, title]) => [`<i class="corner" style="border-radius:${SIZES.dp[name]}px"></i>`, title]),
      ),
    }),
    guidelines: () => {
      const { Screens, ...rest } = rules("Layout");
      return { Screens: screens(), "Bars and lists": Screens, ...rest };
    },
    code: () => ({
      Example: example("app-scaffold"),
      Space: sizes(Object.keys(SIZES.dp).filter((name) => /^sp\d/.test(name))),
      Corners: sizes(["radiusSm", "radius", "radiusLg", "radiusSheet", "radiusPill"], true),
      Sizes: sizes([
        "iconSm",
        "icon",
        "iconMd",
        "controlSm",
        "controlMd",
        "buttonMd",
        "touch",
        "buttonLg",
        "fab",
        "rowOne",
        "rowTwo",
        "rowThree",
      ]),
    }),
  },
  Icons: {
    lead: `${ICONS.length} icons. Tap one to copy its name.`,
    words: "codicons lucide symbols",
    overview: () => ({ "": icons() }),
    guidelines: () => rules("Icons"),
    code: () => ({ Example: example("icon"), Names: rich(sections(read("README.md")).Icons) }),
  },
  Motion: {
    lead: "Short moves that show where things come from.",
    words: "animation speed duration easing",
    overview: () => ({
      "": motion(),
      "Where you see it": cards([
        [drawing("sheet"), "Sheet", "Slides up from the bottom."],
        [drawing("side-drawer"), "Drawer", "Slides in from the side."],
        [drawing("spinner"), "Loading", "Turns beside a word."],
      ]),
    }),
    guidelines: () => rules("Motion"),
    code: () => ({ Example: own("Motion"), Speeds: speeds() }),
  },
  Accessibility: {
    lead: "Easy to tap, easy to read, clear without colour.",
    words: "states contrast touch size talkback",
    overview: () => ({
      "": hero(tap),
      "Easy to read": cards([
        [aa("fg", "surface"), "Text"],
        [aa("fgMuted", "surface"), "Small facts"],
        [aa("onPrimary", "primary"), "Button"],
      ]),
      "Clear without colour": cards([
        [OFF, "Off", "Faded, in the same place."],
        [WRONG, "Wrong", "The reason is under it."],
        [CHOSEN, "Chosen", "A fill and heavier text."],
      ]),
    }),
    guidelines: () => {
      const { States, ...rest } = rules("Accessibility");
      return { ...rest, States: states() + States };
    },
    code: () => ({ Example: example("icon-button") + own("Accessibility"), Contrast: contrast() }),
  },
  Writing: {
    lead: "Short, plain words that say what happens.",
    words: "words strings language translate tone",
    overview: () => ({
      "": hero(question),
      "Say what happens": cards([
        [
          `<div class="mid"><div class="t">Could not load the notes</div><div class="b sm">Try again</div></div>`,
          "Something failed",
          "What failed and what to do.",
        ],
        [
          `<div class="mid"><div class="t">No notes yet</div><div class="m">Write the first one.</div></div>`,
          "Nothing here",
          "What will show here.",
        ],
        [`<div class="spin"></div><div class="t">Saving…</div>`, "Busy", "What is going on."],
      ]),
    }),
    guidelines: () => ({ ...rules("Writing"), Examples: words() }),
    code: () => ({ Example: own("Writing") }),
  },
};
