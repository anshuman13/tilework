use gpui_kit::component::date_picker::DatePickerState;
use gpui_kit::*;
use jiff::civil::date;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Trip::new(window, cx)).into())
        .after(&[Act::Click(100., 40.)], 355.),
    Sample::still("states", states),
];

// docs: example
struct Trip {
    leaves: Entity<DatePickerState>,
}

impl Trip {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            leaves: cx.new(|cx| {
                let mut state = DatePickerState::new(window, cx).date_format("%-d %b %Y");
                state.set_date(date(2027, 5, 14), window, cx);
                state
            }),
        }
    }
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::date("Leaves", &self.leaves)
    }
}
// docs: end

fn states(window: &mut Window, cx: &mut App) -> AnyElement {
    // docs: states
    // A period: the first and the last day.
    let stay = window.use_keyed_state("stay", cx, DatePickerState::range);
    let field = Field::date("Stay", &stay).placeholder("From and to");
    // docs: end
    let wrong = window.use_keyed_state("wrong", cx, DatePickerState::new);
    let fixed = window.use_keyed_state("fixed", cx, DatePickerState::new);
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(field)
        .child(Field::date("Leaves", &wrong).error(Some("Choose the day you leave")))
        .child(Field::date("Comes back", &fixed).disabled(true))
        .into_any_element()
}
