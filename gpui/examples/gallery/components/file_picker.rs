use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("states", states)];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    FilePicker::new("tickets", "Choose tickets or drop them here")
        .help("PDF, up to 10 MB each")
        .many()
        .on_pick(|paths, _, _| println!("{} files", paths.len()))
        // docs: end
        .into_any_element()
}

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: states
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(FilePicker::new("wrong", "Choose a ticket or drop it here").error(Some("tickets.zip is not a PDF")))
        .child(
            FilePicker::new("off", "Choose a ticket or drop it here")
                .help("Book the trip first")
                .disabled(true),
        )
        // docs: end
        .into_any_element()
}
