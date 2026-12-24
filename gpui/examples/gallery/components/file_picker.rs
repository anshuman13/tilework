use gpui_kit::*;
use tilework_gpui::file_icon;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("chosen", chosen),
    Sample::still("states", states),
];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    FilePicker::new("tickets", "Choose tickets or drop them here")
        .help("PDF, up to 10 MB each")
        .many()
        .on_pick(|paths, _, _| println!("{} files", paths.len()))
        // docs: end
        .into_any_element()
}

fn chosen(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: chosen
    let picker = FilePicker::new("more", "Choose more tickets or drop them here")
        .help("PDF, up to 10 MB each")
        .many();
    let files = [("Train to Oslo.pdf", "1.2 MB"), ("Opera.pdf", "840 kB")].map(|(name, size)| {
        kit::still_row(name)
            .child(file_icon::icon(name, false, false))
            .child(kit::lines(name, None, &c))
            .child(kit::meta(size, c.fg_muted))
            .child(IconButton::new(name, format!("Remove {name}"), "close"))
            .into_any_element()
    });
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_12)
        .child(picker)
        .child(kit::list(files.into(), kit::ROW_PAD, &c))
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
