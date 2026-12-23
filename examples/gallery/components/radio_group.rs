use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Room { size: 0 }).into()),
    Sample::still("disabled", |_, _| {
        Choices::radio("room", "Room", ["Single", "Double"], 0)
            .disabled(true)
            .into_any_element()
    }),
];

// docs: example
struct Room {
    size: usize,
}

impl Render for Room {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = [
            Choice::new("Single").help("One bed, 14 m²"),
            Choice::new("Double").help("One wide bed, 20 m²"),
            Choice::new("Family").help("Sold out").disabled(true),
        ];
        let radio = Choices::radio("room", "Room", sizes, self.size).on_pick(cx.listener(|room, at, _, cx| {
            room.size = *at;
            cx.notify();
        }));
        Field::new("Room", radio)
    }
}
// docs: end
