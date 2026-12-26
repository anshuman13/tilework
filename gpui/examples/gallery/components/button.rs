use gpui_kit::*;
use tilework_gpui::menu::Entry;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).centred(),
    Sample::still("kinds", kinds).centred(),
    Sample::still("icon", icon).centred(),
    Sample::still("split", split).centred(),
    Sample::still("states", states).centred(),
    Sample::still("do", good).centred(),
    Sample::still("dont", bad).centred(),
];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    div()
        .flex()
        .gap(tokens::SPACE_8)
        .child(Button::new("cancel", "Cancel"))
        .child(
            Button::new("save", "Save")
                .primary()
                .on_click(|_, _, _| println!("saved")),
        )
        // docs: end
        .into_any_element()
}

fn kinds(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: kinds
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(tokens::SPACE_8)
        .child(Button::new("save", "Save").primary())
        .child(Button::new("share", "Copy link"))
        .child(Button::new("edit", "Edit").quiet())
        .child(Button::new("delete", "Delete").danger())
        // docs: end
        .into_any_element()
}

fn icon(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: icon
    div()
        .flex()
        .gap(tokens::SPACE_8)
        .child(Button::new("plan", "Plan a trip").primary().icon("add"))
        .child(Button::new("print", "Export").icon("file-pdf"))
        // docs: end
        .into_any_element()
}

fn split(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: split
    let others = vec![
        Entry::new("Hold for a day", "history", |_, _| println!("held")),
        Entry::new("Ask for a price", "mail", |_, _| println!("asked")),
    ];
    let book = Button::new("book", "Book now")
        .primary()
        .on_click(|_, _, _| println!("booked"))
        .others(others);
    let ways = vec![
        Entry::new("By train", "", |_, _| println!("train")).about("Seven hours, with a view"),
        Entry::new("By plane", "", |_, _| println!("plane")).about("One hour"),
    ];
    let add = Button::new("add", "Add a leg").icon("add").menu(ways);
    // docs: end
    div()
        .flex()
        .gap(tokens::SPACE_12)
        .child(book)
        .child(add)
        .into_any_element()
}

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: states
    div()
        .flex()
        .gap(tokens::SPACE_8)
        .child(Button::new("off", "Save").primary().disabled(true))
        .child(Button::new("saving", "Saving…").primary().loading(true))
        // docs: end
        .into_any_element()
}

fn good(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .gap(tokens::SPACE_8)
        .child(Button::new("cancel", "Cancel"))
        .child(Button::new("save", "Save trip").primary())
        .into_any_element()
}

fn bad(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .gap(tokens::SPACE_8)
        .child(Button::new("ok", "OK").primary())
        .child(Button::new("yes", "Yes").primary())
        .into_any_element()
}
