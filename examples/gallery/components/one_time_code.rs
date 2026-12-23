use gpui_kit::component::input::OtpState;
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| SignIn::new(window, cx)).into()).narrow(),
    Sample::still("states", states).narrow(),
];

// docs: example
struct SignIn {
    code: Entity<OtpState>,
}

impl SignIn {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            code: cx.new(|cx| OtpState::new(6, window, cx).default_value("493")),
        }
    }
}

impl Render for SignIn {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::code("Code", &self.code).help("From the message we sent you")
    }
}
// docs: end

fn states(window: &mut Window, cx: &mut App) -> AnyElement {
    let wrong = window.use_keyed_state("wrong", cx, |window, cx| {
        OtpState::new(6, window, cx).default_value("493020")
    });
    let off = window.use_keyed_state("off", cx, |window, cx| OtpState::new(6, window, cx));
    // docs: states
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(Field::code("Code", &wrong).error(Some("This code is too old. Ask for a new one.")))
        .child(Field::code("Code", &off).disabled(true))
        // docs: end
        .into_any_element()
}
