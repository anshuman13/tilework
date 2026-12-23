use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Note { pinned: true }).into()),
    Sample::still("tooltip", |_, _| {
        div()
            .flex()
            .child(IconButton::new("pin", "Pin to the top", "pinned"))
            .into_any_element()
    })
    .after(&[Act::Hover(14., 14.)], 100.),
    Sample::still("states", states),
    Sample::still("in-rows", in_rows).after(&[Act::Hover(200., 22.)], 0.),
];

// docs: example
struct Note {
    pinned: bool,
}

impl Render for Note {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pin = cx.listener(|note, _, _, cx| {
            note.pinned = !note.pinned;
            cx.notify();
        });
        div()
            .flex()
            .gap(tokens::SPACE_4)
            .child(IconButton::new("search", "Search", "search"))
            .child(IconButton::new("pin", "Pin", "pinned").on(self.pinned).on_click(pin))
    }
}
// docs: end

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .gap(tokens::SPACE_4)
        .child(IconButton::new("plain", "Pin", "pinned"))
        .child(IconButton::new("on", "Pin", "pinned").on(true))
        .child(IconButton::new("off", "Pin", "pinned").disabled(true))
        .into_any_element()
}

fn in_rows(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: in-rows
    let rows = ["Oslo", "Bergen"].map(|name| {
        kit::row(name, &c)
            .aria_label(name)
            .child(kit::lines(name, None, &c))
            .child(kit::hover_button("archive", "Archive", "archive", &c).tip("Archive"))
            .child(kit::icon_button("edit", "Edit", "edit", &c).tip("Edit"))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}
