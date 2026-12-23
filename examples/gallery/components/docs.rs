//! The files of `docs/components`: reading them, and filling in what comes from the code. A comment in a page says what
//! stands between it and the next `<!-- end -->`:
//!
//! - `<!-- code: kinds -->`: the lines of the component's sample file between `// docs: kinds` and `// docs: end`.
//! - `<!-- api -->`: what the component's names do, from their documentation.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use super::{SAMPLES, Sample};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const END: &str = "<!-- end -->";

/// A file of `docs/components`.
#[derive(Clone)]
pub struct Page {
    pub slug: &'static str,
    pub samples: &'static [Sample],
    pub title: String,
    pub group: String,
    pub summary: String,
    pub names: Vec<String>,
    #[cfg_attr(not(test), expect(dead_code))]
    pub related: Vec<String>,
    text: String,
}

fn file(slug: &str) -> PathBuf {
    Path::new(ROOT).join(format!("docs/components/{slug}.md"))
}

impl Page {
    /// All pages, in their order.
    pub fn all() -> Vec<Self> {
        SAMPLES
            .iter()
            .map(|(slug, samples)| Self::read(slug, samples))
            .collect()
    }

    fn read(slug: &'static str, samples: &'static [Sample]) -> Self {
        let text = fs::read_to_string(file(slug)).unwrap_or_else(|e| panic!("{slug}.md: {e}"));
        let head = text
            .strip_prefix("---\n")
            .and_then(|t| t.split_once("\n---\n"))
            .unwrap_or_else(|| panic!("{slug}.md has no front matter"))
            .0;
        let head: BTreeMap<_, _> = head.lines().filter_map(|l| l.split_once(": ")).collect();
        let field = |name| *head.get(name).unwrap_or_else(|| panic!("{slug}.md has no {name}"));
        let list = |name| {
            let inside = field(name).trim_matches(['[', ']']);
            inside
                .split(", ")
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        };
        assert!(!field("since").is_empty(), "{slug}.md");
        Self {
            slug,
            samples,
            title: field("title").to_owned(),
            group: field("group").to_owned(),
            summary: field("summary").to_owned(),
            names: list("names"),
            related: list("related"),
            text: text.clone(),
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
                Some(("code", name)) => format!("```rust\n{}```", code(self.slug, name)),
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
fn code(slug: &str, name: &str) -> String {
    let path = format!("{ROOT}/examples/gallery/components/{}.rs", slug.replace('-', "_"));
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

fn api(names: &[String]) -> String {
    let sources = sources();
    let mut out = String::from("| Name | What it does |\n| --- | --- |\n");
    for name in names {
        let rows = rows(name, &sources);
        assert!(!rows.is_empty(), "nothing public is called {name}");
        for (what, does) in rows {
            assert!(!does.is_empty(), "{what} has no documentation");
            writeln!(out, "| `{what}` | {does} |").unwrap();
        }
    }
    out.trim_end().to_owned()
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

/// Writes the code and the API into the pages.
pub fn write() {
    for page in Page::all() {
        let text = page.filled();
        if text != page.text {
            fs::write(file(page.slug), text).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;
    use std::collections::BTreeSet;

    use super::*;

    const GROUPS: [&str; 6] = [
        "Controls",
        "Fields",
        "Navigation",
        "Over the page",
        "Marks and content",
        "Layout",
    ];

    const HEADINGS: [&str; 8] = [
        "When to use",
        "When not to use",
        "Example",
        "Variants",
        "States",
        "Do and don't",
        "Accessibility",
        "API",
    ];

    #[test]
    fn the_index_lists_every_page_once() {
        let index = fs::read_to_string(format!("{ROOT}/docs/components/index.json")).unwrap();
        let index: Vec<String> = serde_json::from_str(&index).unwrap();
        let slugs: Vec<_> = SAMPLES.iter().map(|(slug, _)| *slug).collect();
        assert_eq!(index, slugs);
        let files: BTreeSet<_> = fs::read_dir(format!("{ROOT}/docs/components"))
            .unwrap()
            .filter_map(|f| f.unwrap().file_name().to_str()?.strip_suffix(".md").map(str::to_owned))
            .collect();
        assert_eq!(files, slugs.into_iter().map(str::to_owned).collect());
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
            }
            let headings = page.text.lines().filter_map(|l| l.strip_prefix("## "));
            let places: Vec<_> = headings
                .map(|h| {
                    HEADINGS
                        .iter()
                        .position(|x| *x == h)
                        .unwrap_or_else(|| panic!("{slug}: {h}"))
                })
                .collect();
            assert!(
                places.is_sorted_by(|a, b| a < b),
                "{slug}: the headings are out of order"
            );
            assert!(!page.text.contains('\u{2014}'), "{slug} has an em dash");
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
        let dir = format!("{ROOT}/docs/components/images");
        let mut expected = BTreeSet::new();
        for page in Page::all() {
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
        for (slug, _) in SAMPLES {
            let file = format!("{ROOT}/examples/gallery/components/{}.rs", slug.replace('-', "_"));
            let text = fs::read_to_string(file).unwrap();
            for call in [".icon(\"", "kit::icon(\"", "kit::tile(\""] {
                for part in text.split(call).skip(1) {
                    let name = part.split('"').next().unwrap();
                    let icon = format!("{ROOT}/assets/codicons/{name}.svg");
                    assert!(Path::new(&icon).exists(), "{slug}: no icon is called {name}");
                }
            }
        }
    }
}
