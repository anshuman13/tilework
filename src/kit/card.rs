// Cards and their rows.
use std::panic::Location;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::button::tab_stop;
use super::text::icon;
use crate::colours::Colors;
use crate::hooks::hooks;
use crate::press::pressed;
use crate::said::{heard, listed, said};
use crate::tokens;

/// The least height of a row.
pub const ROW_MIN: Pixels = px(44.);

/// The space at the sides of a row.
pub const ROW_PAD: Pixels = px(14.);

/// Where a separator starts in a row with a leading check or icon: padding, the 18px lead and the gap.
pub const LEAD_INSET: Pixels = px(44.);

/// Where a separator starts in a row with a leading [`tile`](crate::kit::tile).
pub const TILE_INSET: Pixels = px(54.);

/// The rows a group shows before its "Show all N".
pub const FOLD: usize = 7;

/// A bordered box for rows or other content.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::card(c).p(tokens::SPACE_12).child("Anything")
/// # }
/// ```
pub fn card(c: &Colors) -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(tokens::R_CARD)
        .border_1()
        .border_color(c.border_card)
        .bg(c.surf_card)
        .overflow_hidden()
}

/// Rounds a card's first and last row to the inside of its border: a card clips to a rectangle, so a filled row would
/// show square corners.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// // The only row of its card.
/// kit::card(c).child(kit::round_ends(div().p(tokens::SPACE_8).bg(c.list_selected).child("Oslo"), true, true))
/// # }
/// ```
pub fn round_ends<E: Styled>(mut el: E, first: bool, last: bool) -> E {
    let r = tokens::R_CARD - px(1.);
    if first {
        el = el.rounded_t(r);
    }
    if last {
        el = el.rounded_b(r);
    }
    el
}

pub(crate) fn round_row(row: &mut AnyElement, first: bool, last: bool) {
    if let Some(row) = row.downcast_mut::<Stateful<Div>>() {
        let style = std::mem::take(row.style());
        *row.style() = round_ends(style, first, last);
    }
}

/// A card of rows with hairline separators starting at `inset`. A row that fills only a part of itself rounds that part
/// with [`round_ends`](crate::kit::round_ends). A screen reader finds a list and is given its number of rows, unless
/// a row has a role other than `ListItem`; what you add with `.child` stands after the list.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// let rows = ["Oslo", "Bergen"].map(|name| kit::row(name, c).child(name).into_any_element());
/// kit::list(rows.into(), kit::ROW_PAD, c)
/// # }
/// ```
#[track_caller]
pub fn list(rows: Vec<AnyElement>, inset: Pixels, c: &Colors) -> Div {
    let mut body = div().flex().flex_col();
    let size = rows.len();
    let last = size.saturating_sub(1);
    let mut ids = vec![];
    // Rows with another role, such as the options of a list box, belong to what the app makes of the card.
    let mut plain = false;
    let chosen = Fill::from(c.list_selected);
    let mut above = false;
    for (i, mut r) in rows.into_iter().enumerate() {
        let mut on = false;
        if let Some(r) = r.downcast_mut::<Stateful<Div>>() {
            on = r.style().background.as_ref() == Some(&chosen);
            plain |= r.a11y_role().is_some_and(|role| role != Role::ListItem);
            ids.extend(r.interactivity().element_id.clone());
        }
        round_row(&mut r, i == 0, i == last);
        if i > 0 {
            // The usual line is lost between two chosen rows.
            let line = if on && above { c.border_strong } else { c.border };
            body = body.child(div().ml(inset).h(px(1.)).bg(line));
        }
        above = on;
        body = body.child(r);
    }
    if plain {
        return card(c).child(body);
    }
    card(c).child(listed(body, size, ids, Location::caller()))
}

/// A row of a `list` that opens something: add its `on_click`. A screen reader calls it by its `aria_label`, or
/// without one by the plain title of its [`lines`](crate::kit::lines).
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::row("oslo", c).aria_label("Oslo").child("Oslo").on_click(|_, _, _| println!("pressed"))
/// # }
/// ```
pub fn row(id: impl Into<ElementId>, c: &Colors) -> Stateful<Div> {
    still_row(id)
        .cursor_pointer()
        .hover(|d| d.bg(c.list_hover))
        .active(pressed(c.list_hover, c))
}

/// A setting: its name, one muted line when the name does not say enough, and its control at the right, or below in a
/// narrow page. For a [`list`]; a [`Switch`](crate::Switch) has its own text and goes in the list without it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// let view = Choices::segments("start", "Start with", ["Day", "Week"], 1);
/// kit::list(vec![kit::setting("Start with", None, view, c).into_any_element()], kit::ROW_PAD, c)
/// # }
/// ```
pub fn setting(name: impl Into<SharedString>, help: Option<String>, control: impl IntoElement, c: &Colors) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(tokens::SPACE_12)
        .min_h(ROW_MIN)
        .px(ROW_PAD)
        .py(tokens::SPACE_8)
        .child(
            div()
                .flex()
                .flex_col()
                // A control that leaves the name less room goes below it.
                .flex_grow_1()
                .flex_basis(px(160.))
                .min_w_0()
                .child(div().text_color(c.fg_strong).child(said(name)))
                .children(help.map(|h| {
                    div()
                        .text_size(tokens::TEXT_SMALL)
                        .text_color(c.fg_muted)
                        .child(said(h))
                })),
        )
        .child(div().flex().flex_none().max_w_full().child(control))
}

/// A row that is not clickable itself, for rows with only a button in them.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::still_row("invite").child("Ada Example").child(kit::button("accept", "Accept", c))
/// # }
/// ```
pub fn still_row(id: impl Into<ElementId>) -> Stateful<Div> {
    heard(div().id(id).role(Role::ListItem))
        .group(ROW_GROUP)
        .flex()
        .items_center()
        .gap(tokens::SPACE_12)
        .min_h(ROW_MIN)
        .px(ROW_PAD)
        .py(tokens::SPACE_6)
}

/// A muted line at the end of a card that shows more rows. Tab reaches it, and Enter or Space presses it. In
/// [`stop`](crate::kit::stop) the arrow keys reach it too, after the rows.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::more_row("older", "Older notes", c).on_click(|_, _, _| println!("pressed"))
/// # }
/// ```
pub fn more_row(id: impl Into<ElementId>, label: impl Into<SharedString>, c: &Colors) -> Stateful<Div> {
    let label = label.into();
    let line = div()
        .id(id)
        .role(Role::Button)
        .aria_label(label.clone())
        .flex()
        .items_center()
        .gap(tokens::SPACE_4)
        .h(px(36.))
        // The border is for the ring of the focus.
        .pr(ROW_PAD - tokens::LINE)
        .pl(LEAD_INSET - tokens::LINE)
        .border_1()
        .border_color(transparent_black())
        .text_size(tokens::TEXT_SMALL)
        .text_color(c.fg_muted)
        .cursor_pointer()
        .hover(|d| d.bg(c.list_hover).text_color(c.fg_strong))
        .active(pressed(c.list_hover, c))
        .child(div().min_w_0().truncate().child(label))
        .child(icon("chevron-down", px(12.), c.fg_muted));
    tab_stop(line, c)
}

/// The line under the first rows of a group, [`FOLD`](crate::kit::FOLD) of them unless its page says otherwise. Tab reaches
/// it, and Enter or Space presses it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::show_all("all", 40, c).on_click(|_, _, _| println!("pressed"))
/// # }
/// ```
pub fn show_all(id: impl Into<ElementId>, n: usize, c: &Colors) -> Stateful<Div> {
    more_row(id, (hooks().strings.show_all)(n), c)
}

/// A muted line under a card that goes to where the rest of its rows are. Tab reaches it, and Enter or Space opens it. A
/// long text ends in an ellipsis.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::more_link("archive", "To the archive", c).on_click(|_, _, _| println!("pressed"))
/// # }
/// ```
pub fn more_link(id: impl Into<ElementId>, label: impl Into<SharedString>, c: &Colors) -> Stateful<Div> {
    let strong = c.fg_strong;
    let label = label.into();
    let link = div()
        .id(id)
        .role(Role::Link)
        .aria_label(label.clone())
        .flex()
        .flex_none()
        .max_w_full()
        .items_center()
        .gap(tokens::SPACE_4)
        // The border is for the ring of the focus, and the link takes no more room with it.
        .px(tokens::SPACE_4 - tokens::LINE)
        .my(-tokens::LINE)
        .border_1()
        .border_color(transparent_black())
        .rounded(tokens::R_ROW)
        .text_size(tokens::TEXT_SMALL)
        .text_color(c.fg_muted)
        .cursor_pointer()
        .hover(move |d| d.text_color(strong))
        .child(div().min_w_0().truncate().child(label))
        .child(icon("chevron-right", px(12.), c.fg_muted));
    tab_stop(link, c)
}

/// The group name rows carry, so their hover-only actions show.
pub const ROW_GROUP: &str = "kit-row";
