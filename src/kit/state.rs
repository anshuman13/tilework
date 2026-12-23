// What a page shows while it is empty, loading, failed or done with something.
use std::time::Duration;

use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::button::{button, tab_stop};
use super::card::{ROW_MIN, ROW_PAD, card, list};
use super::text::icon;
use crate::colours::Colors;
use crate::hooks::hooks;
use crate::said::{news, said};
use crate::theme::Theme;
use crate::tokens;

/// A card that says in a few words that a group has no rows.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::empty("No notes today", c)
/// # }
/// ```
pub fn empty(text: impl Into<SharedString>, c: &Colors) -> Div {
    card(c).child(
        div()
            .flex()
            .items_center()
            .justify_center()
            .min_h(px(64.))
            .px(ROW_PAD)
            .text_color(c.fg_muted)
            .child(said(text)),
    )
}

/// A whole page or group with nothing in it: an icon, what that means and what to do, in a dashed frame.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::empty_state("book", "No notes yet", "Write one to see it here.", c)
/// # }
/// ```
pub fn empty_state(name: &str, title: impl Into<SharedString>, text: impl Into<SharedString>, c: &Colors) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(tokens::SPACE_6)
        .min_h(px(176.))
        .px(tokens::SPACE_24)
        .rounded(tokens::R_CARD)
        .border_1()
        .border_dashed()
        .border_color(c.border_strong)
        .child(div().pb(tokens::SPACE_6).child(icon(name, px(20.), c.fg_muted)))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(c.fg_strong)
                .child(said(title)),
        )
        .child(
            div()
                .max_w(px(320.))
                .text_center()
                .text_size(tokens::TEXT_SMALL)
                .text_color(c.fg)
                .child(said(text)),
        )
}

// Words of a decoder, a status code or the system: they say nothing to the user.
const RAW: [&str; 11] = [
    "invalid type",
    "invalid value",
    "invalid length",
    "missing field",
    "unknown field",
    "unknown variant",
    "duplicate field",
    "expected ",
    " at line ",
    "os error",
    "HTTP ",
];

// The default of `Hooks::failure`.
pub(crate) fn plain(text: &str) -> (String, Option<String>) {
    let raw = |s: &str| RAW.iter().any(|r| s.contains(r));
    if !raw(text) {
        return (text.to_owned(), None);
    }
    let (line, why) = match text.split_once(": ") {
        Some((what, why)) if !what.is_empty() && !raw(what) => (what, why),
        _ => (hooks().strings.load_failed, text),
    };
    (line.to_owned(), Some(why.to_owned()))
}

#[derive(IntoElement)]
struct Failed {
    line: String,
    raw: Option<String>,
    retry: Option<Stateful<Div>>,
}

impl RenderOnce for Failed {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let words = hooks().strings;
        let id = SharedString::from(format!("failed-{}", self.line));
        let open = window.use_keyed_state(id.clone(), cx, |_, _| false);
        let shown = *open.read(cx);
        let details = self.raw.is_some().then(|| {
            let label = if shown { words.hide } else { words.details };
            let button = tab_stop(button(id, label, &c), &c);
            button.on_click(move |_, _, cx| {
                open.update(cx, |on, cx| {
                    *on = !*on;
                    cx.notify();
                });
            })
        });
        div()
            .flex()
            .flex_col()
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(tokens::SPACE_8)
                    .min_h(px(34.))
                    .pl(ROW_PAD)
                    .pr(tokens::SPACE_6)
                    .py(tokens::SPACE_4)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(tokens::TEXT_SMALL)
                            .text_color(c.err)
                            .child(news(self.line)),
                    )
                    .children(details)
                    .children(self.retry.map(|retry| tab_stop(retry, &c))),
            )
            .children(self.raw.filter(|_| shown).map(|raw| {
                div()
                    .px(ROW_PAD)
                    .pb(tokens::SPACE_8)
                    .text_size(tokens::TEXT_SMALL)
                    .text_color(c.fg_muted)
                    .child(said(raw))
            }))
    }
}

/// What failed to load or save, in one line, with its Retry when there is one. A raw reason goes behind Details.
/// Tab reaches both buttons.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// let retry = kit::button("retry", "Try again", c).on_click(|_, _, _| println!("pressed"));
/// kit::failed("Could not load the notes", Some(retry), c)
/// # }
/// ```
pub fn failed(text: impl Into<SharedString>, retry: Option<Stateful<Div>>, c: &Colors) -> Div {
    let (line, raw) = (hooks().failure)(&text.into());
    card(c).child(Failed { line, raw, retry })
}

// How long a load may take before the page says so.
const LOAD_WAIT: Duration = Duration::from_millis(300);

#[derive(IntoElement)]
struct Loading {
    id: ElementId,
    rows: usize,
}

impl RenderOnce for Loading {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let late = window.use_keyed_state(self.id, cx, |_, cx| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(LOAD_WAIT).await;
                let _ = this.update(cx, |late: &mut bool, cx| {
                    *late = true;
                    cx.notify();
                });
            })
            .detach();
            false
        });
        if !*late.read(cx) {
            return div();
        }
        let bar = |w: f32| div().h(px(10.)).w(relative(w)).rounded(tokens::R_ROW).bg(c.list_hover);
        let rows = (0..self.rows).map(|i| {
            // Two widths, so that the bars read as rows of text.
            let w = if i % 2 == 0 { 0.45 } else { 0.32 };
            div()
                .flex()
                .items_center()
                .justify_between()
                .min_h(ROW_MIN)
                .px(ROW_PAD)
                .child(bar(w))
                .child(bar(0.12))
                .into_any_element()
        });
        // Said and not shown.
        let words = said("").words(hooks().strings.loading);
        list(rows.collect(), ROW_PAD, &c).child(div().absolute().size_0().overflow_hidden().child(words))
    }
}

/// A page or card on its way: nothing at first, then its rows as muted bars.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// kit::loading("notes-loading", 3)
/// # }
/// ```
pub fn loading(id: impl Into<ElementId>, rows: usize) -> Div {
    div().w_full().child(Loading { id: id.into(), rows })
}

/// Under a field that was typed in while another device changed the same text: what the other wrote, and the choice.
/// Tab reaches the two buttons.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::changed(
///     "Milk, bread and eggs",
///     kit::button("mine", "Keep mine", c),
///     kit::button("theirs", "Take theirs", c),
///     c,
/// )
/// # }
/// ```
pub fn changed(other: &str, mine: Stateful<Div>, theirs: Stateful<Div>, c: &Colors) -> Div {
    let words = hooks().strings;
    let line = other.lines().find(|l| !l.trim().is_empty()).map_or_else(
        || words.cleared_elsewhere.to_owned(),
        |l| (words.changed_elsewhere)(l.trim()),
    );
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(tokens::SPACE_8)
        .px(tokens::SPACE_8)
        .py(tokens::SPACE_4)
        .text_size(tokens::TEXT_SMALL)
        .font_weight(FontWeight::NORMAL)
        .child(
            div()
                .flex_1()
                .min_w(px(240.))
                .text_color(c.warn)
                .truncate()
                .child(news(line)),
        )
        .child(
            div()
                .flex()
                .flex_none()
                .gap(tokens::SPACE_8)
                .children([mine, theirs].map(|b| tab_stop(b, c))),
        )
}

/// What an action did ("Copied", "Not saved: ..."), over the foot of the page, so nothing under the pointer moves. The
/// last child of the page's root, outside its scroll; `end` holds Undo and the close button, which Tab reaches. A screen
/// reader says it when it comes and when its text changes.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::note("Note deleted", c.fg_muted, vec![kit::button("undo", "Undo", c)], c)
/// # }
/// ```
pub fn note(text: impl Into<SharedString>, tone: Hsla, end: Vec<Stateful<Div>>, c: &Colors) -> Div {
    let end = end.into_iter().map(|mut b| {
        let bare = b.style().border_widths.top.is_none();
        let b = b.when(bare, |b| b.border_1().border_color(transparent_black()));
        tab_stop(b, c)
    });
    div()
        .absolute()
        .bottom(px(20.))
        .left_0()
        .right_0()
        .px(tokens::SPACE_16)
        .flex()
        .justify_center()
        .child(
            note_card(c)
                .text_color(tone)
                .child(div().min_w_0().child(LiveRegion::new("note", text)))
                .children(end),
        )
}

pub(crate) fn note_card(c: &Colors) -> Div {
    div()
        .occlude()
        .flex()
        .items_center()
        .gap(tokens::SPACE_8)
        .max_w(px(600.))
        .min_h(px(36.))
        .pl(ROW_PAD)
        .pr(tokens::SPACE_6)
        .py(tokens::SPACE_4)
        .rounded(tokens::R_CARD)
        .border_1()
        .border_color(c.border_strong)
        .bg(c.surf_overlay)
        .shadow_md()
        .text_size(tokens::TEXT_SMALL)
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn a_raw_reason_stands_behind_details() {
        let shown = |text: &str| {
            let (line, raw) = plain(text);
            (line, raw.is_some())
        };
        let gone = "Could not load trips: Not connected to the server";
        assert_eq!(shown(gone), (gone.into(), false));
        let raw = "Could not load trips: invalid type: null, expected a string at line 1 column 9";
        assert_eq!(shown(raw), ("Could not load trips".into(), true));
        // The line above it is not said twice.
        let why = "invalid type: null, expected a string at line 1 column 9";
        assert_eq!(plain(raw).1.as_deref(), Some(why));
        assert_eq!(shown("missing field `id`"), ("Could not load this".into(), true));
        assert_eq!(
            shown("Could not load usage: Server returned HTTP 500"),
            ("Could not load usage".into(), true)
        );
    }
}
