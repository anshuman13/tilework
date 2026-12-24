use gpui_kit::*;
use tilework_gpui::avatars;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", |_, _| {
        // docs: example
        Avatar::new("Kim Berg")
            // docs: end
            .into_any_element()
    })
    .centred(),
    Sample::still("group", group).centred(),
    Sample::still("sizes", sizes).centred(),
];

fn group(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: group
    let people = ["Kim Berg", "Alex Moe", "Robin Dahl", "Sam Lie", "Noa Vik"].map(Avatar::new);
    avatars(people, 3, &c)
        // docs: end
        .into_any_element()
}

fn sizes(window: &mut Window, cx: &mut App) -> AnyElement {
    let face = window.use_keyed_state("face", cx, |_, _| {
        let face = image::RgbaImage::from_fn(64, 64, |x, y| image::Rgba([(x * 3) as u8, 120, (y * 3) as u8, 255]));
        std::sync::Arc::new(RenderImage::new([image::Frame::new(face)]))
    });
    let face = face.read(cx).clone();
    // docs: sizes
    let avatars = [Avatar::new("Robin Dahl").picture(face), Avatar::new("Kim Berg").small()];
    // docs: end
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_12)
        .children(avatars)
        .into_any_element()
}
