use gpui_kit::*;
use tilework_gpui::menu::Entry;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).centred(),
    Sample::still("progress", progress).centred(),
    Sample::still("menu", menu)
        .after(&[Act::Click(30., 10.)], 220.)
        .centred(),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    div()
        .flex()
        .flex_wrap()
        .gap(tokens::SPACE_4)
        .child(Prop::new("state", "Booked").mark("mark-done", c.ok))
        .child(Prop::new("trip", "Lofoten").icon("hexagon"))
        .child(Prop::new("day", "3 May").icon("calendar"))
        // docs: end
        .into_any_element()
}

fn progress(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: progress
    let steps = [("0 of 4", 0.), ("1 of 4", 0.25), ("3 of 4", 0.75), ("4 of 4", 1.)];
    let chips = steps.map(|(text, part)| Prop::new(text, text).done(part));
    div()
        .flex()
        .flex_wrap()
        .gap(tokens::SPACE_4)
        .children(chips)
        // docs: end
        .into_any_element()
}

fn menu(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: menu
    let trips = ["Lofoten", "Copenhagen", "Visby"]
        .map(|trip| Entry::new(trip, "hexagon", move |_, _| println!("{trip}")).on(trip == "Lofoten"));
    let chip = Prop::new("chip", "Lofoten").icon("hexagon");
    SearchMenu::new("trips", chip, trips.into())
        .placeholder("Find a trip")
        // docs: end
        .into_any_element()
}
