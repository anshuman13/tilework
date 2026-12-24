use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Plan { range: 1 }).into()).centred(),
    Sample::still("states", states).centred(),
];

// docs: example
struct Plan {
    range: usize,
}

impl Render for Plan {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Choices::segments("range", "Range", ["Day", "Week", "Month"], self.range).on_pick(cx.listener(
            |plan, at, _, cx| {
                plan.range = *at;
                cx.notify();
            },
        ))
    }
}
// docs: end

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: states
    let part = [
        Choice::new("Day"),
        Choice::new("Week"),
        Choice::new("Month").disabled(true),
    ];
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(tokens::SPACE_16)
        .child(Choices::segments("part", "Range", part, 0))
        .child(Choices::segments("whole", "Range", ["Day", "Week", "Month"], 0).disabled(true))
        // docs: end
        .into_any_element()
}
