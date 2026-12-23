use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::stat;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let more = Some(("6 more than last year".into(), Tone::Neutral));
    let over = Some(("1,200 over budget".into(), Tone::Err));
    div()
        .flex()
        .flex_wrap()
        .gap(tokens::SPACE_24)
        .child(stat("Nights this year", "42", more, &c).flex_1())
        .child(stat("Spent", "61,200", over, &c).flex_1())
        .child(stat("Cities", "9", None, &c).flex_1())
        // docs: end
        .into_any_element()
}
