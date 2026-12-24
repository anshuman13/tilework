use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::window_bar;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let bar = window_bar("Trips", &c).child(IconButton::new("find", "Search", "search"));
    // docs: end
    let page = kit::page("page", kit::body().child(kit::empty("No trips this month", &c)));
    div()
        .flex()
        .flex_col()
        .h(px(140.))
        .border_1()
        .border_color(c.border)
        .child(bar)
        .child(page)
        .into_any_element()
}
