use gpui_kit::component::combobox::ComboboxState;
use gpui_kit::component::select::SearchableVec;
use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::select_state;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("one", one), Sample::still("several", several)];

fn one(window: &mut Window, cx: &mut App) -> AnyElement {
    let city = window.use_keyed_state("city", cx, |window, cx| {
        select_state(["Oslo", "Bergen", "Trondheim"], Some(1), window, cx)
    });
    let city = city.read(cx).clone();
    // docs: one
    let rooms = [
        Choice::new("Single").help("One bed, 14 m²"),
        Choice::new("Double").help("One wide bed, 20 m²"),
    ];
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_24)
        // A few short values, all in sight.
        .child(Field::new(
            "Show",
            Choices::segments("show", "Show", ["Day", "Week", "Month"], 1),
        ))
        // A few values that need a line each.
        .child(Field::new("Room", Choices::radio("room", "Room", rooms, 0)))
        // More values, of which only the chosen one matters.
        .child(Field::select("City", &city))
        // docs: end
        .into_any_element()
}

fn several(window: &mut Window, cx: &mut App) -> AnyElement {
    let stops = window.use_keyed_state("stops", cx, |window, cx| {
        let cities = ["Oslo", "Bergen", "Trondheim", "Tromsø"].map(SharedString::from);
        ComboboxState::new(SearchableVec::new(cities.to_vec()), vec![], window, cx)
            .multiple(true)
            .searchable(true)
    });
    // docs: several
    let extras = div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child(Checkbox::new("breakfast", "Breakfast", true))
        .child(Checkbox::new("late", "Late check-out", false));
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_24)
        .child(Field::new("Extras", extras))
        .child(Field::combobox("Stops", &stops).placeholder("Add cities"))
        // docs: end
        .into_any_element()
}
