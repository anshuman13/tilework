//! The parts of a page of `docs` as the gallery draws them.

use gpui_kit::component::text::TextView;
use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::*;

use super::components::Page;

// Lines that are read stand further apart than those of a list.
const LINE: Pixels = px(22.);

/// The page a link of a page asks for.
#[derive(Default)]
pub struct Asked(pub String);

impl Global for Asked {}

fn markdown(id: String, text: &str) -> Div {
    // The text view knows no keys, so they are drawn as code.
    let text = text.replace("<kbd>", "`").replace("</kbd>", "`");
    let text = TextView::markdown(SharedString::from(id), text)
        .selectable(true)
        .on_link_click(|url, _, _, cx| match url.strip_suffix(".md") {
            Some(page) => cx.set_global(Asked(page.rsplit('/').next().unwrap_or(page).to_owned())),
            None => cx.open_url(url),
        });
    div().line_height(LINE).child(text)
}

// What a heading of `docs` says in the gallery, where its tab says the rest.
fn short(title: &str) -> &str {
    match title {
        "Variants" => "Kinds",
        "When to use" => "Use it",
        "When not to use" => "Use something else",
        title => title,
    }
}

pub fn heading(title: &str, c: &Colors) -> Div {
    div()
        .text_size(tokens::TEXT_TITLE)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c.fg_strong)
        .child(short(title).to_owned())
}

pub fn text(page: &Page, id: &str, text: &str, c: &Colors) -> AnyElement {
    if let Some(title) = text.strip_prefix("### ") {
        // Under the heading of its part.
        return heading(title, c)
            .text_size(tokens::TEXT_BODY)
            .pt(tokens::SPACE_16)
            .into_any_element();
    }
    markdown(format!("{}-{id}", page.slug), text)
        .text_color(c.fg_muted)
        .into_any_element()
}

/// Lines with room between them in place of dots.
pub fn list(page: &Page, id: &str, lines: &[String]) -> AnyElement {
    let rows = lines
        .iter()
        .enumerate()
        .map(|(n, line)| markdown(format!("{}-{id}-{n}", page.slug), line));
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .children(rows)
        .into_any_element()
}

/// What to do and not to do, with that word in its colour.
pub fn advice(page: &Page, id: &str, lines: &[(bool, String)], cx: &App) -> AnyElement {
    let c = Theme::of(cx).c;
    let rows = lines.iter().enumerate().map(|(n, (good, line))| {
        let (word, color) = if *good { ("Do", c.ok) } else { ("Don't", c.err) };
        let line = line[word.len()..].trim_start();
        let first = line.chars().next().map(char::to_uppercase);
        let line: String = first.into_iter().flatten().chain(line.chars().skip(1)).collect();
        div()
            .flex()
            .gap(tokens::SPACE_8)
            .text_size(tokens::TEXT_SMALL)
            .child(
                div()
                    .flex_none()
                    .line_height(LINE)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color)
                    .child(word),
            )
            .child(markdown(format!("{}-{id}-{n}", page.slug), &line).flex_1().min_w_0())
    });
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .children(rows)
        .into_any_element()
}

pub fn code(page: &Page, id: &str, code: &str, cx: &App) -> AnyElement {
    code_block(
        format!("{}-{id}-code", page.slug),
        code.to_owned(),
        "rust",
        &Theme::of(cx).c,
    )
    .into_any_element()
}

/// Each name over what it does.
pub fn api(page: &Page, id: &str, rows: &[(String, String)], cx: &App) -> AnyElement {
    let c = Theme::of(cx).c;
    let rows = rows.iter().enumerate().map(|(i, (name, does))| {
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_2)
            .px(kit::ROW_PAD)
            .py(tokens::SPACE_8)
            .child(
                div()
                    .font_family(tokens::FONT_CODE)
                    .text_size(tokens::CODE)
                    .text_color(c.fg_strong)
                    .child(name.clone()),
            )
            .child(markdown(format!("{}-{id}-{i}", page.slug), does).text_color(c.fg_muted))
            .into_any_element()
    });
    kit::list(rows.collect(), kit::ROW_PAD, &c).into_any_element()
}
