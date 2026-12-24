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
        .child(div().flex_1())
        .child(status_item("zoom", "100%", "", &c).on_click(|_, _, _| println!("zoom")));
    // docs: end
    let days = ["Friday", "Saturday"].map(|day| kit::row(day, &c).child(kit::lines(day, None, &c)).into_any_element());
    div()
        .border_1()
        .border_color(c.border)
        .child(
            div()
                .p(tokens::SPACE_16)
                .child(kit::list(days.into(), kit::ROW_PAD, &c)),
        )
        .child(bar)
        .into_any_element()
}
