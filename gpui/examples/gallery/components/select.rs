use gpui_kit::component::select::{SearchableVec, SelectState};
use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::select_state;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Trip::new(window, cx)).into())
        .after(&[Act::Click(200., 40.)], 195.)
        .narrow(),
    Sample::still("states", states).narrow(),
];

// docs: example
type Names = SearchableVec<SharedString>;

struct Trip {
    city: Entity<SelectState<Names>>,
}

impl Trip {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            city: select_state(["Oslo", "Bergen", "Trondheim"], Some(1), window, cx),
        }
    }
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::select("City", &self.city)
    }
}
// docs: end

fn states(window: &mut Window, cx: &mut App) -> AnyElement {
    let made = window.use_keyed_state("cities", cx, |window, cx| {
        [None, None, Some(0)].map(|at| select_state(["Oslo", "Bergen"], at, window, cx))
    });
    let [none, wrong, fixed] = made.read(cx).clone();
    // docs: states
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(Field::select("From", &none).placeholder("Choose a city"))
        .child(Field::select("To", &wrong).error(Some("Choose where to go")))
        .child(Field::select("Home", &fixed).disabled(true))
        // docs: end
        .into_any_element()
}
