use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("under", under)];

fn frame(cx: &App) -> Div {
    let c = Theme::of(cx).c;
    div()
        .relative()
        .h(px(150.))
        .rounded(tokens::R_CARD)
        .border_1()
        .border_color(c.border)
}

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let undo = kit::action("undo", "Undo", "discard", &c).on_click(|_, _, _| println!("back again"));
    let close = kit::icon_button("close", "Close", "close", &c).tip("Close");
    let note = kit::note("Trip archived", c.fg, vec![undo, close], &c);
    // docs: end
    frame(cx).child(note).into_any_element()
}

fn under(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: under
    let page = kit::page("trips", kit::body().child(kit::empty("No trips this month", &c)));
    let retry = kit::button("retry", "Retry", &c).on_click(|_, _, _| println!("again"));
    let note = kit::note("Not saved: Not connected", c.err, vec![retry], &c);
    let page = kit::noted(page, Some(note));
    // docs: end
    frame(cx).child(page).into_any_element()
}
