use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::select_state;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::still("one", one).narrow(),
    Sample::still("several", several).narrow(),
];

fn one(window: &mut Window, cx: &mut App) -> AnyElement {
    let city = window.use_keyed_state("city", cx, |window, cx| {
        select_state(["Oslo", "Bergen", "Trondheim"], Some(1), window, cx)
    });
    let city = city.read(cx).clone();
    // docs: one
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_24)
        // A few short values, all in sight.
        .child(Field::new(
            "Show",
            Choices::segments("show", "Show", ["Day", "Week", "Month"], 1),
        ))
        // More values, of which only the chosen one matters.
        .child(Field::select("City", &city))
        // docs: end
        .into_any_element()
}

fn several(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: several
    let extras = div()
        .id("extras")
        .role(Role::Group)
        .aria_label("Extras")
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child(Checkbox::new("breakfast", "Breakfast", true))
        .child(Checkbox::new("late", "Late check-out", false));
    Field::new("Extras", extras)
        // docs: end
        .into_any_element()
}
