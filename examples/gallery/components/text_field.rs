use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Form::new(window, cx)).into()),
    Sample::still("states", states),
    Sample::still("parts", parts),
];

// docs: example
struct Form {
    name: Entity<InputState>,
    wrong: bool,
}

impl Form {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("Weekend in Oslo"));
        // The error goes while the user corrects it.
        cx.subscribe(&name, |form, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                form.wrong = false;
                cx.notify();
            }
        })
        .detach();
        Self { name, wrong: false }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        self.wrong = self.name.read(cx).value().is_empty();
        cx.notify();
    }
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = Field::text("Name", &self.name)
            .required()
            .help("Shown in the list of trips")
            .error(self.wrong.then_some("Give the trip a name"));
        let save = Button::new("save", "Save")
            .primary()
            .on_click(cx.listener(|form, _, _, cx| form.save(cx)));
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_16)
            .child(name)
            .child(div().flex().child(save))
    }
}
// docs: end

// A state that is kept while the sample shows.
fn text(id: &'static str, value: &'static str, window: &mut Window, cx: &mut App) -> Entity<InputState> {
    window
        .use_keyed_state(id, cx, |window, cx| {
            cx.new(|cx| InputState::new(window, cx).default_value(value))
        })
        .read(cx)
        .clone()
}

fn states(window: &mut Window, cx: &mut App) -> AnyElement {
    let name = text("name", "Weekend in Oslo", window, cx);
    let email = text("email", "kim@", window, cx);
    let kind = text("kind", "City break", window, cx);
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(Field::text("Name", &name).required().help("Shown in the list of trips"))
        .child(Field::text("Email", &email).error(Some("This is not a whole address")))
        .child(Field::text("Kind", &kind).disabled(true))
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
