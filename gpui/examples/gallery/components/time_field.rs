use gpui_kit::component::time_field::{HourCycle, TimeFieldState};
use gpui_kit::*;
use jiff::civil::time;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Stay::new(window, cx)).into())
        .after(&[Act::Key("tab")], 0.)
        .narrow(),
    Sample::still("half-day", half_day).narrow(),
    Sample::still("states", states).narrow(),
];

// docs: example
struct Stay {
    check_in: Entity<TimeFieldState>,
}

impl Stay {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            check_in: cx.new(|cx| {
                let mut state = TimeFieldState::new(window, cx);
                state.set_time(time(15, 30, 0, 0), window, cx);
                state
            }),
        }
    }
}

impl Render for Stay {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::time("Check in", &self.check_in)
    }
}
// docs: end

fn half_day(window: &mut Window, cx: &mut App) -> AnyElement {
    // docs: half-day
    let wake = window.use_keyed_state("wake", cx, |window, cx| {
        let mut state = TimeFieldState::new(window, cx).hour_cycle(HourCycle::H12);
        state.set_time(time(7, 0, 0, 0), window, cx);
        state
    });
    Field::time("Wake me", &wake)
        // docs: end
        .into_any_element()
}

fn states(window: &mut Window, cx: &mut App) -> AnyElement {
    let at = |hour| {
        move |window: &mut Window, cx: &mut Context<TimeFieldState>| {
            let mut state = TimeFieldState::new(window, cx);
            state.set_time(time(hour, 0, 0, 0), window, cx);
            state
        }
    };
    let wrong = window.use_keyed_state("wrong", cx, at(16));
    let fixed = window.use_keyed_state("fixed", cx, at(11));
    // docs: states
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(Field::time("Dinner", &wrong).error(Some("The kitchen opens at 17:00")))
        .child(Field::time("Check out", &fixed).disabled(true))
        // docs: end
        .into_any_element()
}
