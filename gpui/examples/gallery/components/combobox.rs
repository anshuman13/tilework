use gpui_kit::component::IndexPath;
use gpui_kit::component::combobox::ComboboxState;
use gpui_kit::component::select::SearchableVec;
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Trip::new(window, cx)).into())
        .after(&[Act::Click(200., 40.)], 250.)
        .narrow(),
    Sample::still("one", one).narrow(),
    Sample::still("states", states).narrow(),
];

// docs: example
type Names = SearchableVec<SharedString>;

struct Trip {
    stops: Entity<ComboboxState<Names>>,
}

impl Trip {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let cities = ["Oslo", "Bergen", "Trondheim", "Tromsø"];
        let cities = SearchableVec::new(cities.map(SharedString::from).to_vec());
        Self {
            stops: cx.new(|cx| {
                // Oslo and Trondheim are chosen already.
                let chosen = vec![IndexPath::new(0), IndexPath::new(2)];
                ComboboxState::new(cities, chosen, window, cx)
                    .multiple(true)
                    .searchable(true)
            }),
        }
    }
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::combobox("Stops", &self.stops).placeholder("Add cities")
    }
}
// docs: end

fn one(window: &mut Window, cx: &mut App) -> AnyElement {
    // docs: one
    let city = window.use_keyed_state("city", cx, |window, cx| {
        let cities = SearchableVec::new(["Oslo", "Bergen", "Tromsø"].map(SharedString::from).to_vec());
        ComboboxState::new(cities, vec![IndexPath::new(1)], window, cx).searchable(true)
    });
    Field::combobox("Starts in", &city)
        // docs: end
        .into_any_element()
}

fn states(window: &mut Window, cx: &mut App) -> AnyElement {
    let list = || SearchableVec::new(vec![SharedString::from("Oslo"), "Bergen".into()]);
    let wrong = window.use_keyed_state("wrong", cx, |window, cx| ComboboxState::new(list(), vec![], window, cx));
    let fixed = window.use_keyed_state("fixed", cx, |window, cx| ComboboxState::new(list(), vec![], window, cx));
    // docs: states
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(Field::combobox("Stops", &wrong).error(Some("Add at least one stop")))
        .child(Field::combobox("Stops", &fixed).disabled(true))
        // docs: end
        .into_any_element()
}
