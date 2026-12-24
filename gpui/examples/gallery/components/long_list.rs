use gpui_kit::*;
use tilework_gpui::in_view::{self, LongList};
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::view("unlike", |_, cx| {
        cx.new(|_| Diary {
            list: LongList::default(),
        })
        .into()
    }),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let days = in_view::list_in_view(10_000, tokens::ROW_H, kit::ROW_PAD, None, &c, move |i, _, _| {
        kit::row(i, &c)
            .h(tokens::ROW_H)
            .child(kit::lines(format!("Day {}", i + 1), None, &c))
            .into_any_element()
    });
    let page = div().id("days").h(px(180.)).overflow_y_scroll().child(days);
    // docs: end
    framed(page, &c).into_any_element()
}

// The edge of the window that the list scrolls in.
fn framed(page: impl IntoElement, c: &Colors) -> Div {
    div().px(tokens::SPACE_16).border_1().border_color(c.border).child(page)
}

// docs: unlike
struct Diary {
    list: LongList,
}

impl Render for Diary {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        const N: usize = 10_000;
        // A key for each row, by which the list knows it again.
        self.list
            .set((0..N).map(|i| (format!("day-{i}"), None)).collect(), None);
        let rows = self.list.view(move |i, _, _| {
            let text = if i % 3 == 0 {
                "Snow.\nWe stayed in."
            } else {
                "Out all day."
            };
            let row = kit::still_row(i).child(text).into_any_element();
            let row = in_view::card_row(row, i == 0, i + 1 == N, Some(kit::ROW_PAD), &c);
            in_view::in_column(row, px(0.)).into_any_element()
        });
        framed(div().h(px(180.)).child(rows), &c)
    }
}
// docs: end
