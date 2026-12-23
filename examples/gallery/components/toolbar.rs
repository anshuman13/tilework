use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::toolbar;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::view("example", |_, cx| cx.new(|_| Map { pins: true }).into())];

// docs: example
struct Map {
    pins: bool,
}

impl Render for Map {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let pins = cx.listener(|map, _, _, cx| {
            map.pins = !map.pins;
            cx.notify();
        });
        toolbar("tools", "Map tools", &c)
            .child(IconButton::new("undo", "Undo", "discard"))
            .child(IconButton::new("refresh", "Reload", "refresh"))
            .child(Divider::new().upright())
            .child(
                IconButton::new("pins", "Show pins", "pinned")
                    .on(self.pins)
                    .on_click(pins),
            )
            .child(IconButton::new("zoom-in", "Zoom in", "add"))
            .child(IconButton::new("zoom-out", "Zoom out", "remove"))
            .child(div().flex_1())
            .child(Button::new("share", "Share"))
    }
}
// docs: end
