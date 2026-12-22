// Text of rows and the small marks in them.
use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::ElementExt;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::hooks::hooks;
use crate::{icons, tokens};

/// The column of a time or a number at the end of a row.
pub const END_W: Pixels = px(112.);

/// A tooltip, which `Hooks::tooltip_mark` can mark for tests. Give every icon button one.
pub trait Tip {
    fn tip(self, text: impl Into<SharedString>) -> Self;
}

impl Tip for Stateful<Div> {
    fn tip(self, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        let note = (hooks().tooltip_mark)(&text);
        self.children(note)
            .tooltip(move |w, cx| Tooltip::new(text.clone()).build(w, cx))
    }
}

/// A codicon by its name, such as "check". File icons are in `file_icon`.
pub fn icon(name: &str, size: Pixels, color: Hsla) -> Svg {
    svg().path(icons::path(name)).size(size).flex_none().text_color(color)
}

/// What stands first in a row: plain text, which shows in full in a tooltip where it is cut, or an element.
pub enum Title {
    Text(SharedString),
    Drawn(AnyElement),
}

impl From<&'static str> for Title {
    fn from(text: &'static str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for Title {
    fn from(text: String) -> Self {
        Self::Text(text.into())
    }
}

impl From<SharedString> for Title {
    fn from(text: SharedString) -> Self {
        Self::Text(text)
    }
}

impl From<Div> for Title {
    fn from(el: Div) -> Self {
        Self::Drawn(el.into_any_element())
    }
}

impl From<StyledText> for Title {
    fn from(el: StyledText) -> Self {
        Self::Drawn(el.into_any_element())
    }
}

// Text with an ellipsis where `is_cut` finds it too long for its width, and then the full text in a tooltip.
pub(super) fn shortened(
    id: impl Into<ElementId>,
    text: SharedString,
    is_cut: fn(&SharedString, Pixels, &mut Window) -> bool,
) -> Stateful<Div> {
    let cut = Rc::new(Cell::new(false));
    let (seen, full, measured) = (cut.clone(), text.clone(), text.clone());
    div()
        .id(id)
        .overflow_hidden()
        .text_ellipsis()
        .tooltip(move |window, cx| {
            if seen.get() {
                Tooltip::new(full.clone()).build(window, cx)
            } else {
                cx.new(|_| EmptyView).into()
            }
        })
        .child(text)
        .on_prepaint(move |b, window, _| cut.set(is_cut(&measured, b.size.width, window)))
}

/// One line of text with an ellipsis where it is too long, and then the full text in a tooltip.
pub fn cut(text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    let too_wide = |text: &SharedString, room: Pixels, window: &mut Window| {
        // A line cannot be shaped with a break in it.
        let line: SharedString = text.replace('\n', " ").into();
        let style = window.text_style();
        let size = style.font_size.to_pixels(window.rem_size());
        let run = style.to_run(line.len());
        let shaped = window.text_system().shape_line(line, size, &[run], None);
        shaped.width() > room + px(0.5)
    };
    shortened(ElementId::Name(text.clone()), text, too_wide).whitespace_nowrap()
}

/// A title over a muted line, filling the row.
pub fn lines(title: impl Into<Title>, meta: Option<String>, c: &Colors) -> Div {
    let title = match title.into() {
        Title::Text(text) => cut(text).text_color(c.fg_strong).into_any_element(),
        Title::Drawn(el) => div()
            .text_color(c.fg_strong)
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .child(el)
            .into_any_element(),
    };
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(1.))
        .child(title)
        .children(meta.filter(|m| !m.is_empty()).map(|m| {
            div()
                .text_size(tokens::TEXT_SMALL)
                .text_color(c.fg_muted)
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(m)
        }))
}

/// Trailing muted text in a row, which leaves the title most of the width.
pub fn meta(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .flex_none()
        .max_w(relative(0.4))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .text_size(tokens::TEXT_SMALL)
        .text_color(color)
        .child(text.into())
}

/// The time or number at the end of a row, in a column of one width so that the rows line up.
pub fn end(text: impl Into<SharedString>, color: Hsla) -> Div {
    meta(text, color).w(END_W).text_right()
}

/// A tinted capsule: status, counts, schedules.
pub fn pill(text: impl Into<SharedString>, tone: Hsla) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(20.))
        .px(tokens::SPACE_8)
        .rounded_full()
        .bg(tone.opacity(0.1))
        .text_size(tokens::TEXT_META)
        .font_weight(FontWeight::MEDIUM)
        .text_color(tone)
        .child(text.into())
}

/// The round check of a task row; done fills it with the primary colour and a tick.
pub fn check(done: bool, c: &Colors) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(18.))
        .rounded_full()
        .border(px(1.5))
        .when(done, |d| {
            d.bg(c.primary)
                .border_color(c.primary)
                .child(icon("check", px(12.), c.on_primary))
        })
        .when(!done, |d| d.border_color(c.control).hover(|d| d.border_color(c.accent)))
}

/// A small square icon tile leading a row.
pub fn tile(name: &str, tone: Hsla) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded(px(7.))
        .bg(tone.opacity(0.14))
        .child(icon(name, px(15.), tone))
}
