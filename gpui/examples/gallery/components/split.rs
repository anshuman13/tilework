use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::split;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).after(&[Act::Hover(141., 150.)], 0.),
    Sample::still("end", end),
    Sample::still("down", down),
];

fn frame(h: f32, content: impl IntoElement, cx: &App) -> AnyElement {
    let c = Theme::of(cx).c;
    div()
        .h(px(h))
        .border_1()
        .border_color(c.border)
        .child(content)
        .into_any_element()
}

fn trips(cx: &App) -> Div {
    let c = Theme::of(cx).c;
    let rows = [("Oslo", true), ("Bergen", false), ("Tromsø", false)].map(|(name, on)| {
        kit::row(name, &c)
            .rounded(tokens::R_ROW)
            .when(on, |d| d.bg(c.list_selected))
            .child(kit::lines(name, None, &c))
    });
    div().size_full().p(tokens::SPACE_8).children(rows)
}

fn oslo(cx: &App) -> Div {
    let c = Theme::of(cx).c;
    let plan = [("Night train", "Friday at 23:03"), ("Opera", "Saturday at 18:00")]
        .map(|(what, when)| div().flex().child(kit::lines(what, Some(when.into()), &c)));
    div()
        .flex()
        .flex_col()
        .size_full()
        .p(tokens::SPACE_16)
        .gap(tokens::SPACE_12)
        .child(kit::heading("Oslo", None, &c))
        .children(plan)
}

fn hotel(cx: &App) -> Div {
    let c = Theme::of(cx).c;
    let hotel = [
        ("Harbour House", "From 15:00 on Saturday"),
        ("Breakfast", "7:00 to 10:00"),
    ]
    .map(|(what, when)| div().flex().child(kit::lines(what, Some(when.into()), &c)));
    div()
        .flex()
        .flex_col()
        .size_full()
        .p(tokens::SPACE_16)
        .gap(tokens::SPACE_12)
        .child(kit::heading("Hotel", None, &c))
        .children(hotel)
}

fn log() -> Div {
    let log = [
        Moment::new("Hotel booked").when("11:30"),
        Moment::new("Trip made").when("Monday"),
    ];
    div().size_full().p(tokens::SPACE_16).child(Timeline::new(log))
}

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    // docs: example
    let panes = split("panes", trips(cx), oslo(cx))
        .size(px(140.))
        .within(px(100.), px(320.));
    // docs: end
    frame(220., panes, cx)
}

fn end(_: &mut Window, cx: &mut App) -> AnyElement {
    // docs: end-pane
    let panes = split("details", hotel(cx), oslo(cx))
        .size(px(240.))
        .within(px(200.), px(320.))
        .at_end();
    // docs: end
    frame(220., panes, cx)
}

fn down(_: &mut Window, cx: &mut App) -> AnyElement {
    // docs: down
    let panes = split("log", log(), oslo(cx))
        .size(px(100.))
        .within(px(80.), px(160.))
        .down()
        .at_end();
    // docs: end
    frame(280., panes, cx)
}
