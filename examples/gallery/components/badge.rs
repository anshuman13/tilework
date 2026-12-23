use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("tones", tones)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let rows = vec![
        kit::row("messages", &c)
            .child(kit::lines("Messages", None, &c))
            .child(Badge::count(3))
            .into_any_element(),
        kit::row("offers", &c)
            .child(kit::lines("Offers", None, &c))
            .child(Badge::dot("New"))
            .into_any_element(),
    ];
    kit::list(rows, kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}

fn tones(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_12)
        .child(Badge::count(3))
        .child(Badge::count(3).tone(Tone::Info))
        .child(Badge::count(120).tone(Tone::Err))
        .child(Badge::dot("New"))
        .child(Badge::dot("Ready").tone(Tone::Ok))
        .child(Badge::dot("Late").tone(Tone::Warn))
        .into_any_element()
}
