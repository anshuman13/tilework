use gpui_kit::component::input::InputState;
use gpui_kit::*;
use tilework_gpui::popover;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::still("field", field).narrow(),
    Sample::still("concept", concept)
        .after(&[Act::Click(60., 14.)], 190.)
        .centred(),
];

fn field(window: &mut Window, cx: &mut App) -> AnyElement {
    let code = window.use_keyed_state("code", cx, |window, cx| {
        InputState::new(window, cx).placeholder("ABC-1234")
    });
    // docs: field
    Field::text("Booking code", &code)
        .help("In the email from the hotel, on the first line")
        // docs: end
        .into_any_element()
}

fn concept(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: concept
    let what = Button::new("what", "What is a shared trip?").quiet().icon("question");
    let help = popover("help", what, |_, cx| {
        let c = Theme::of(cx).c;
        div()
            .w(px(280.))
            .flex()
            .flex_col()
            .gap(tokens::SPACE_8)
            .child("Everyone you invite can change the plan. Only you can delete it.")
            .child(
                div()
                    .flex()
                    .text_color(c.accent)
                    .child(Link::new("more", "Read about sharing").url("https://example.com/sharing")),
            )
    });
    // docs: end
    div().flex().child(help).into_any_element()
}
