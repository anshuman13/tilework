use gpui_kit::component::time_field::{HourCycle, TimeFieldState};
use gpui_kit::*;
use jiff::civil::time;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Stay::new(window, cx)).into()).after(&[Act::Key("tab")], 0.),
    Sample::still("states", states),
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
        Field::time("Check in", &self.check_in).help("The desk is open until 22:00")
    }
}
// docs: end

fn states(window: &mut Window, cx: &mut App) -> AnyElement {
    // docs: states
    let wake = window.use_keyed_state("wake", cx, |window, cx| {
        TimeFieldState::new(window, cx).hour_cycle(HourCycle::H12)
    });
    let field = Field::time("Wake me", &wake);
    // docs: end
    let at = |hour| {
        move |window: &mut Window, cx: &mut Context<TimeFieldState>| {
            let mut state = TimeFieldState::new(window, cx);
            state.set_time(time(hour, 0, 0, 0), window, cx);
            state
        }
    };
    let wrong = window.use_keyed_state("wrong", cx, at(16));
    let fixed = window.use_keyed_state("fixed", cx, at(11));
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(field)
        .child(Field::time("Dinner", &wrong).error(Some("The kitchen opens at 17:00")))
        .child(Field::time("Check out", &fixed).disabled(true))
        .into_any_element()
}
