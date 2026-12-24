use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::{facts, popover};

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[Sample::still("example", example)
    .after(&[Act::Click(30., 14.)], 170.)
    .centred()];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    let price = popover("price", Button::new("why", "4,200 in all"), |_, cx| {
        let c = Theme::of(cx).c;
        div()
            .w(px(220.))
            .child(facts([("Train", "1,400"), ("Hotel", "2,500"), ("Museum", "300")], &c))
    });
    // docs: end
    div().flex().child(price).into_any_element()
}
