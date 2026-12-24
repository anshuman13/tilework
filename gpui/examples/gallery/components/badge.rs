use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).narrow(),
    Sample::still("dot", dot).narrow(),
    Sample::still("tones", tones).centred(),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let row = kit::row("messages", &c)
        .child(kit::lines("Messages", None, &c))
        .child(Badge::count(3));
    // docs: end
    kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c).into_any_element()
}

fn dot(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: dot
    let row = kit::row("offers", &c)
        .child(kit::lines("Offers", None, &c))
        .child(Badge::dot("New"));
    // docs: end
    kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c).into_any_element()
}

fn tones(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: tones
    let badges = [
        Badge::count(3),
        Badge::count(3).tone(Tone::Info),
        Badge::count(120).tone(Tone::Err),
    ];
    // docs: end
    div().flex().gap(tokens::SPACE_12).children(badges).into_any_element()
}
