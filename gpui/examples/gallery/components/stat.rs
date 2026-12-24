use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::stat;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example).centred(), Sample::still("row", row)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let more = Some(("6 more than last year".into(), Tone::Neutral));
    stat("Nights this year", "42", more, &c)
        // docs: end
        .into_any_element()
}

fn row(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: row
    let over = Some(("1,200 over budget".into(), Tone::Err));
    let under = Some(("300 under budget".into(), Tone::Ok));
    div()
        .flex()
        .gap(tokens::SPACE_24)
        .child(stat("Oslo", "8,200", over, &c).flex_1())
        .child(stat("Bergen", "4,700", under, &c).flex_1())
        // docs: end
        .into_any_element()
}
