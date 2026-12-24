use gpui_kit::component::input::InputState;
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Form::new(window, cx)).into()).narrow(),
    Sample::still("parts", parts).narrow(),
    Sample::still("password", password).narrow(),
    Sample::still("states", states).narrow(),
];

// docs: example
struct Form {
    name: Entity<InputState>,
}

impl Form {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Weekend in Oslo")),
        }
    }
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::text("Name", &self.name).help("Shown in the list of trips")
    }
}
// docs: end

// A state that is kept while the sample shows.
fn text(id: &'static str, value: &'static str, window: &mut Window, cx: &mut App) -> Entity<InputState> {
    window.use_keyed_state(id, cx, |window, cx| InputState::new(window, cx).default_value(value))
}

fn states(window: &mut Window, cx: &mut App) -> AnyElement {
    let name = text("name", "Weekend in Oslo", window, cx);
    let email = text("email", "kim@", window, cx);
    let kind = text("kind", "City break", window, cx);
    // docs: states
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(Field::text("Name", &name).required())
        .child(Field::text("Email", &email).error(Some("This is not a whole address")))
        .child(Field::text("Kind", &kind).disabled(true))
        // docs: end
        .into_any_element()
}

fn password(window: &mut Window, cx: &mut App) -> AnyElement {
    // docs: password
    let secret = window.use_keyed_state("secret", cx, |window, cx| {
        InputState::new(window, cx).masked(true).default_value("night train")
    });
    Field::text("Password", &secret)
        .help("At least 10 characters")
        // docs: end
        .into_any_element()
}

fn parts(window: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let site = text("site", "example.com", window, cx);
    let weight = text("weight", "12", window, cx);
    // docs: parts
    let globe = kit::icon("globe", tokens::ICON, c.fg_muted);
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(Field::text("Website", &site).prefix(globe))
        .child(Field::text("Weight", &weight).suffix("kg"))
        // docs: end
        .into_any_element()
}
