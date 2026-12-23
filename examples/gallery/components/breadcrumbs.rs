use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("long", long)];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    Breadcrumbs::new("path")
        .step("Trips", |_, _| println!("to all trips"))
        .step("Oslo", |_, _| println!("to Oslo"))
        .here("Hotel")
        // docs: end
        .into_any_element()
}

fn long(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .w(px(400.))
        .child(
            Breadcrumbs::new("long")
                .step("Trips", |_, _| {})
                .step("Oslo in the winter with everyone we know", |_, _| {})
                .step("Hotels that take groups of more than ten", |_, _| {})
                .here("Rooms"),
        )
        .into_any_element()
}
