use gpui_kit::*;
use tilework_gpui::hover_card;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[Sample::still("example", example)
    .after(&[Act::Hover(20., 10.)], 130.)
    .centred()];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let who = hover_card("kim", kit::pill("Kim Berg", c.hue_blue), move |_, _| {
        div()
            .flex()
            .items_center()
            .gap(tokens::SPACE_8)
            .child(Avatar::new("Kim Berg"))
            .child(kit::lines("Kim Berg", Some("On 3 of your trips".into()), &c))
    });
    // docs: end
    div().flex().child(who).into_any_element()
}
