use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::still("first", first),
    Sample::still("none-found", none_found),
    Sample::still("loading", loading),
    Sample::still("again", again),
];

fn first(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: first
    let text = "Trips you plan stand here, the next one first.";
    kit::empty_state("calendar", "No trips yet", text, &c)
        .child(
            div()
                .pt(tokens::SPACE_8)
                .child(Button::new("plan", "Plan a trip").primary().icon("add")),
        )
        // docs: end
        .into_any_element()
}

fn none_found(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: none-found
    let clear = Button::new("clear", "Clear the filters").quiet();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(tokens::SPACE_8)
        .child(kit::empty("No trip in May is called \"Rome\"", &c).w_full())
        .child(clear)
        // docs: end
        .into_any_element()
}

fn loading(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: loading
    // The headers are known, so they stand there from the start.
    kit::group(kit::section("This week", &c), kit::loading("trips-loading", 3))
        // docs: end
        .into_any_element()
}

fn again(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: again
    // The rows are there already, so they stay while they are read again.
    let head = kit::section("This week", &c)
        .child(Spinner::new().size(tokens::ICON))
        .child("Updating…");
    let row = kit::row("oslo", &c).child(kit::lines("Oslo", Some("Friday to Sunday".into()), &c));
    kit::group(head, kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c))
        // docs: end
        .into_any_element()
}
