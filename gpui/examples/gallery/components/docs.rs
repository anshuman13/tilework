//! The files of `docs/foundations`, `docs/components` and `docs/patterns`: reading them, and filling in what comes from
//! the code. A comment in a page says what stands between it and the next `<!-- end -->`:
//!
//! - `<!-- code: kinds -->`: the lines of the page's sample file between `// docs: kinds` and `// docs: end`.
//! - `<!-- api -->`: what the component's names do, from their documentation: a heading and a table for each type, and
//!   one table for the functions.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::{SAMPLES, Sample};
use crate::{foundations, patterns};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const END: &str = "<!-- end -->";
const OVERVIEW: &str = "Overview";
const GUIDELINES: &str = "Guidelines";
const API: &str = "API";

type Pages = &'static [(&'static str, &'static [Sample])];

/// The folders under `docs` with their pages.
const KINDS: [(&str, Pages); 3] = [
    ("foundations", foundations::SAMPLES),
    ("components", SAMPLES),
    ("patterns", patterns::SAMPLES),
];

/// A file in one of those folders.
#[derive(Clone)]
pub struct Page {
    /// The folder it is in.
    pub kind: &'static str,
    pub slug: &'static str,
    pub samples: &'static [Sample],
    pub title: String,
    pub group: String,
    pub summary: String,
    pub names: Vec<String>,
    /// What other design systems call it.
    pub also: Vec<String>,
    /// The slugs of the pages to read next.
    #[cfg(test)]
    pub related: Vec<String>,
    text: String,
    /// What the page says, to draw it in the gallery.
    pub tabs: Rc<[Tab]>,
}

/// The parts of a page that show together.
pub struct Tab {
    pub name: String,
    pub parts: Vec<Part>,
}

/// A part of a page.
pub enum Part {
    Heading(String),
    Text(String),
    /// Lines that each stand alone.
    List(Vec<String>),
    /// Lines that say what to do or not to do.
    Advice(Vec<(bool, String)>),
    /// The sample of this name, and its code.
    Sample(String, Option<String>),
    /// Code without a picture.
    Code(String),
    /// Names, and what they do.
    Api(Vec<(String, String)>),
}

// The parts of the text under the front matter.
fn parts(slug: &str, text: &str) -> Vec<Part> {
    let body = text.splitn(3, "---\n").nth(2).unwrap_or_default();
    let mut out: Vec<Part> = vec![];
    let mut lines = body.lines().peekable();
    let picture = |line: &str| {
        let name = line.strip_prefix("![")?.rsplit_once("](images/")?.1;
        let name = name.strip_prefix(slug)?.strip_prefix('-')?;
        Some(name.strip_suffix("-light.png)")?.to_owned())
    };
    while let Some(line) = lines.next() {
        let fold = ["<details>", "<summary>", "</details>"];
        if line.trim().is_empty() || fold.iter().any(|tag| line.starts_with(tag)) {
        } else if let Some(title) = line.strip_prefix("## ") {
            out.push(Part::Heading(title.to_owned()));
        } else if let Some(name) = picture(line) {
            out.push(Part::Sample(name, None));
        } else if line.starts_with("<!-- ") {
            let inside = lines.by_ref().take_while(|l| *l != END);
            if line.contains("code: ") {
                let code: Vec<_> = inside.filter(|l| !l.starts_with("```")).collect();
                let code = code.join("\n");
                // A line may stand between a picture and its code.
                let own = out
                    .iter_mut()
                    .rev()
                    .find(|p| !matches!(p, Part::Text(_) | Part::List(_)));
                match own {
                    Some(Part::Sample(_, own @ None)) => *own = Some(code),
                    _ => out.push(Part::Code(code)),
                }
            } else {
                let row = |l: &str| {
                    let (name, does) = l.strip_prefix("| `")?.split_once("` | ")?;
                    Some((name.to_owned(), does.trim_end_matches(" |").replace("\\|", "|")))
                };
                for line in inside {
                    match (row(line), out.last_mut()) {
                        (Some(row), Some(Part::Api(rows))) => rows.push(row),
                        (Some(row), _) => out.push(Part::Api(vec![row])),
                        // The name of a type, and what it is.
                        _ if !line.is_empty() && !line.starts_with('|') => out.push(Part::Text(line.to_owned())),
                        _ => {}
                    }
                }
            }
        } else {
            // The lines up to the next empty one.
            let mut text = line.to_owned();
            while let Some(more) = lines.next_if(|l| !l.trim().is_empty()) {
                text = text + "\n" + more;
            }
            let text = format!("\n{text}");
            let Some(list) = text.strip_prefix("\n- ") else {
                out.push(Part::Text(text.trim_start().to_owned()));
                continue;
            };
            let list: Vec<_> = list.split("\n- ").map(|l| l.replace("\n  ", " ")).collect();
            let good = |l: &String| {
                let good = l.starts_with("Do ");
                (good || l.starts_with("Don't ")).then_some(good)
            };
            let marks: Option<Vec<_>> = list.iter().map(good).collect();
            out.push(match marks {
                Some(marks) => Part::Advice(marks.into_iter().zip(list).collect()),
                None => Part::List(list),
            });
        }
    }
    out
}

// The tab a heading of a page belongs to.
fn tab_of<'a>(kind: &str, heading: &'a str) -> &'a str {
    match (kind, heading) {
        // Every token of a foundation, such as "All colours".
        ("foundations", h) if h.starts_with("All ") => h,
        ("foundations", _) => OVERVIEW,
        (_, "When to use" | "When not to use" | "Do and don't" | "Keyboard" | "Accessibility") => GUIDELINES,
        (_, API) => API,
        _ => OVERVIEW,
    }
}

// The parts in their tabs, of which Overview is the first.
fn tabs(kind: &str, parts: Vec<Part>) -> Vec<Tab> {
    let mut out: Vec<Tab> = [OVERVIEW, GUIDELINES]
        .map(|name| Tab {
            name: name.to_owned(),
            parts: vec![],
        })
        .into();
    let mut at = 0;
    for part in parts {
        if let Part::Heading(title) = &part {
            let name = tab_of(kind, title);
            at = out.iter().position(|t| t.name == name).unwrap_or_else(|| {
                out.push(Tab {
                    name: name.to_owned(),
                    parts: vec![],
                });
                out.len() - 1
            });
            // The tab says it already.
            if title == name {
                continue;
            }
        }
        out[at].parts.push(part);
    }
    // The example needs no heading over it, and comes first.
    let parts = &mut out[0].parts;
    let example = |p: &Part| matches!(p, Part::Heading(h) if h == "Example" || h == "How it works");
    if let Some(from) = parts.iter().position(example) {
        let head = |p: &Part| matches!(p, Part::Heading(_));
        let end = parts[from + 1..]
            .iter()
            .position(head)
            .map_or(parts.len(), |n| from + 1 + n);
        parts[..end].rotate_right(end - from);
        parts.remove(0);
    }
    out.retain(|t| !t.parts.is_empty());
    out
}

fn file(kind: &str, slug: &str) -> PathBuf {
    Path::new(ROOT).join(format!("docs/{kind}/{slug}.md"))
}

impl Page {
    /// All pages, in their order.
    pub fn all() -> Vec<Self> {
        let of = |(kind, pages): (&'static str, Pages)| {
            pages.iter().map(move |(slug, samples)| Self::read(kind, slug, samples))
        };
        KINDS.into_iter().flat_map(of).collect()
    }

    fn read(kind: &'static str, slug: &'static str, samples: &'static [Sample]) -> Self {
        let text = fs::read_to_string(file(kind, slug)).unwrap_or_else(|e| panic!("{slug}.md: {e}"));
        let head = text
            .strip_prefix("---\n")
            .and_then(|t| t.split_once("\n---\n"))
            .unwrap_or_else(|| panic!("{slug}.md has no front matter"))
            .0;
        let head: BTreeMap<_, _> = head.lines().filter_map(|l| l.split_once(": ")).collect();
        let field = |name| *head.get(name).unwrap_or_else(|| panic!("{slug}.md has no {name}"));
        let list = |name| {
            // Only a component has names of its own.
            let inside = if name == "names" && kind != "components" {
                "[]"
            } else {
                field(name)
            };
            inside
                .trim_matches(['[', ']'])
                .split(", ")
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        };
        assert!(!field("since").is_empty(), "{slug}.md");
        Self {
            kind,
            slug,
            samples,
            title: field("title").to_owned(),
            group: field("group").to_owned(),
            summary: field("summary").to_owned(),
            names: list("names"),
            also: list("also"),
            #[cfg(test)]
            related: list("related"),
            tabs: tabs(kind, parts(slug, &text)).into(),
            text: text.clone(),
        }
    }

    // How well the page fits `words`, which are in lower case. Less is better.
    fn fit(&self, words: &str) -> Option<u8> {
        let title = self.title.to_lowercase();
        let names = || self.names.iter().chain(&self.also).map(|n| n.to_lowercase());
        // `pill` is the whole name of `kit::pill` too.
        let whole = |n: String| n == words || n.rsplit("::").next() == Some(words);
        if title == words {
            Some(0)
        } else if title.contains(words) {
            Some(1)
        } else if names().any(whole) {
            Some(2)
        } else {
            names().any(|n| n.contains(words)).then_some(3)
        }
    }

    // The file with its code and API as they are now.
    fn filled(&self) -> String {
        let mut out = String::new();
        let mut rest = self.text.as_str();
        while let Some(at) = rest.find("<!-- ") {
            let (before, from) = rest.split_at(at);
            let (marker, after) = from.split_once('\n').expect("a line after a marker");
            let name = marker.trim_start_matches("<!-- ").trim_end_matches(" -->");
            let block = match name.split_once(": ") {
                Some(("code", name)) => format!("```rust\n{}```", code(self.kind, self.slug, name)),
                None if name == "api" => api(&self.names),
                _ => panic!("{}.md: no block is called {name}", self.slug),
            };
            let (_, after) = after
                .split_once(END)
                .unwrap_or_else(|| panic!("{}.md: {name} has no end", self.slug));
            write!(out, "{before}{marker}\n{block}\n{END}").unwrap();
            rest = after;
        }
        out + rest
    }
}

// The part `name` of a sample file, without the spaces before all its lines.
fn code(kind: &str, slug: &str, name: &str) -> String {
    let path = format!("{ROOT}/examples/gallery/{kind}/{}.rs", slug.replace('-', "_"));
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let start = format!("// docs: {name}");
    let lines: Vec<_> = text
        .lines()
        .skip_while(|l| l.trim() != start)
        .skip(1)
        .take_while(|l| l.trim() != "// docs: end")
        .collect();
    assert!(!lines.is_empty(), "{path} has no part {name}");
    let indent = |l: &&str| l.len() - l.trim_start().len();
    let least = lines.iter().filter(|l| !l.is_empty()).map(indent).min().unwrap_or(0);
    lines
        .iter()
        .map(|l| format!("{}\n", l.get(least..).unwrap_or("")))
        .collect()
}

// The files of `src` that can hold what is called `path`.
fn sources() -> Vec<String> {
    fn files(dir: &Path) -> Vec<PathBuf> {
        let mut found: Vec<_> = fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).collect();
        found.sort();
        found
            .into_iter()
            .flat_map(|p| if p.is_dir() { files(&p) } else { vec![p] })
            .collect()
    }
    let src = Path::new(ROOT).join("src");
    let shown = |f: PathBuf| {
        let text = fs::read_to_string(&f).unwrap();
        // The module, for a function of the same name in two of them.
        let module = f.strip_prefix(&src).unwrap().with_extension("");
        format!("//@ {}\n{text}", module.iter().next().unwrap().display())
    };
    files(&src).into_iter().map(shown).collect()
}

// The first paragraph of the documentation over line `i`, without the addresses of its links.
fn said(lines: &[&str], i: usize) -> String {
    let above = lines[..i].iter().rev();
    let mut doc: Vec<_> = above
        .take_while(|l| {
            let l = l.trim();
            l.starts_with("///") || l.starts_with("#[")
        })
        .filter_map(|l| l.trim().strip_prefix("///"))
        .map(str::trim)
        .collect();
    doc.reverse();
    let text = doc
        .into_iter()
        .take_while(|l| !l.is_empty() && !l.starts_with("```"))
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = String::new();
    let mut rest = text.as_str();
    while let Some(at) = rest.find("](") {
        out.push_str(&rest[..at + 1]);
        rest = rest[at..].split_once(')').expect("the end of a link").1;
    }
    out.push_str(rest);
    out.replace("[`", "`").replace("`]", "`").replace('|', "\\|")
}

// `fn name<T>(self, a: A, b: impl Fn(&B, &C)) -> D` that starts at line `i`, as "name(a, b)", and whether it has a self.
fn call(lines: &[&str], i: usize) -> (String, bool) {
    let text = lines[i..].iter().map(|l| l.trim()).collect::<Vec<_>>().join(" ");
    let text = text.split_once("fn ").unwrap().1;
    let name: String = text.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
    let mut rest = &text[name.len()..];
    if rest.starts_with('<') {
        let mut depth = 0;
        let end = rest.char_indices().position(|(at, c)| {
            depth += match c {
                '<' => 1,
                // Not the arrow of a closure.
                '>' if !rest[..at].ends_with('-') => -1,
                _ => 0,
            };
            depth == 0
        });
        rest = &rest[end.unwrap() + 1..];
    }
    let (mut depth, mut args, mut from) = (0, vec![], 1);
    for (at, c) in rest.char_indices() {
        match c {
            '(' | '[' | '<' => depth += 1,
            '>' if rest[..at].ends_with(['-', '=']) => {}
            ')' | ']' | '>' => depth -= 1,
            _ => {}
        }
        if (c == ',' && depth == 1) || depth == 0 {
            args.push(rest[from..at].trim());
            from = at + 1;
        }
        if depth == 0 {
            break;
        }
    }
    let of_self = |a: &&str| matches!(*a, "self" | "mut self" | "&self" | "&mut self");
    let has_self = args.first().is_some_and(of_self);
    let names: Vec<_> = args
        .into_iter()
        .filter(|a| !of_self(a))
        .filter_map(|a| a.split_once(':'))
        .map(|(name, _)| name.trim_start_matches("mut "))
        .collect();
    (format!("{name}({})", names.join(", ")), has_self)
}

// The type in `Field::text`, which names one function of it.
fn maker(name: &str) -> Option<&str> {
    let (of, _) = name.rsplit_once("::")?;
    let own = of.rsplit("::").next()?;
    own.starts_with(char::is_uppercase).then_some(of)
}

// What only some ways to make a type use: the type, its function, and the names of which a page has one.
const ONLY: [(&str, &str, &[&str]); 5] = [
    (
        "Field",
        ".placeholder(",
        &["Field::select", "Field::combobox", "Field::date"],
    ),
    ("Field", ".prefix(", &["Field::text", "Field::number"]),
    ("Field", ".suffix(", &["Field::text", "Field::number"]),
    ("Choice", ".help(", &["Choices::radio"]),
    ("Choice", ".count(", &["Choices::tabs"]),
];

fn api(names: &[String]) -> String {
    let sources = sources();
    let has = |name: &&str| names.iter().any(|n| n == name);
    let mut types: Vec<(&str, String)> = vec![];
    let mut functions = vec![];
    for name in names {
        let of = maker(name).unwrap_or(name);
        if types.iter().any(|(path, _)| *path == of) {
            continue;
        }
        let mut found = rows(of, &sources);
        assert!(!found.is_empty(), "nothing public is called {name}");
        for (what, does) in &found {
            assert!(!does.is_empty(), "{what} has no documentation");
        }
        if found[0].0 != of {
            functions.append(&mut found);
            continue;
        }
        let about = found.remove(0).1.replace("\\|", "|");
        // One way to make a type that makes several things: that function, and what all of them have.
        let made = names.iter().filter(|n| maker(n) == Some(of));
        let made: Vec<_> = made.map(|n| format!("{n}(")).collect();
        let place = |what: &str| made.iter().position(|m| what.starts_with(m)).unwrap_or(made.len());
        found.retain(|(what, _)| made.is_empty() || what.starts_with('.') || place(what) < made.len());
        found.retain(|(what, _)| {
            let only = ONLY
                .iter()
                .find(|(path, does, _)| *path == of && what.starts_with(does));
            only.is_none_or(|(.., makers)| makers.iter().any(&has))
        });
        found.sort_by_key(|(what, _)| place(what));
        types.push((of, format!("{about}\n\n{}", api_table(&found))));
    }
    if !functions.is_empty() {
        // First on a page that is about them.
        let at = if maker(&names[0]).is_none() && types.first().is_none_or(|(of, _)| *of != names[0]) {
            0
        } else {
            types.len()
        };
        types.insert(at, ("Functions", api_table(&functions)));
    }
    if let [("Functions", table)] = &types[..] {
        return table.trim_end().to_owned();
    }
    let parts: Vec<_> = types
        .iter()
        .map(|(name, text)| format!("### {name}\n\n{}", text.trim_end()))
        .collect();
    parts.join("\n\n")
}

// Nothing without rows, for a type that has only a name.
fn api_table(rows: &[(String, String)]) -> String {
    if rows.is_empty() {
        return String::new();
    }
    let mut out = String::from("| Name | What it does |\n| --- | --- |\n");
    for (what, does) in rows {
        writeln!(out, "| `{what}` | {does} |").unwrap();
    }
    out
}

// What `path` offers: itself, and the functions or cases of a type.
fn rows(path: &str, sources: &[String]) -> Vec<(String, String)> {
    let (module, name) = path.rsplit_once("::").unwrap_or(("", path));
    let named = |l: &str, kind: &str| {
        l.strip_prefix("pub ")
            .and_then(|l| l.trim_start_matches("const ").strip_prefix(kind))
            .and_then(|l| l.strip_prefix(name))
            .is_some_and(|l| !l.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    };
    let has = |s: &&String| {
        s.lines()
            .any(|l| ["fn ", "struct ", "enum ", "trait "].iter().any(|k| named(l, k)))
    };
    let mut found: Vec<_> = sources.iter().filter(has).collect();
    if let Some(own) = found.iter().find(|s| s.starts_with(&format!("//@ {module}\n"))) {
        found = vec![*own];
    }
    let Some(source) = found.first() else { return vec![] };
    let lines: Vec<_> = source.lines().collect();
    if let Some(i) = lines.iter().position(|l| named(l, "fn ")) {
        let call = call(&lines, i).0;
        let call = if module.is_empty() {
            call
        } else {
            format!("{module}::{call}")
        };
        return vec![(call, said(&lines, i))];
    }
    let i = lines
        .iter()
        .position(|l| ["struct ", "enum ", "trait "].iter().any(|k| named(l, k)))
        .unwrap();
    let mut rows = vec![(path.to_owned(), said(&lines, i))];
    let body = |from: usize| {
        let end = lines[from..].iter().position(|l| *l == "}").map_or(from, |n| from + n);
        from + 1..end
    };
    if named(lines[i], "enum ") {
        for at in body(i) {
            let line = lines[at].trim();
            if line.starts_with(char::is_uppercase) {
                let case: String = line.chars().take_while(|c| c.is_alphanumeric()).collect();
                rows.push((format!("{path}::{case}"), said(&lines, at)));
            }
        }
    }
    if named(lines[i], "trait ") {
        for at in body(i).filter(|at| lines[*at].starts_with("    fn ")) {
            rows.push((format!(".{}", call(&lines, at).0), said(&lines, at)));
        }
    }
    let own = format!("impl {name} {{");
    for from in (0..lines.len()).filter(|i| lines[*i] == own) {
        for at in body(from) {
            let line = lines[at];
            if !(line.starts_with("    pub fn ") || line.starts_with("    pub const fn ")) {
                continue;
            }
            let (call, has_self) = call(&lines, at);
            let what = if has_self {
                format!(".{call}")
            } else {
                format!("{path}::{call}")
            };
            rows.push((what, said(&lines, at)));
        }
    }
    rows
}

/// The places of the pages that fit `words`: first those whose title does, then those with another such name.
pub fn find(pages: &[Page], words: &str) -> Vec<usize> {
    let words = words.trim().to_lowercase();
    let mut found: Vec<_> = pages
        .iter()
        .enumerate()
        .filter_map(|(i, p)| Some((p.fit(&words)?, i)))
        .collect();
    found.sort_unstable();
    found.into_iter().map(|(_, i)| i).collect()
}

/// Writes the code and the API into the pages.
pub fn write() {
    for page in Page::all() {
        let text = page.filled();
        if text != page.text {
            fs::write(file(page.kind, page.slug), text).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;
    use std::collections::BTreeSet;

    use super::*;

    const GROUPS: [&str; 8] = [
        "Foundations",
        "Controls",
        "Fields",
        "Navigation",
        "Over the page",
        "Content",
        "Layout",
        "Patterns",
    ];

    const PATTERN_HEADINGS: [&str; 6] = [
        "How it works",
        "When to use",
        "When not to use",
        "Do and don't",
        "Keyboard",
        "Accessibility",
    ];

    const HEADINGS: [&str; 9] = [
        "Example",
        "Variants",
        "States",
        "When to use",
        "When not to use",
        "Do and don't",
        "Keyboard",
        "Accessibility",
        "API",
    ];

    // Public, but with nothing of their own to look at.
    const NOT_DRAWN: &[&str] = &[
        "init",
        "init_with",
        "Assets",
        "DateForm",
        "Hooks",
        "Mode",
        "Palettes",
        "Shape",
        "shape::ActionBarShape",
        "shape::ChooseShape",
        "shape::CommandPaletteShape",
        "shape::FilterBarShape",
        "shape::GroupHeaderShape",
        "shape::PillShape",
        "shape::Place",
        "shape::PropShape",
        "shape::Rules",
        "shape::SearchMenuShape",
        "shape::Tint",
        "Colors",
        "dark",
        "light",
        "contrast::check",
        "Strings",
        "Theme",
        "NamedTheme",
        "themes::by_id",
        "contrast::Low",
        "file_icon::Kind",
    ];

    fn files(dir: &Path) -> Vec<PathBuf> {
        fs::read_dir(dir)
            .unwrap()
            .map(|f| f.unwrap().path())
            .flat_map(|p| if p.is_dir() { files(&p) } else { vec![p] })
            .collect()
    }

    // The names a file gives away with `pub use`, such as `button::{Button, Link}`: what a private module shows.
    fn given(text: &str, module: &str) -> Vec<String> {
        text.split("pub use ")
            .skip(1)
            .filter_map(|s| s.split(';').next()?.trim_start_matches("crate::").strip_prefix(module))
            .filter_map(|s| s.strip_prefix("::"))
            .flat_map(|s| s.trim_matches(['{', '}']).split(','))
            .map(|name| name.trim().to_owned())
            .collect()
    }

    // Every public function and type, by the shortest path an app writes.
    fn public() -> BTreeSet<String> {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let read = |file: &str| fs::read_to_string(src.join(file)).unwrap();
        let (lib, kit, in_view) = (read("lib.rs"), read("kit/mod.rs"), read("in_view.rs"));
        let mut found = BTreeSet::new();
        for file in files(&src) {
            let text = fs::read_to_string(&file).unwrap();
            let path = file.strip_prefix(&src).unwrap().with_extension("");
            let module = path.iter().next().unwrap().to_str().unwrap();
            let own = text.lines().take_while(|l| *l != "#[cfg(test)]");
            let names = own.filter_map(|l| {
                let rest = ["fn ", "const fn ", "struct ", "enum ", "trait "]
                    .iter()
                    .find_map(|kind| l.strip_prefix("pub ")?.strip_prefix(kind))?;
                rest.split(|c: char| !c.is_alphanumeric() && c != '_').next()
            });
            for name in names {
                let given_by = |text: &str| given(text, module).iter().any(|n| n == name);
                let path = if module == "lib" || given_by(&lib) {
                    name.to_owned()
                } else if given_by(&kit) {
                    format!("kit::{name}")
                } else if lib.contains(&format!("\npub mod {module};")) {
                    format!("{module}::{name}")
                } else if given_by(&in_view) {
                    format!("in_view::{name}")
                } else {
                    continue;
                };
                found.insert(path);
            }
        }
        found
    }

    #[test]
    fn every_public_component_has_a_page() {
        let public = public();
        assert!(public.len() > 100, "{public:?}");
        let pages = Page::all();
        let shown: BTreeSet<_> = pages
            .iter()
            .flat_map(|p| &p.names)
            .map(|name| maker(name).unwrap_or(name))
            .collect();
        let known = |name: &str| shown.contains(name) || NOT_DRAWN.contains(&name);
        let missing: Vec<_> = public.iter().filter(|name| !known(name)).collect();
        assert!(missing.is_empty(), "on no page of docs/components: {missing:?}");
        let named = shown.iter().chain(NOT_DRAWN);
        let gone: Vec<_> = named.filter(|n| !public.contains(**n)).collect();
        assert!(gone.is_empty(), "named here but not public: {gone:?}");
    }

    #[test]
    fn a_page_is_found_by_what_people_call_it() {
        let pages = Page::all();
        let found = |words: &str| -> Vec<_> { find(&pages, words).into_iter().map(|i| pages[i].slug).collect() };
        for (words, slug) in [
            ("modal", "dialog"),
            ("Dropdown ", "menu"),
            ("toggle", "switch"),
            ("kit::pill", "tag"),
            ("pill", "tag"),
            ("snackbar", "toast"),
            ("text", "text"),
        ] {
            assert_eq!(found(words).first(), Some(&slug), "{words}: {:?}", found(words));
        }
        for words in ["table", "status", "label", "menu", "text"] {
            let fits = |slug: &&str| {
                let page = pages.iter().find(|p| p.slug == *slug).unwrap();
                page.title.to_lowercase().contains(words)
            };
            assert!(
                found(words).iter().skip_while(|s| fits(s)).all(|s| !fits(s)),
                "{words}: {:?}",
                found(words)
            );
        }
        assert!(found("no such thing").is_empty());
    }

    #[test]
    fn the_index_lists_every_page_once() {
        for (kind, pages) in KINDS {
            let index = fs::read_to_string(format!("{ROOT}/docs/{kind}/index.json")).unwrap();
            let index: Vec<String> = serde_json::from_str(&index).unwrap();
            let slugs: Vec<_> = pages.iter().map(|(slug, _)| *slug).collect();
            assert_eq!(index, slugs);
            let files: BTreeSet<_> = fs::read_dir(format!("{ROOT}/docs/{kind}"))
                .unwrap()
                .filter_map(|f| f.unwrap().file_name().to_str()?.strip_suffix(".md").map(str::to_owned))
                .collect();
            assert_eq!(files, slugs.into_iter().map(str::to_owned).collect());
        }
    }

    #[test]
    fn the_pages_have_the_form_of_the_site() {
        let pages = Page::all();
        let mut last = 0;
        for page in &pages {
            let slug = page.slug;
            let group = GROUPS.iter().position(|g| *g == page.group);
            let group = group.unwrap_or_else(|| panic!("{slug}: no group is called {}", page.group));
            assert!(group >= last, "{slug} stands after a later group");
            last = group;
            for other in &page.related {
                assert!(
                    pages.iter().any(|p| p.slug == other),
                    "{slug}: no page is called {other}"
                );
                assert!(other != slug, "{slug} is related to itself");
            }
            assert!(!page.related.is_empty(), "{slug} leads to no other page");
            for name in &page.also {
                assert_eq!(*name, name.to_lowercase(), "{slug}");
                let title = page.title.to_lowercase();
                assert!(!title.contains(name.as_str()), "{slug}: the title has {name} already");
            }
            assert!(!page.text.contains('\u{2014}'), "{slug} has an em dash");
            let known = known(page.kind);
            for h in page.text.lines().filter_map(|l| l.strip_prefix("## ")) {
                assert!(
                    known.is_empty() || known.contains(&h),
                    "{slug}: no heading is called {h}"
                );
            }
        }
    }

    // The headings a page may have, in their order. Each foundation has headings of its own.
    fn known(kind: &str) -> &'static [&'static str] {
        match kind {
            "components" => &HEADINGS,
            "patterns" => &PATTERN_HEADINGS,
            _ => &[],
        }
    }

    // The names over the pictures, and the text that has to stand between the two.
    #[test]
    fn every_picture_of_a_variant_has_a_name_and_a_text() {
        for page in Page::all().into_iter().filter(|p| p.kind == "components") {
            for part in ["Variants", "States"] {
                let Some((_, text)) = page.text.split_once(&format!("\n## {part}\n")) else {
                    continue;
                };
                let text = text.split("\n## ").next().unwrap();
                for named in text.split("\n### ").skip(1) {
                    let (name, rest) = named.split_once('\n').unwrap();
                    assert!((1..=5).contains(&words(name)), "{}: {name}", page.slug);
                    let said = rest.trim_start();
                    assert!(!said.starts_with("!["), "{}: {name} has no text", page.slug);
                    assert_eq!(rest.matches("\n![").count(), 1, "{}: {name}", page.slug);
                }
                let before = text.split("\n### ").next().unwrap();
                assert!(!before.contains("!["), "{}: a picture without a name", page.slug);
            }
        }
    }

    // A link to a page that is not there would open nothing.
    #[test]
    fn the_links_lead_to_pages() {
        let pages = Page::all();
        for page in &pages {
            for link in page.text.split("](").skip(1).filter_map(|l| l.split_once(".md)")) {
                let slug = link.0;
                if !slug.contains(['(', ')', '/', '\n', ' ']) {
                    let found = pages.iter().any(|p| p.kind == page.kind && p.slug == slug);
                    assert!(found, "{}: no page is called {slug}", page.slug);
                }
            }
        }
    }

    // What of a page is in another place than on the other pages.
    fn out_of_place(page: &Page) -> Vec<String> {
        let mut found = vec![];
        let known = known(page.kind);
        let headings = page.text.lines().filter_map(|l| l.strip_prefix("## "));
        let places = headings.filter_map(|h| known.iter().position(|x| *x == h));
        if !places.is_sorted_by(|a, b| a < b) {
            found.push("the headings are out of order".to_owned());
        }
        let count = |what| page.text.matches(what).count();
        if count("\n<details>\n") != count("\n<!-- code: ") + count("\n<!-- api -->") {
            found.push("code or API stands outside <details>".to_owned());
        }
        found
    }

    fn words(text: &str) -> usize {
        let word = |w: &&str| w.contains(char::is_alphanumeric);
        text.split_whitespace().filter(word).count()
    }

    fn sentences(text: &str) -> usize {
        let end = |w: &&str| w.ends_with(['.', '?', '!', ':']);
        let ends = text.split_whitespace().filter(end).count();
        ends + usize::from(!text.trim_end().ends_with(['.', '?', '!', ':']))
    }

    // The rows of a table, without its head.
    fn table(text: &str) -> Option<usize> {
        text.starts_with('|').then(|| text.lines().count().saturating_sub(2))
    }

    // What of a page is longer than it may be.
    fn too_long(page: &Page) -> Vec<String> {
        let mut found = vec![];
        let mut most = |what: &str, n: usize, max: usize| {
            if n > max {
                found.push(format!("{what}: {n}, at most {max}"));
            }
        };
        let foundation = page.kind == "foundations";
        // It names its variants and links to what to use instead, so it says more than a guide.
        let component = page.kind == "components";
        let mut all = words(&page.title) + words(&page.summary);
        let (mut usage, mut advice, mut keys, mut access) = (0, 0, 0, 0);
        // The API is as long as the code makes it.
        for tab in page.tabs.iter().filter(|t| t.name != API) {
            let overview = tab.name == OVERVIEW;
            let (mut samples, mut said, mut heading) = (0, 0, "");
            for part in &tab.parts {
                let lines = match part {
                    Part::Heading(title) => {
                        (heading, said) = (title, 0);
                        all += words(title);
                        continue;
                    }
                    Part::Sample(..) => {
                        samples += 1;
                        continue;
                    }
                    Part::Code(_) | Part::Api(_) => continue,
                    Part::Text(text) if text.starts_with("### ") => {
                        said = 0;
                        all += words(text);
                        continue;
                    }
                    Part::Text(text) => {
                        let rows = table(text);
                        if !(foundation && rows.is_some()) {
                            all += words(text);
                        }
                        if overview {
                            match rows {
                                Some(rows) => most("rows of a table", rows, if foundation { 6 } else { 0 }),
                                None => {
                                    said += sentences(text);
                                    most("sentences under a heading", said, if component { 3 } else { 1 });
                                    most("words under a heading", words(text), if component { 45 } else { 20 });
                                }
                            }
                        }
                        rows.unwrap_or_else(|| sentences(text))
                    }
                    Part::List(list) => {
                        all += list.iter().map(|l| words(l)).sum::<usize>();
                        if overview {
                            // The rules of a guide.
                            most("lines of a list", list.len(), if component { 0 } else { 3 });
                            for line in list {
                                most("words in a line", words(line), 20);
                            }
                        }
                        list.len()
                    }
                    Part::Advice(lines) => {
                        all += lines.iter().map(|(_, l)| words(l)).sum::<usize>();
                        advice += lines.len();
                        continue;
                    }
                };
                match heading {
                    "When to use" | "When not to use" => usage += lines,
                    "Do and don't" => advice += lines,
                    "Keyboard" => keys += lines,
                    "Accessibility" => access += lines,
                    _ => {}
                }
            }
            if overview {
                most("samples", samples, if component { 5 } else { 4 });
            }
        }
        most("lines of when to use it", usage, if component { 5 } else { 4 });
        most("lines of do and don't", advice, 4);
        if component {
            most("keys", keys, 6);
            most("lines on accessibility", access, 3);
        } else {
            most("lines on the keys and accessibility", keys + access, 3);
        }
        most("words", all, if component { 260 } else { 150 });
        found
    }

    #[test]
    fn the_pages_are_short_and_in_order() {
        for page in Page::all() {
            let found = [too_long(&page), out_of_place(&page)].concat();
            assert!(found.is_empty(), "{}: {found:?}", page.slug);
        }
    }

    #[test]
    fn the_code_and_api_in_the_pages_are_those_of_the_source() {
        for page in Page::all() {
            assert!(
                page.filled() == page.text,
                "{}.md is out of date: run `cargo run --example gallery -- --docs`",
                page.slug
            );
        }
    }

    #[test]
    fn every_sample_has_its_pictures_and_a_place_in_its_page() {
        for (kind, _) in KINDS {
            every_picture_of(kind);
        }
    }

    fn every_picture_of(kind: &str) {
        let dir = format!("{ROOT}/docs/{kind}/images");
        let mut expected = BTreeSet::new();
        for page in Page::all().into_iter().filter(|p| p.kind == kind) {
            for sample in page.samples {
                let name = format!("{}-{}", page.slug, sample.name);
                let link = format!("](images/{name}-light.png)");
                assert!(page.text.contains(&link), "{}.md does not show {name}", page.slug);
                expected.extend(["light", "dark"].map(|mode| format!("{name}-{mode}.png")));
            }
        }
        let files: BTreeSet<_> = fs::read_dir(dir)
            .unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .collect();
        assert_eq!(files, expected, "run `cargo run --example gallery -- --docs`");
    }

    // A wrong name draws nothing, which is easy to miss in a picture.
    #[test]
    fn the_icons_in_the_code_exist() {
        for page in Page::all() {
            let (kind, slug) = (page.kind, page.slug);
            let file = format!("{ROOT}/examples/gallery/{kind}/{}.rs", slug.replace('-', "_"));
            let text = fs::read_to_string(file).unwrap();
            for call in [".icon(\"", "kit::icon(\"", "kit::tile(\""] {
                for part in text.split(call).skip(1) {
                    let name = part.split('"').next().unwrap();
                    let exists = |set| Path::new(&format!("{ROOT}/assets/{set}/{name}.svg")).exists();
                    assert!(
                        exists("codicons") || exists("marks"),
                        "{slug}: no icon is called {name}"
                    );
                }
            }
        }
    }
}
