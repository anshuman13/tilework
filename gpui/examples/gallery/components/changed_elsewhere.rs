use gpui_kit::component::input::TextareaState;
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("both", both)];

fn example(window: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let notes = window.use_keyed_state("notes", cx, |window, cx| {
        TextareaState::new(window, cx)
            .rows(2)
            .default_value("Call the hotel after lunch")
    });
    // docs: example
    let mine = kit::button("mine", "Keep mine", &c).on_click(|_, _, _| println!("mine"));
    let other = kit::button("other", "Use the other", &c).on_click(|_, _, _| println!("the other"));
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_4)
        .child(Field::area("Notes", &notes))
        .child(kit::changed("Call the hotel before noon", mine, other, &c))
        // docs: end
        .into_any_element()
}

fn both(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: both
    let here = ("Here, now", "Call the hotel after lunch");
    let there = ("On the phone, 14:02", "Call the hotel before noon");
    let buttons = div()
        .flex()
        .justify_end()
        .gap(tokens::SPACE_8)
        .child(Button::new("there", "Use the phone's"))
        .child(Button::new("here", "Keep this").primary());
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child(kit::versions(here, there, &c))
        .child(buttons)
        // docs: end
        .into_any_element()
}
