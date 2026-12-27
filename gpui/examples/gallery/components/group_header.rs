use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Bookings { open: true }).into()),
    Sample::still("tinted", tinted),
    Sample::still("folded", folded).after(&[Act::Hover(200., 18.)], 0.),
];

// docs: example
struct Bookings {
    open: bool,
}

impl Render for Bookings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let head = GroupHeader::new("booked", "Booked")
            .mark("mark-done", c.mark_done)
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

fn folded(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: folded
    let states = [
        ("Under way", "mark-half", c.mark_going, 2),
        ("Waiting", "mark-empty", c.fg_muted, 5),
        ("Done", "mark-done", c.mark_done, 3),
    ];
    let heads = states.map(|(name, mark, color, n)| {
        GroupHeader::new(name, name)
            .mark(mark, color)
            .count(n)
            .tinted()
            .on_fold(false, |_, _, _| println!("open"))
    });
    // docs: end
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_2)
        .children(heads)
        .into_any_element()
}
