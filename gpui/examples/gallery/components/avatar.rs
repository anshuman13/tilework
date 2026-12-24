use gpui_kit::*;
use tilework_gpui::avatars;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", |_, _| {
        // docs: example
        div()
            .flex()
            .items_center()
            .gap(tokens::SPACE_8)
            .child(Avatar::new("Kim Berg"))
            .child("Kim Berg")
            // docs: end
            .into_any_element()
    })
    .centred(),
    Sample::still("group", group).centred(),
    Sample::still("sizes", sizes),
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
        // A drawn head and shoulders. gpui wants blue first.
        let face = image::RgbaImage::from_fn(64, 64, |x, y| {
            let within = |cx: i32, cy: i32, r: i32| (x as i32 - cx).pow(2) + (y as i32 - cy).pow(2) < r * r;
            image::Rgba(match () {
                () if within(32, 27, 11) => [150, 190, 235, 255],
                () if within(32, 22, 14) => [40, 60, 90, 255],
                () if within(32, 64, 23) => [120, 90, 40, 255],
                () => [215, 225, 190, 255],
            })
        });
        std::sync::Arc::new(RenderImage::new([image::Frame::new(face)]))
    });
    let face = face.read(cx).clone();
    let c = Theme::of(cx).c;
    // docs: sizes
    let robin = kit::row("robin", &c)
        .child(Avatar::new("Robin Dahl").picture(face))
        .child(kit::lines("Robin Dahl", Some("Made the trip".into()), &c));
    let kim = kit::row("kim", &c)
        .child(Avatar::new("Kim Berg").small())
        .child(kit::lines("Kim Berg", None, &c));
    // docs: end
    kit::list(vec![robin.into_any_element(), kim.into_any_element()], kit::ROW_PAD, &c).into_any_element()
}
