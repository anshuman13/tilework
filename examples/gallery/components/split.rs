use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::split;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("end", end),
    Sample::still("down", down),
];

fn frame(content: impl IntoElement, cx: &App) -> AnyElement {
    let c = Theme::of(cx).c;
    div()
        .h(px(200.))
        .border_1()
        .border_color(c.border)
        .child(content)
        .into_any_element()
}

fn pane(text: &'static str) -> Div {
    div().size_full().p(tokens::SPACE_16).child(text)
}

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    // docs: example
    let panes = split("panes", pane("The list"), pane("The trip"))
        .size(px(200.))
        .within(px(140.), px(320.))
        .on_resize(|size, _, _| println!("keep {size}"));
    // docs: end
    frame(panes, cx)
}

fn end(_: &mut Window, cx: &mut App) -> AnyElement {
    // docs: end-pane
    let panes = split("details", pane("Details"), pane("The map"))
        .size(px(180.))
        .at_end();
    // docs: end
    frame(panes, cx)
}

fn down(_: &mut Window, cx: &mut App) -> AnyElement {
    // docs: down
    let panes = split("log", pane("What happened"), pane("The trip"))
        .size(px(80.))
        .within(px(60.), px(140.))
        .down()
        .at_end();
    // docs: end
    frame(panes, cx)
}
