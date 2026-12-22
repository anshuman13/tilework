// Fields. The app keeps the input's state, and names the input of a plain `field` itself.
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::text::icon;
use crate::colours::Colors;
use crate::hooks::hooks;
use crate::tokens;

/// A rounded field around an input, as the search boxes use.
pub fn field(c: &Colors) -> Div {
    div()
        .flex()
        .items_center()
        .h(px(36.))
        .px(tokens::SPACE_12)
        .rounded(px(10.))
        .border_1()
        .border_color(c.border_card)
        .bg(c.surf_bg)
}

/// A page's search field. Its filter button, if any, stands at the right of it in a flex row.
pub fn search(input: &Entity<InputState>, c: &Colors) -> Div {
    field(c)
        .w_full()
        .min_w_0()
        .gap(tokens::SPACE_4)
        .child(icon("search", px(14.), c.fg_muted))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(Input::new(input).appearance(false).aria_label(hooks().strings.search)),
        )
}
