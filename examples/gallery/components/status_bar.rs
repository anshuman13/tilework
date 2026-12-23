use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::{status_bar, status_item};

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let bar = status_bar(&c)
        .child(status_item("saved", "Saved 14:02", "check", &c))
        .child(
            status_item("send", "3 to send", "sync", &c)
                .cursor_pointer()
                .on_click(|_, _, _| println!("show what waits")),
        )
        .child(div().flex_1())
        .child(status_item("days", "4 days", "", &c))
        .child(status_item("zoom", "100%", "", &c));
    // docs: end
    bar.into_any_element()
}
