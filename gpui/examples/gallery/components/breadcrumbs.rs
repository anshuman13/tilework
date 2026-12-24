use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).centred(),
    Sample::still("long", long).narrow(),
    Sample::still("menu", menu)
        .after(&[Act::Click(10., 10.)], 150.)
        .narrow(),
];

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
    // docs: long
    Breadcrumbs::new("long")
        .step("Trips", |_, _| println!("to all trips"))
        .step("Oslo in the winter with everyone we know", |_, _| println!("to Oslo"))
        .here("Hotel")
        // docs: end
        .into_any_element()
}

fn menu(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: menu
    [
        "Norway",
        "Oslo in the winter",
        "Places to stay",
        "Hotels at the harbour",
    ]
    .into_iter()
    .fold(Breadcrumbs::new("deep"), |path, name| {
        path.step(name, move |_, _| println!("to {name}"))
    })
    .here("Harbour House")
    // docs: end
    .into_any_element()
}
