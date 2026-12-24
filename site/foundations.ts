import { advice } from "./component";
import { at, demo, esc, line, note, only, rich } from "./markdown";
import { guide } from "./pages";
import { doc, LIBS, read, sections, token } from "./read";
import { type Group, h2, ICON, type Item, page } from "./shell";

const FIRST: Item = { href: "/foundations/", title: "Overview" };
const D = "gpui/docs/foundations",
  G = "site/guides";
const phoneText = sections(read("compose/docs/foundations.md"));

const camel = (name: string) => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
/** A name as each library writes it. */
const names = (desktop: string, phone: string) =>
  desktop === phone
    ? `<code class="tk">${desktop}</code>`
    : `<code class="tk" data-only="desktop">${desktop}</code><code class="tk" data-only="phone">${phone}</code>`;
const FAMILIES: [string, string][] = [
  ["primary", "The main action, links and what is chosen."],
  ["highlight", "Draws the eye to something new, such as a count."],
  ["info", "Neutral news and help."],
  ["success", "Something is finished or added."],
  ["warning", "Something is due soon or needs care."],
  ["danger", "Something failed, or will be deleted."],
  ["neutral", "Labels and tags without a meaning."],
];
/** `info` is already the blue text colour of the phone library, so its fill has a longer name. */
const named = (part: string, family: string) => (part === "" && family === "info" ? "info_fill" : part + family);
const PARTS = ["", "text_", "background_", "background_strong_", "border_", "border_strong_"];
const colour = (name: string) => {
  const found = token(name);
  if (!found) throw new Error(`tokens/colours.json has no colour ${name}`);
  return found;
};
/** Both values of a colour as one CSS value. */
const css = (name: string) => `light-dark(${colour(name).light},${colour(name).dark})`;
const phoneName = (name: string) =>
  name in (colour(name).names ?? {})
    ? camel(name)
    : (colour(name).phone?.find((x) => x === camel(name)) ?? colour(name).phone?.[0] ?? camel(name));

type Kind = "fill" | "text" | "border";
const swatch = (kind: Kind, name: string) =>
  kind === "text"
    ? `<b class="aa" style="color:${css(name)}">Aa</b>`
    : `<i class="swatch ${kind}" style="--c:${css(name)}"></i>`;
const table = (kind: Kind, rows: [string, string][]) =>
  `<div class="wide"><table class="tokens"><thead><tr><th>Sample</th><th>Token</th><th>Light</th><th>Dark</th></tr></thead><tbody>${rows
    .map(
      ([name, use]) =>
        `<tr><td>${swatch(kind, name)}</td><td>${names(name, phoneName(name))}${use && `<p>${use}</p>`}</td><td class="hex">${colour(name).light}</td><td class="hex">${colour(name).dark}</td></tr>`,
    )
    .join("")}</tbody></table></div>`;
const family = (part: string, use = true): [string, string][] =>
  FAMILIES.map(([name, about]) => [named(part, name), use ? about : ""]);
const live = (drawing: string, desktop: string, phone: string) =>
  LIBS.map((lib) =>
    only(lib, demo(`<div class="stage live">${drawing}</div>`, lib === "desktop" ? desktop : phone, true)),
  ).join("");
const lead = (text: string) => `<p>${line(text)}</p>`;
const btn = (name: string, text: string) => `<span class="btn main" style="--fill:${css(name)}">${text}</span>`;
const callout = (name: string, title: string, text: string) =>
  `<div class="callout" style="background:${css(`background_${name}`)};border-color:${css(`border_${name}`)}"><b style="color:${css(`text_${name}`)}">${title}</b><span>${text}</span></div>`;

const light = (hex: string) => {
  const [r, g, b] = [1, 3, 5]
    .map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
    .map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const ratio = (a: string, b: string) => {
  const [x, y] = [light(a), light(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
};
const contrast = (text: string, back: string) =>
  (["light", "dark"] as const)
    .map((mode) => {
      const r = ratio(colour(text)[mode], colour(back)[mode]);
      return `<td class="hex ${r < 4.5 ? "low" : ""}">${r.toFixed(1)}</td>`;
    })
    .join("");
const title = (name: string) => name[0].toUpperCase() + name.slice(1);

const colourPage = () =>
  [
    note(
      "info",
      "Colour is never the only sign",
      "<p>Some people cannot tell two colours apart. Put a word or an icon beside every status.</p>",
    ),
    h2("The set"),
    lead(
      "Pick the colour by what you mean, then the part by where it goes. Text can be read on both backgrounds in its row.",
    ),
    `<div class="wide"><div class="set"><span></span>${["Fill", "Text", "Background", "Strong background", "Border", "Strong border"].map((x) => `<small>${x}</small>`).join("")}${FAMILIES.map(
      ([f]) =>
        `<b>${title(f)}</b>${PARTS.map(
          (p, i) =>
            `<i style="${i === 0 ? `background:${css(named(p, f))};color:${css("on_fill")}` : i === 1 ? `color:${css(p + f)}` : i < 4 ? `background:${css(p + f)};color:${css(`text_${f}`)}` : `box-shadow:inset 0 0 0 2px ${css(p + f)}`}">${i < 4 ? "Aa" : ""}</i>`,
        ).join("")}`,
    ).join("")}</div></div>`,
    h2("Fills"),
    lead(
      "Solid colours for the one thing that has to stand out. Words on them are always `on_fill`.".replace(
        "`on_fill`",
        "%",
      ),
    ).replace("%", names("on_fill", "onFill")),
    live(
      btn("primary", "Save trip") + btn("danger", "Delete"),
      `let c = Theme::of(cx).c;\n\ndiv()\n    .bg(c.primary)\n    .text_color(c.on_fill)\n    .child("Save trip")`,
      `val c = palette\n\nText(\n    "Save trip",\n    Modifier.background(c.primary),\n    color = c.onFill,\n)`,
    ),
    table("fill", family("")),
    h2("Text"),
    lead("Use the text colours for words and icons. A fill is often too light to read as text."),
    live(
      `<div class="words"><b>Weekend in Oslo</b><span>Two nights, three people</span><span><span class="soft">Changed yesterday</span> · <span style="color:${css("text_danger")}">Over budget</span></span></div>`,
      `div()\n    .child(div().text_color(c.text_heading).child("Weekend in Oslo"))\n    .child(div().text_color(c.text_danger).child("Over budget"))`,
      `Text("Weekend in Oslo", color = c.textHeading)\nText("Over budget", color = c.textDanger)`,
    ),
    table("text", [
      ["text_heading", "Titles and chosen items."],
      ["text_body", "Running text and labels."],
      ["text_subdued", "Descriptions, times and hints."],
      ["text_disabled", "What cannot be used now."],
      ...family("text_", false),
    ]),
    h2("Backgrounds"),
    lead("Neutral ones build the page. Coloured ones carry a message, with the border and text of the same colour."),
    live(
      `<div class="callouts">${callout("success", "Trip booked", "The tickets are in your mail.")}${callout("warning", "Passport expires soon", "Renew it before 4 May.")}</div>`,
      `div()\n    .bg(c.background_success)\n    .border_color(c.border_success)\n    .text_color(c.text_success)\n    .child("Trip booked")`,
      `Text(\n    "Trip booked",\n    Modifier\n        .background(c.backgroundSuccess)\n        .border(1.dp, c.borderSuccess),\n    color = c.textSuccess,\n)`,
    ),
    "<h3>Page and layers</h3>",
    table("fill", [
      ["background_page", "The window and the page."],
      ["background_subdued", "Side lists, bars and code."],
      ["background_raised", "Cards, menus and dialogs."],
      ["background_field", "Where you type."],
      ["background_disabled", "A field or button that is off."],
      ["background_hover", "A row under the pointer."],
      ["background_selected", "The chosen row."],
    ]),
    "<h3>Coloured</h3>",
    table("fill", family("background_", false)),
    "<h3>Coloured, strong</h3>",
    lead("For small things on a coloured background, such as badges."),
    `<div class="badges">${FAMILIES.map(([f]) => `<span style="background:${css(`background_strong_${f}`)};color:${css(`text_${f}`)}">${title(f)}</span>`).join("")}</div>`,
    table("fill", family("background_strong_", false)),
    h2("Borders"),
    lead("A border separates two areas of the same colour. The strong ones are for a control or a state."),
    table("border", [
      ["border_subdued", "Between rows and areas."],
      ["border_plain", "Around cards and fields."],
      ["border_control", "Check boxes and switches."],
      ["border_focus", "Around what has the keyboard."],
      ...family("border_", false),
      ...family("border_strong_", false),
    ]),
    h2("Charts"),
    lead("Take them in this order and join the rest as Other. They have no meaning, so never use them for a status."),
    `<div class="demo"><div class="stage live bars">${[118, 92, 74, 60, 44, 30].map((h, i) => `<i style="height:${h}px;background:${css(`chart_${i + 1}`)}"></i>`).join("")}</div></div>`,
    table(
      "fill",
      [1, 2, 3, 4, 5, 6].map((n) => [`chart_${n}`, ""]),
    ),
    only(
      "desktop",
      h2("Other colours") +
        rich(
          sections(doc(D, "colour").body)
            ["All colours"].split(/^(?=### )/m)
            .filter((x) => /^### (Kinds of things|Heat maps|Code|Terminal)/.test(x))
            .join(""),
          doc(D, "colour").images,
        ),
    ),
    h2("Contrast"),
    lead("Text needs 4.5 to 1 on what stands behind it. These are measured from the values above."),
    `<div class="wide"><table class="tokens"><thead><tr><th>Text and background</th><th>Light</th><th>Dark</th></tr></thead><tbody>${FAMILIES.map(([f]) => `<tr><td>${names(`text_${f}`, camel(`text_${f}`))} on ${names(`background_strong_${f}`, camel(`background_strong_${f}`))}</td>${contrast(`text_${f}`, `background_strong_${f}`)}</tr>`).join("")}</tbody></table></div>`,
    h2("Do and don't"),
    advice(
      "- Do use violet only for the main action, links and what is chosen.\n- Do keep most of the page in the neutral colours.\n- Do check your own colours with the test in Your own colours.\n- Don't use a chart colour for a status.\n- Don't put coloured text on the background of another colour.\n- Don't type a colour value. Take a name from this page.",
      "",
    ),
  ].join("");

type Step = { desktop?: number; phone?: number; value?: number; use: string };
type TextStyle = { size: number; line: number; weight: number };
type Size = { name: string; desktop: number; phone: number; use: string };
const sizes = (): Record<string, Size[]> => {
  const file = JSON.parse(read("tokens/sizes.json"));
  return Object.fromEntries(
    Object.entries<Record<string, Step>>(file)
      .filter(([, v]) => typeof v === "object")
      .map(([group, steps]) => [
        group,
        Object.entries(steps).map(([step, v]) => ({
          name: step,
          desktop: v.desktop ?? v.value!,
          phone: v.phone ?? v.value!,
          use: v.use,
        })),
      ]),
  );
};
const box = (kind: string, value: number) =>
  `<i class="box" style="${kind === "radius" ? `width:56px;height:36px;border-radius:${Math.min(value, 18)}px` : kind === "height" ? `width:72px;height:${value}px;border-radius:6px` : `width:${value}px;height:${value}px`}"></i>`;
const sizeTable = (group: string) =>
  `<div class="wide"><table class="tokens"><thead><tr><th>Sample</th><th>Token</th><th>Desktop</th><th>Phone</th></tr></thead><tbody>${sizes()
    [group].map(
      (s) =>
        `<tr><td>${LIBS.map((lib) => `<span data-only="${lib}">${box(group, s[lib])}</span>`).join("")}</td><td>${names(s.name.toUpperCase(), camel(s.name))}<p>${s.use}</p></td>${LIBS.map((lib) => `<td class="hex">${s[lib] === 999 ? "pill" : s[lib]}</td>`).join("")}</tr>`,
    )
    .join("")}</tbody></table></div>`;
const sizingPage = () =>
  [
    h2("Space"),
    lead("Use the named steps for padding and gaps. Leave at least twice as much space between groups as inside them."),
    live(
      '<div class="trip"><div><b>Weekend in Oslo</b><span class="soft">Two nights, three people</span></div><p><span class="btn main">Open</span><span class="btn">Share</span></p></div>',
      `div()\n    .p(tokens::SPACE_BASE)    // inside the card\n    .gap(tokens::SPACE_L)     // between its groups\n    .child(title.gap(tokens::SPACE_XS))\n    .child(buttons.gap(tokens::SPACE_S))`,
      `Column(\n    Modifier.padding(Tokens.spaceBase),                    // inside the card\n    verticalArrangement = Arrangement.spacedBy(Tokens.spaceL), // between its groups\n) {\n    Title()\n    Buttons()\n}`,
    ),
    sizeTable("space"),
    h2("Heights"),
    lead(
      "A pointer is exact and a finger is not, so the phone has taller controls. Every phone control can be touched on 48.",
    ),
    sizeTable("height"),
    h2("Icons"),
    lead("An icon is a little larger than the text beside it."),
    sizeTable("icon"),
    h2("Do and don't"),
    advice(
      "- Do take the step that fits what the space is for.\n- Do keep the gaps between the same things the same.\n- Don't type a number. A step that is missing is a question for the scale.\n- Don't add a line where space alone separates two groups.",
      "",
    ),
  ].join("");

const RUST: [string, string, number, number, string][] = [
  ["TEXT_LARGE_TITLE", "TEXT_LARGE_TITLE", 36, 600, "The title of a page"],
  ["TEXT_HEADING", "TEXT_HEADING", 28, 600, "A part of longer text"],
  ["TEXT_TITLE", "TEXT_TITLE", 24, 600, "A section or dialog"],
  ["TEXT_BODY", "TEXT_BODY", 20, 400, "Controls and rows"],
  ["TEXT_SMALL", "TEXT_SMALL", 18, 400, "The second line of a row"],
  ["TEXT_META", "TEXT_META", 16, 400, "Times and counts"],
];
const typePage = () => {
  const source = read("gpui/src/tokens.rs"),
    phone = JSON.parse(read("compose/tokens/sizes.json")).type,
    uses = JSON.parse(read("compose/tokens/docs.json")).sizes;
  const row = (name: string, size: number, height: number, weight: number, use: string) =>
    `<tr><td class="sample" style="font-size:${size}px;line-height:${height}px;font-weight:${weight}">Water the lemon tree</td><td><code class="tk">${name}</code><p>${use}</p></td><td class="hex">${size}</td><td class="hex">${weight}</td></tr>`;
  const wrap = (rows: string[]) =>
    `<div class="wide"><table class="tokens type"><thead><tr><th>Sample</th><th>Token</th><th>Size</th><th>Weight</th></tr></thead><tbody>${rows.join("")}</tbody></table></div>`;
  return [
    h2("Styles"),
    lead("Pick a style by what the text is for, never by its size."),
    only(
      "desktop",
      wrap(
        RUST.map(([name, , height, weight, use]) => {
          const size = +(source.match(new RegExp(`${name}: Pixels = px\\((\\d+)`))?.[1] ?? NaN);
          if (!size) throw new Error(`tokens.rs has no ${name}`);
          return row(name, size, height, weight, `${use}.`);
        }),
      ),
    ),
    only(
      "phone",
      wrap(
        Object.entries<TextStyle>(phone)
          .sort((a, b) => b[1].size - a[1].size || b[1].weight - a[1].weight)
          .map(([name, t]) => row(name, t.size, t.line, t.weight, esc(uses[name] ?? ""))),
      ),
    ),
    h2("Weights"),
    lead("Three weights are enough: 400 for text, 500 for small labels and 600 for titles."),
    `<div class="demo"><div class="stage live weights">${[
      [400, "Normal"],
      [500, "Medium"],
      [600, "Semibold"],
    ]
      .map(([w, t]) => `<div><b style="font-weight:${w}">Aa</b><span>${t}, ${w}</span></div>`)
      .join("")}</div></div>`,
    h2("Do and don't"),
    advice(sections(doc(D, "typography").body)["Do and don't"], doc(D, "typography").images),
  ].join("");
};
const cornersPage = () => {
  const d = doc(D, "surfaces"),
    text = sections(d.body);
  return [
    h2("Corners"),
    lead("The larger the thing, the rounder its corner."),
    sizeTable("radius"),
    h2("Layers"),
    rich(text.Example, d.images),
    h2("Do and don't"),
    advice(text["Do and don't"], d.images),
  ].join("");
};
const iconsPage = () => {
  const all = [...new Bun.Glob("*.svg").scanSync("gpui/assets/codicons".replace(/^/, `${import.meta.dir}/../`))]
    .map((x) => x.replace(".svg", ""))
    .sort();
  return (
    guide(doc(G, "icons")) +
    h2("All icons") +
    lead("Press one to copy its name. Each library may have more of the same set.") +
    `<input class="filter" type="search" placeholder="Find an icon" aria-label="Find an icon"><div class="icons">${all
      .map(
        (name) =>
          `<button type="button" data-name="${name}">${read(`gpui/assets/codicons/${name}.svg`)
            .replace(/<\?xml.*?\?>|width="\d+"|height="\d+"/g, "")
            .replace("<svg", '<svg aria-hidden="true"')}<span>${name}</span></button>`,
      )
      .join("")}</div><p class="none" role="status" hidden>No icon has that name.</p>`
  );
};
const PHONE: Record<string, string> = {
  motion: "Motion",
  accessibility: "Accessibility",
  writing: "Writing",
  layout: "Layout",
};
/** A guide of the desktop library, and what the phone library says about the same. */
const fromLibrary = (file: string) => () => {
  const d = doc(D, file),
    text = phoneText[PHONE[file]];
  if (!text) return guide(d);
  const [rules, ...parts] = text.split(/^### /m),
    name = (x: string) => x.slice(0, x.indexOf("\n")),
    about = (x: string) => x.slice(x.indexOf("\n") + 1);
  return (
    only("desktop", guide(d)) +
    only(
      "phone",
      (rules.trim() && h2("Rules") + rich(rules, "")) + parts.map((x) => h2(name(x)) + rich(about(x), "")).join(""),
    )
  );
};
const theming = () => {
  const d = doc(D, "theming"),
    parts = phoneText.Colour.split(/^### /m).find((x) => x.startsWith("Themes"))!;
  return (
    only("desktop", guide(d)) +
    only(
      "phone",
      h2("Themes") +
        rich(parts.slice(parts.indexOf("\n")), "") +
        rich(phoneText.Accessibility.split("### In code")[1], ""),
    )
  );
};

type Entry = { slug: string; title: string; lead: string; body: () => string };
const e = (slug: string, title: string, lead: string, body: () => string): Entry => ({ slug, title, lead, body });
const LIST: [string, Entry[]][] = [
  [
    "Design",
    [
      e("principles", "Principles", doc(D, "principles").summary, () => guide(doc(D, "principles"))),
      e("hierarchy", "Hierarchy", doc(G, "hierarchy").summary, () => guide(doc(G, "hierarchy"))),
      e("writing", "Writing", doc(D, "writing").summary, fromLibrary("writing")),
      e("accessibility", "Accessibility", doc(D, "accessibility").summary, fromLibrary("accessibility")),
    ],
  ],
  [
    "Tokens",
    [
      e("colour", "Colour", "Seven colours with the same six parts each, so any of them works anywhere.", colourPage),
      e("sizing", "Sizing", "One scale for all space, built on 16.", sizingPage),
      e("typography", "Typography", "One typeface in a few sizes, each for one use.", typePage),
      e("corners", "Corners and layers", doc(D, "surfaces").summary, cornersPage),
      e("motion", "Motion", doc(D, "motion").summary, fromLibrary("motion")),
      e("icons", "Icons", doc(G, "icons").summary, iconsPage),
    ],
  ],
  [
    "Layout",
    [
      e("layout", "Windows and pages", doc(D, "layout").summary, fromLibrary("layout")),
      e("keyboard", "Keyboard and mouse", doc(D, "keyboard").summary, () => guide(doc(D, "keyboard"))),
    ],
  ],
  ["Theming", [e("theming", "Your own colours", doc(D, "theming").summary, theming)]],
];
export const foundationHref = (slug: string) => `/foundations/${slug}/`;
export const foundationGroups = (): Group[] =>
  LIST.map(([title, all]) => ({ title, items: all.map((x) => ({ href: foundationHref(x.slug), title: x.title })) }));
export const foundations = () => LIST.flatMap(([group, all]) => all.map((x) => ({ ...x, group })));
export const foundationPages = (): [string, () => string][] => {
  const groups = foundationGroups(),
    base = { section: "/foundations/", first: FIRST, groups };
  return [
    [
      "/foundations/",
      () =>
        page({
          ...base,
          title: "Foundations",
          lead: "What every window and screen shares, whichever components it uses.",
          href: "/foundations/",
          body: LIST.map(
            ([group, all]) =>
              `${h2(group)}<div class="rows">${all.map((x) => `<a href="${at(foundationHref(x.slug))}"><b>${x.title}</b><span>${line(x.lead)}</span>${ICON.next}</a>`).join("")}</div>`,
          ).join(""),
        }),
    ],
    ...foundations().map(
      (x) =>
        [
          foundationHref(x.slug),
          () =>
            page({
              ...base,
              title: x.title,
              lead: x.lead,
              href: foundationHref(x.slug),
              path: [{ href: "/foundations/", title: "Foundations" }],
              body: x.body(),
            }),
        ] as [string, () => string],
    ),
  ];
};
