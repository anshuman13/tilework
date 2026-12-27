use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Bookings { open: true }).into()),
    Sample::still("tinted", tinted),
];

// docs: example
struct Bookings {
    open: bool,
}

impl Render for Bookings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let head = GroupHeader::new("booked", "Booked")
            .mark("mark-done", c.ok)
            .count(2)
            .on_add("New booking", |_, _, _| println!("new"))
            .on_fold(
                self.open,
                cx.listener(|bookings, _, _, cx| {
                    bookings.open = !bookings.open;
                    cx.notify();
                }),
            );
        let rows = ["Night train to Bodø", "Cabin in Reine"].map(|name| {
            kit::row(name, &c)
                .min_h(tokens::H_LIST)
                .rounded(tokens::R_CONTROL)
                .child(kit::lines(name, None, &c))
        });
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_2)
            .child(head)
            .children(rows.into_iter().filter(|_| self.open))
    }
}
// docs: end

fn tinted(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: tinted
    GroupHeader::new("asks", "Waits for you")
        .mark("mark-question", c.warn)
        .count(1)
        .tinted()
        // docs: end
        .into_any_element()
}
