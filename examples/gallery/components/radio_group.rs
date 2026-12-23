use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Room { size: 0 }).into()).centred(),
    Sample::still("help", help).centred(),
    Sample::still("states", states).centred(),
];

// docs: example
struct Room {
    size: usize,
}

impl Render for Room {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Choices::radio("room", "Room", ["Single", "Double", "Family"], self.size).on_pick(cx.listener(
            |room, at, _, cx| {
                room.size = *at;
                cx.notify();
            },
        ));
        Field::new("Room", sizes)
    }
}
// docs: end

fn help(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: help
    let sizes = [
        Choice::new("Single").help("One bed, 14 m²"),
        Choice::new("Double").help("One wide bed, 20 m²"),
    ];
    Field::new("Room", Choices::radio("beds", "Room", sizes, 0))
        // docs: end
        .into_any_element()
}

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: states
    let sizes = [
        Choice::new("Single"),
        Choice::new("Family").help("Sold out").disabled(true),
    ];
    Field::new("Room", Choices::radio("left", "Room", sizes, 0))
        // docs: end
        .into_any_element()
}
