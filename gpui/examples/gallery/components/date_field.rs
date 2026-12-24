use gpui_kit::component::date_picker::DatePickerState;
use gpui_kit::*;
use jiff::civil::date;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Trip::new(window, cx)).into())
        .after(&[Act::Click(100., 40.)], 355.)
        .narrow(),
    Sample::still("range", range)
        .after(&[Act::Click(100., 40.)], 355.)
        .narrow(),
    Sample::still("states", states).narrow(),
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

fn range(window: &mut Window, cx: &mut App) -> AnyElement {
    // docs: range
    let stay = window.use_keyed_state("stay", cx, |window, cx| {
        let mut state = DatePickerState::range(window, cx).date_format("%-d %b %Y");
        state.set_date((date(2027, 5, 14), date(2027, 5, 18)), window, cx);
        state
    });
    Field::date("Stay", &stay)
        .placeholder("From and to")
        // docs: end
        .into_any_element()
}

fn states(window: &mut Window, cx: &mut App) -> AnyElement {
    let wrong = window.use_keyed_state("wrong", cx, DatePickerState::new);
    let fixed = window.use_keyed_state("fixed", cx, DatePickerState::new);
    // docs: states
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(Field::date("Leaves", &wrong).error(Some("Choose the day you leave")))
        .child(Field::date("Comes back", &fixed).disabled(true))
        // docs: end
        .into_any_element()
}
