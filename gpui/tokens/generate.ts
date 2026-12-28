// Writes src/colours.rs from tokens/colours.json, src/themes/named.rs from tokens/themes.json and tokens/shapes.json too,
// src/shape.rs from tokens/shapes.json, src/sizes.rs from tokens/sizes.json, src/file_names.rs from tokens/files.json, and
// the icons in assets/marks from tokens/icons.json: `bun tokens/generate.ts`.
// With --check it only compares.
import { createHash } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";

type Theme = "dark" | "light";
// `names` are the systematic names, the same in both libraries, each with its use.
type Role = { desktop?: string[]; names?: Record<string, string>; from: string } & Record<Theme, string>;

const root = path.join(import.meta.dir, "..");
const json = readFileSync(path.join(root, "tokens/colours.json"));
const { roles, contrast } = JSON.parse(json.toString("utf8")) as {
  roles: Record<string, Role>;
  // `text` and `on` hold roles or systematic names. `on` is one ("page") or a wash ("own 16% over card", where own is the text's colour).
  contrast: { min: number; text: string[]; on: string[] }[];
};

const all = Object.entries(roles).flatMap(([key, role]) => {
  for (const theme of ["dark", "light"] as const)
    if (!/^#[0-9a-f]{6}([0-9a-f]{2})?$/.test(role[theme]))
      throw new Error(`${key}: ${theme} is no #rrggbb or #rrggbbaa colour in lower case`);
  return [...(role.desktop ?? []), ...Object.keys(role.names ?? {})].map((name) => ({
    name,
    dark: role.dark,
    light: role.light,
  }));
});
const twice = all.find((c, i) => all.findIndex((o) => o.name === c.name) !== i);
if (twice) throw new Error(`two roles write the colour ${twice.name}`);

// What each colour is for, as its documentation.
const words: Record<string, string> = {
  surf_bg: "The window and the page.",
  surf_sidebar: "The list at the side of a window.",
  surf_chrome: "The bars around the page, such as a title bar.",
  surf_panel: "A panel beside the page.",
  surf_overlay: "Menus, dialogs and tooltips.",
  surf_card: "A card of rows or other content.",
  segment_on: "The chosen part of a segmented control.",
  card: "The track of a segmented control, and other quiet fills.",
  card_hover: "A row of a card under the pointer.",
  field: "A text field.",
  list_hover: "A row of a list or a quiet button under the pointer, and what is still loading.",
  list_selected: "The chosen row of a list.",
  list_focus_selected: "The chosen row while the list has the focus.",
  tab_selected: "The open tab, drawn on `surf_chrome`. It can be quieter than `list_selected`.",
  nav_selected: "The open row of a `Sidebar`, on `surf_sidebar`. It can be quieter than `list_selected`.",
  nav_hover: "Another row of a `Sidebar` under the pointer.",
  list_selected_text: "Text and the icon of the chosen row of a `Sidebar`.",
  border: "Lines between rows and parts.",
  border_card: "The edge of a card.",
  border_strong: "The edge of a dialog or menu.",
  control: "A switch that is off.",
  scrim: "Over the window behind a dialog.",
  scroll_thumb: "The handle of a scroll bar.",
  selection: "Behind selected text.",
  fg: "Text.",
  fg_strong: "Titles and other strong text.",
  fg_muted: "Secondary text and quiet icons.",
  accent: "Links and what is on.",
  accent_2: "The line that marks a chosen tab.",
  focus: "The ring around what has the focus.",
  primary: "The filled button of the main action.",
  on_primary: "Text on `primary`.",
  knob: "The knob of a switch that is on, and of a slider.",
  accent_soft: "A soft fill with the accent in it.",
  ok: "It worked, or is done.",
  modified: "It was changed.",
  warn: "It needs a look, or waits.",
  err: "It failed, or deletes something.",
  err_fill: "The filled button that deletes.",
  on_err_fill: "Text on `err_fill`.",
  hue_violet: "Violet, to tell kinds apart.",
  hue_amber: "Amber, to tell kinds apart.",
  hue_teal: "Teal, to tell kinds apart.",
  hue_blue: "Blue, to tell kinds apart.",
  hue_magenta: "Magenta, to tell kinds apart.",
  hue_green: "Green, to tell kinds apart.",
  hue_sky: "Sky, to tell kinds apart.",
  hue_orange: "Orange, to tell kinds apart.",
  syn_keyword: "Keywords in code.",
  syn_string: "Strings in code.",
  syn_number: "Numbers in code.",
  syn_type: "Types in code.",
  syn_property: "Properties in code.",
  syn_definition: "Definitions and labels in code.",
  ansi0: "Terminal black.",
  ansi1: "Terminal red.",
  ansi2: "Terminal green.",
  ansi3: "Terminal yellow.",
  ansi4: "Terminal blue.",
  ansi5: "Terminal magenta.",
  ansi6: "Terminal cyan.",
  ansi7: "Terminal white.",
  ansi8: "Terminal bright black.",
  ansi9: "Terminal bright red.",
  ansi10: "Terminal bright green.",
  ansi11: "Terminal bright yellow.",
  ansi12: "Terminal bright blue.",
  ansi13: "Terminal bright magenta.",
  ansi14: "Terminal bright cyan.",
  ansi15: "Terminal bright white.",
  gain: "A value that went up.",
  loss: "A value that went down.",
  chart_grid: "The lines behind a chart.",
  chart1: "The first line of a chart.",
  chart2: "The second line of a chart.",
  chart3: "The third line of a chart.",
  chart4: "The fourth line of a chart.",
  chart5: "The fifth line of a chart.",
  chart6: "The sixth line of a chart.",
  heat_loss3: "A large loss in a heat map.",
  heat_loss2: "A middling loss in a heat map.",
  heat_loss1: "A small loss in a heat map.",
  heat0: "No change in a heat map.",
  heat_gain1: "A small gain in a heat map.",
  heat_gain2: "A middling gain in a heat map.",
  heat_gain3: "A large gain in a heat map.",
  heat_text: "Text on the heat colours.",
};

for (const role of Object.values(roles))
  for (const [name, use] of Object.entries(role.names ?? {})) words[name] = use.replace(/\[(\w+)\]/g, "`$1`");

for (const c of all) if (!words[c.name]) throw new Error(`no words for the colour ${c.name}`);

const systematic = new Set(Object.values(roles).flatMap((role) => Object.keys(role.names ?? {})));
const names = (role: string) => {
  if (systematic.has(role)) return [role];
  if (!roles[role]) throw new Error(`no colour role "${role}"`);
  return roles[role].desktop ?? [];
};

// A text role is measured by its first name (the focus ring shares the accent's role), a surface by all of its names.
const pairs = contrast.flatMap(({ min, text, on }) =>
  text.flatMap((role) =>
    names(role)
      .slice(0, 1)
      .flatMap((name) =>
        on.flatMap((surface) => {
          const m = /^(\w+)(?: (\d+)% over (\w+))?$/.exec(surface);
          if (!m) throw new Error(`cannot read the surface "${surface}"`);
          const [, top, percent = "100", base = top] = m;
          return names(top === "own" ? role : top).flatMap((t) =>
            (base === top ? [t] : names(base)).map(
              (b) =>
                `    Pair { min: ${Number.isInteger(min) ? min.toFixed(1) : min}, text: "${name}", top: "${t}", percent: ${percent}, base: "${b}" },\n`,
            ),
          );
        }),
      ),
  ),
);

const value = (hex: string) => `${hex.length === 9 ? "rgba" : "rgb"}(0x${hex.slice(1)}).into()`;
const theme = (t: Theme) => `/// The ${t} colours. Change some with \`Colors { accent: x, ..${t}() }\`.
pub fn ${t}() -> Colors {
    Colors {
${all.map((c) => `        ${c.name}: ${value(c[t])},\n`).join("")}    }
}
`;

const text = `// Generated by \`bun tokens/generate.ts\` from tokens/colours.json. Do not edit.
// sha256 ${createHash("sha256").update(json).digest("hex")}
use gpui_kit::{Hsla, ${all.some((c) => c.dark.length > 7 || c.light.length > 7) ? "rgb, rgba" : "rgb"}};

use crate::contrast::Pair;

/// Every colour of a theme. Start from \`dark()\` or \`light()\` and replace the ones your app wants different:
/// \`Colors { accent: x, ..dark() }\`. Colours are added in minor versions, so do not name every one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
${all.map((c) => `    /// ${words[c.name]}\n    pub ${c.name}: Hsla,\n`).join("")}}

${theme("dark")}
${theme("light")}
impl Colors {
    pub(crate) fn named(&self, name: &str) -> Hsla {
        match name {
${all.map((c) => `            "${c.name}" => self.${c.name},\n`).join("")}            _ => unreachable!("no colour {name}"),
        }
    }
}

#[rustfmt::skip]
pub(crate) const PAIRS: &[Pair] = &[
${pairs.join("")}];
`;

type Shade = string | Record<Theme, string>;
type Named = {
  id: string;
  name: string;
  use: string;
  shades?: Record<string, Shade>;
  roles?: Record<string, Record<Theme, string>>;
};
const themesJson = readFileSync(path.join(root, "tokens/themes.json"));
const { keep, themes } = JSON.parse(themesJson.toString("utf8")) as { keep: string[]; themes: Named[] };

// `from` is "grey 950 / white", for dark and light, or one shade for both.
const shade = (role: Role, t: Theme) => {
  const [dark, light = dark] = role.from.split(" / ");
  return t === "dark" ? dark : light;
};
const shades = new Set(Object.values(roles).flatMap((role) => [shade(role, "dark"), shade(role, "light")]));
for (const { id, ...named } of themes) {
  const known = [
    ...Object.keys(named.shades ?? {}).map((s) => shades.has(s)),
    ...Object.keys(named.roles ?? {}).map((r) => r in roles),
  ];
  if (known.includes(false)) throw new Error(`the theme ${id} has a shade or role that colours.json lacks`);
}
for (const role of keep) if (!roles[role]) throw new Error(`no colour role "${role}"`);

// The colours of a theme that are not those of Violet.
const changed = (named: Named, t: Theme) =>
  Object.entries(roles).flatMap(([key, role]) => {
    const other = keep.includes(key) ? undefined : named.shades?.[shade(role, t)];
    const hex = named.roles?.[key]?.[t] ?? (typeof other === "object" ? other[t] : other) ?? role[t];
    if (!/^#[0-9a-f]{6}([0-9a-f]{2})?$/.test(hex)) throw new Error(`${named.id}, ${key}: ${hex} is no colour`);
    if (hex === role[t]) return [];
    return [...(role.desktop ?? []), ...Object.keys(role.names ?? {})].map(
      (name) => `        ${name}: ${value(hex)},\n`,
    );
  });
const palette = (named: Named, t: Theme) => `
fn ${named.id}_${t}() -> Colors {
    Colors {
${changed(named, t).join("")}        ..${t}()
    }
}
`;
const others = themes.filter((t) => t.shades || t.roles);

type Raw = string | number | boolean | null;
type Kind = "size" | "flag" | "part" | "ink" | "weight" | "icon";
type Part = { use: string; values: Record<string, { use: string; default: Raw; type?: string }> };
type Choice = { use: string; values: Record<string, string> };
const shapesJson = readFileSync(path.join(root, "tokens/shapes.json"));
const { choices, parts, ...shapes } = JSON.parse(shapesJson.toString("utf8")) as {
  choices: Record<string, Choice>;
  parts: Record<string, Part>;
  themes: Record<string, Record<string, Record<string, Raw>>>;
};
const camel = (name: string) => name.replace(/(?:^|_)(\w)/g, (_, letter: string) => letter.toUpperCase());
const float = (n: number) => (Number.isInteger(n) ? `${n.toFixed(0)}.` : String(n));
const kinds: Record<Kind, string> = {
  size: "Pixels",
  flag: "bool",
  part: "f32",
  ink: "Ink",
  weight: "Option<FontWeight>",
  icon: "&'static str",
};
const kindOf = (part: string, name: string) => {
  const own = parts[part]?.values[name];
  if (!own) throw new Error(`no part or value "${part}.${name}" in shapes.json`);
  const kind = own.type ?? (typeof own.default === "boolean" ? "flag" : "size");
  if (!(kind in kinds) && !(kind in choices)) throw new Error(`${part}.${name}: no type "${kind}"`);
  return kind;
};
// The fields of a struct as rustfmt writes them: a single one stays on the line.
const fields = (lines: string[], tab: string) =>
  lines.length === 1 ? ` { ${lines[0]} }` : ` {\n${lines.map((l) => `${tab}    ${l},\n`).join("")}${tab}}`;
// A value of shapes.json in Rust.
const written = (part: string, name: string, raw: Raw): string => {
  const kind = kindOf(part, name);
  const wrong = new Error(`${part}.${name}: ${raw} is no ${kind}`);
  if (kind === "flag") {
    if (typeof raw !== "boolean") throw wrong;
    return String(raw);
  }
  if (kind === "weight") {
    if (raw !== null && typeof raw !== "string") throw wrong;
    return raw === null ? "None" : `Some(FontWeight::${raw.toUpperCase()})`;
  }
  if (kind === "size" || kind === "part") {
    if (typeof raw === "string") return `tokens::${raw.toUpperCase()}`;
    if (typeof raw !== "number") throw wrong;
    return kind === "size" ? `px(${float(raw)})` : float(raw);
  }
  if (typeof raw !== "string") throw wrong;
  if (kind === "icon") return `"${raw}"`;
  if (kind !== "ink") {
    if (!(raw in choices[kind].values)) throw wrong;
    return `${kind}::${raw}`;
  }
  if (raw === "none") return "|_| transparent_black()";
  const [, color, percent] = /^(\w+)(?: (\d+)%)?$/.exec(raw) ?? [];
  if (!all.some((c) => c.name === color)) throw wrong;
  return `|c| c.${color}${percent ? `.opacity(${Number(percent) / 100})` : ""}`;
};
const shape = `// Generated by \`bun tokens/generate.ts\` from tokens/shapes.json. Do not edit.
// sha256 ${createHash("sha256").update(shapesJson).digest("hex")}
//! The shapes of the parts: their sizes, their type and which colour each takes. A theme has them beside its colours.
use gpui_kit::{FontWeight, Hsla, Pixels, px, transparent_black};

use crate::colours::Colors;
use crate::tokens;

/// Which colour a part takes of those in use, such as \`|c| c.border\`.
pub type Ink = fn(&Colors) -> Hsla;
${Object.entries(choices)
  .map(
    ([name, { use, values }]) => `
/// ${use}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ${name} {
${Object.entries(values)
  .map(([value, use]) => `    /// ${use}\n    ${value},\n`)
  .join("")}}
`,
  )
  .join("")}
/// The shapes of all parts, for [\`Theme::set_shape\`](crate::Theme::set_shape). Start from the default and replace what your
/// app wants different. Values are added in minor versions, so do not name every one.
///
/// \`\`\`
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(cx: &mut App) {
/// let mut shape = Shape::default();
/// shape.group_header.height = px(36.);
/// shape.group_header.text = |c| c.fg_muted;
/// Theme::set_shape(shape, cx);
/// # }
/// \`\`\`
#[derive(Clone, Copy, Debug, Default)]
pub struct Shape {
${Object.entries(parts)
  .map(([part, { use }]) => `    /// ${use}\n    pub ${part}: ${camel(part)}Shape,\n`)
  .join("")}}
${Object.entries(parts)
  .map(
    ([part, { use, values }]) => `
/// The shape of ${use[0].toLowerCase()}${use.slice(1)}
#[derive(Clone, Copy, Debug)]
pub struct ${camel(part)}Shape {
${Object.entries(values)
  .map(([name, { use }]) => {
    const kind = kindOf(part, name);
    return `    /// ${use}\n    pub ${name}: ${kinds[kind as Kind] ?? kind},\n`;
  })
  .join("")}}

impl Default for ${camel(part)}Shape {
    fn default() -> Self {
        Self${fields(
          Object.entries(values).map(([name, own]) => `${name}: ${written(part, name, own.default)}`),
          "        ",
        )}
    }
}
`,
  )
  .join("")}`;
for (const id of Object.keys(shapes.themes))
  if (!themes.some((t) => t.id === id)) throw new Error(`shapes.json has no theme "${id}" to change`);
const shaped = Object.entries(shapes.themes).map(
  ([id, own]) => `
fn ${id}_shape() -> Shape {
    let shape = Shape::default();
    Shape {
${Object.entries(own)
  .map(([part, values]) => {
    const lines = Object.entries(values).map(([name, raw]) => `${name}: ${written(part, name, raw)}`);
    // The rest has no comma, so it goes in after.
    const all = lines.length === Object.keys(parts[part].values).length;
    const own = fields(all ? lines : [...lines, `..shape.${part}`], "        ");
    return `        ${part}: ${camel(part)}Shape${own.replace(`..shape.${part},`, `..shape.${part}`)},\n`;
  })
  .join("")}${Object.keys(own).length < Object.keys(parts).length ? "        ..shape\n" : ""}    }
}
`,
);
const constant = ({ id, name, use, ...own }: Named) => `/// ${use}
pub const ${id.toUpperCase()}: NamedTheme = NamedTheme {
    id: "${id}",
    name: "${name}",
    dark${own.shades ? `: ${id}_dark` : ""},
    light${own.shades ? `: ${id}_light` : ""},
    shape: ${id in shapes.themes ? `${id}_shape` : "Shape::default"},
};
`;
const named = `// Generated by \`bun tokens/generate.ts\` from tokens/colours.json, tokens/themes.json and tokens/shapes.json. Do not edit.
// sha256 ${createHash("sha256").update(json).update(themesJson).update(shapesJson).digest("hex")}
use gpui_kit::{FontWeight, px, rgb, rgba, transparent_black};

use super::NamedTheme;
use crate::colours::{Colors, dark, light};
use crate::shape::*;
use crate::tokens;

/// Every theme, in the order a list shows them. The first is the one of an app that picks none.
pub const ALL: [NamedTheme; ${themes.length}] = [${themes.map((t) => t.id.toUpperCase()).join(", ")}];

${themes.map(constant).join("\n")}${others.map((t) => palette(t, "dark") + palette(t, "light")).join("")}${shaped.join("")}`;

const sizesJson = readFileSync(path.join(root, "tokens/sizes.json"));
const { note, ...groups } = JSON.parse(sizesJson.toString("utf8")) as { note: string } & Record<
  string,
  Record<string, { desktop: number; use: string }>
>;
const sizes = `// Generated by \`bun tokens/generate.ts\` from tokens/sizes.json. Do not edit.
// sha256 ${createHash("sha256").update(sizesJson).digest("hex")}
use gpui_kit::{Pixels, px};

${Object.values(groups)
  .map((group) =>
    Object.entries(group)
      .map(([name, { desktop, use }]) => `/// ${use}\npub const ${name.toUpperCase()}: Pixels = px(${desktop}.);\n`)
      .join(""),
  )
  .join("\n")}`;

// Which icon a file has by its name, and which colour a folder.
type Rule = { [part in "named" | "is" | "starts" | "ends" | "has"]?: string[] };
type Look = { glyph?: string; icon?: string; colour: string };
const filesJson = readFileSync(path.join(root, "tokens/files.json"));
const files = JSON.parse(filesJson.toString("utf8")) as {
  colours: Record<string, string>;
  files: (Rule & Look)[];
  file: Look;
  folders: (Rule & Look)[];
  folder: Look;
};
const paint = ({ colour }: Look) => {
  if (!/^#[0-9a-f]{6}$/.test(files.colours[colour] ?? "")) throw new Error(`files.json has no colour "${colour}"`);
  return `0x${files.colours[colour].slice(1)}`;
};
const look = (own: Look) => {
  const [kind, folder, name] = own.glyph ? ["Glyph", "fileicons", own.glyph] : ["Icon", "codicons", own.icon];
  if (!existsSync(path.join(root, `assets/${folder}/${name}.svg`))) throw new Error(`no icon ${folder}/${name}`);
  return `Kind::${kind}("${name}", ${paint(own)})`;
};
const rule = (own: Rule & Look, gives: string) => {
  const lists = (["named", "is", "starts", "ends", "has"] as const).map(
    (p) => `${p}: &${JSON.stringify(own[p] ?? [])}`,
  );
  return `    Rule { ${lists.join(", ").replaceAll('","', '", "')}, gives: ${gives} },\n`;
};
const fileNames = `// Generated by \`bun tokens/generate.ts\` from tokens/files.json. Do not edit.
// sha256 ${createHash("sha256").update(filesJson).digest("hex")}
use crate::file_icon::{Kind, Rule};

#[rustfmt::skip]
pub(crate) const FILES: &[Rule<Kind>] = &[
${files.files.map((f) => rule(f, look(f))).join("")}];

// A file that no rule fits.
pub(crate) const FILE: Kind = ${look(files.file)};

#[rustfmt::skip]
pub(crate) const FOLDERS: &[Rule<u32>] = &[
${files.folders.map((f) => rule(f, paint(f))).join("")}];

// A folder that no rule fits.
pub(crate) const FOLDER: u32 = ${paint(files.folder)};
`;

// Our own icons, as files with the size of a codicon.
const icons = JSON.parse(readFileSync(path.join(root, "tokens/icons.json"), "utf8")).icons as Record<
  string,
  { d?: string; solid?: string; thin?: boolean }
>;
const drawings = Object.entries(icons).map(([name, { d, solid, thin }]) => {
  const line = `fill="none" stroke="currentColor" stroke-width="${thin ? 1.5 : 2.25}" stroke-linecap="round" stroke-linejoin="round"`;
  const parts =
    (d ? `<path d="${d}" ${line}/>` : "") +
    (solid ? `<path d="${solid}" fill="currentColor" fill-rule="evenodd"/>` : "");
  return [
    `assets/marks/${name}.svg`,
    `<svg width="16" height="16" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg">${parts}</svg>\n`,
  ];
});

for (const [file, content] of [
  ["src/colours.rs", text],
  ["src/themes/named.rs", named],
  ["src/shape.rs", shape],
  ["src/sizes.rs", sizes],
  ["src/file_names.rs", fileNames],
  ...drawings,
]) {
  const target = path.join(root, file);
  if (!process.argv.includes("--check")) writeFileSync(target, content);
  else if (!existsSync(target) || readFileSync(target, "utf8") !== content) {
    console.error(`${file} is not what the files in tokens give: run bun tokens/generate.ts`);
    process.exitCode = 1;
  }
}
console.log(`colours: ${all.length}`);
