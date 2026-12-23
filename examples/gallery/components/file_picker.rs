use std::path::PathBuf;

use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Booking { tickets: vec![] }).into()),
    Sample::still("states", states),
];

// docs: example
struct Booking {
    tickets: Vec<PathBuf>,
}

impl Render for Booking {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let booking = cx.entity();
        let names = self.tickets.iter().filter_map(|path| path.file_name());
        let tags = names.enumerate().map(|(i, name)| {
            let take = cx.listener(move |booking, _, _, cx| {
                booking.tickets.remove(i);
                cx.notify();
            });
            Tag::new(i, name.to_string_lossy().into_owned()).on_remove(take)
        });
        let tags = div().flex().flex_wrap().gap(tokens::SPACE_8).children(tags);
        let picker = FilePicker::new("tickets", "Choose tickets or drop them here")
            .help("PDF, up to 10 MB each")
            .many()
            .on_pick(move |paths, _, cx| {
                booking.update(cx, |booking, cx| {
                    booking.tickets.extend_from_slice(paths);
                    cx.notify();
                });
            });
        div().flex().flex_col().gap(tokens::SPACE_12).child(picker).child(tags)
    }
}
// docs: end

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(FilePicker::new("photos", "Choose a folder with photos or drop it here").folders())
        .child(FilePicker::new("wrong", "Choose a ticket or drop it here").error(Some("tickets.zip is not a PDF")))
        .child(
            FilePicker::new("off", "Choose a ticket or drop it here")
                .help("Book the trip first")
                .disabled(true),
        )
        .into_any_element()
}
