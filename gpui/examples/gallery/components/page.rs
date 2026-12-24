use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("heading", heading)];

fn frame(h: f32, cx: &App) -> Div {
    let c = Theme::of(cx).c;
    div().h(px(h)).border_1().border_color(c.border).overflow_hidden()
}

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let side = kit::side(px(100.), &c).p(tokens::SPACE_12).child("Trips");
    let head = kit::title_bar("Trips", None, &c);
    let body = kit::body().child(kit::empty("No trips yet", &c));
    let page = kit::held(head, kit::page("trips", body));
    let window = kit::root(&c)
        .child(side)
        .child(div().flex_1().min_w_0().h_full().child(page));
    // docs: end
    frame(220., cx).child(window).into_any_element()
}

fn heading(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: heading
    let head = kit::heading("Reminders", Some("When the app tells you about a trip".into()), &c)
        .child(kit::action("reset", "Reset", "discard", &c));
    // docs: end
    head.into_any_element()
}
