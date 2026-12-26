use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("under", under),
    Sample::still("lines", lines),
];

fn frame(cx: &App) -> Div {
    let c = Theme::of(cx).c;
    div()
        .relative()
        .h(px(200.))
        .overflow_hidden()
        .rounded(tokens::R_CARD)
        .border_1()
        .border_color(c.border)
}

fn trips(c: &Colors) -> Div {
    let trips =
        ["Oslo", "Bergen", "Tromsø"].map(|name| kit::row(name, c).child(kit::lines(name, None, c)).into_any_element());
    kit::list(trips.into(), kit::ROW_PAD, c)
}

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let undo = kit::action("undo", "Undo", "discard", &c).on_click(|_, _, _| println!("back again"));
    let close = kit::icon_button("close", "Close", "close", &c).tip("Close");
    let note = kit::note("Trip archived", c.fg, vec![undo, close], &c);
    // docs: end
    frame(cx)
        .child(div().p(tokens::SPACE_16).child(trips(&c)))
        .child(note)
        .into_any_element()
}

fn under(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: under
    let page = kit::page("trips", kit::body().child(trips(&c)));
    let retry = kit::button("retry", "Retry", &c).on_click(|_, _, _| println!("again"));
    let note = kit::note("Not saved: Not connected", c.err, vec![retry], &c);
    let page = kit::noted(page, Some(note));
    // docs: end
    frame(cx).child(page).into_any_element()
}

fn lines(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: lines
    let notice = kit::notice(&c)
        .child("3 trips are hidden")
        .child(div().flex_1())
        .child(Button::new("show", "Show"));
    div()
        .flex()
        .flex_col()
        .child(notice)
        .child(kit::hint_line("Only you see these trips", &c))
        .child(kit::error_line("Bergen ends before it starts", &c))
        // docs: end
        .into_any_element()
}
