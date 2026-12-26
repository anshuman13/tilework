// Fields. The app keeps the input's state, and names the input of a plain `field` itself.
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::text::icon;
use crate::colours::Colors;
use crate::hooks::hooks;
use crate::swipe::watch_text;
use crate::tokens;

const R_FIELD: Pixels = px(10.);

/// A rounded field around an input, as the search boxes use.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::field(c).child("An input")
/// # }
/// ```
pub fn field(c: &Colors) -> Div {
    div()
        .flex()
        .items_center()
        .h(px(36.))
        .px(tokens::SPACE_12)
        .rounded(R_FIELD)
        .border_1()
        .border_color(c.border_strong)
        .bg(c.field)
}

// The outline of a `field` while its input has the keys.
fn typed_in(input: &Entity<InputState>, corner: Pixels, color: Hsla) -> impl IntoElement {
    let input = input.clone();
    canvas(
        |_, _, _| (),
        move |b, (), window, cx| {
            if input.focus_handle(cx).is_focused(window) {
                window.paint_quad(outline(b, color, BorderStyle::Solid).corner_radii(corner));
            }
        },
    )
    .absolute()
    // Over the border.
    .inset(-tokens::LINE)
}

/// A page's search field, outlined while it has the keys, with a cross that clears it. Its filter button, if any,
/// goes at the right of it in a flex row.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # use gpui_kit::component::input::InputState;
/// # fn example(words: &Entity<InputState>, c: &Colors) -> impl IntoElement {
/// kit::search(words, c)
/// # }
/// ```
pub fn search(input: &Entity<InputState>, c: &Colors) -> Div {
    search_in(field(c), R_FIELD, input, c)
}

/// The same, lower and in smaller text, over a dense list such as the one at the side of a window.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # use gpui_kit::component::input::InputState;
/// # fn example(words: &Entity<InputState>, c: &Colors) -> impl IntoElement {
/// kit::search_small(words, c)
/// # }
/// ```
pub fn search_small(input: &Entity<InputState>, c: &Colors) -> Div {
    let frame = field(c)
        .h(tokens::H_LIST)
        .px(tokens::SPACE_8)
        .rounded(tokens::R_CONTROL)
        .border_color(c.border_card)
        .text_size(tokens::TEXT_SMALL);
    search_in(frame, tokens::R_CONTROL, input, c)
}

fn search_in(frame: Div, corner: Pixels, input: &Entity<InputState>, c: &Colors) -> Div {
    let small = corner != R_FIELD;
    frame
        .relative()
        .w_full()
        .min_w_0()
        .gap(tokens::SPACE_4)
        .child(typed_in(input, corner, c.focus))
        .child(icon("search", px(14.), c.fg_muted))
        .child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .child(
                    Input::new(input)
                        .appearance(false)
                        .cleanable(true)
                        .when(small, |d| d.px(tokens::SPACE_4).text_size(tokens::TEXT_SMALL))
                        .aria_label(hooks().strings.search),
                )
                .child(watch_text(input, |input| input.scroll_offset().x)),
        )
}
