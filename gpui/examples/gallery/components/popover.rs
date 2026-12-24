use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::{facts, popover};

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example)
        .after(&[Act::Click(30., 14.)], 170.)
        .centred(),
    Sample::view("settings", |_, cx| cx.new(|_| Map { on: [true, false] }).into())
        .after(&[Act::Click(30., 14.)], 170.)
        .centred(),
];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    let price = popover("price", Button::new("why", "4,200 in all"), |_, cx| {
        let c = Theme::of(cx).c;
        div()
            .w(px(220.))
            .child(facts([("Train", "1,400"), ("Hotel", "2,500"), ("Museum", "300")], &c))
    });
    // docs: end
    div().flex().child(price).into_any_element()
}

// docs: settings
struct Map {
    on: [bool; 2],
}

impl Render for Map {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let map = cx.entity();
        let on = self.on;
        let shown = popover("shown", Button::new("show", "Show on the map"), move |_, _| {
            let switches = ["Hotels", "Train stations"].into_iter().enumerate().map(|(i, name)| {
                let map = map.clone();
                Switch::new(name, name, on[i]).on_change(move |on, _, cx| {
                    map.update(cx, |map, cx| {
                        map.on[i] = *on;
                        cx.notify();
                    });
                })
            });
            div()
                .flex()
                .flex_col()
                .w(px(220.))
                .gap(tokens::SPACE_8)
                .children(switches)
        });
        div().flex().child(shown)
    }
}
// docs: end
