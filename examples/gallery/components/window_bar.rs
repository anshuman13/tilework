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
    div().border_1().border_color(c.border).child(bar).into_any_element()
}
