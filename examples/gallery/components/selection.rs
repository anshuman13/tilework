use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[Sample::view("example", |_, cx| cx.new(|_| Photos::default()).into())
    .after(&[Act::Click(80., 60.), Act::ShiftClick(80., 140.)], 0.)];

const PHOTOS: [&str; 5] = ["Harbour", "Opera", "Museum", "Forest", "Train"];

// docs: example
#[derive(Default)]
struct Photos {
    picked: Selection,
}

impl Render for Photos {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let rows = PHOTOS.iter().enumerate().map(|(at, name)| {
            let on = self.picked.has(at);
            let (first, last) = (at == 0, at + 1 == PHOTOS.len());
            let row = kit::still_row(("photo", at))
                .aria_selected(on)
                .cursor_pointer()
                .map(|d| {
                    if on {
                        d.bg(c.list_selected)
                    } else {
                        d.hover(|d| d.bg(c.card_hover))
                    }
                })
                .child(kit::lines(*name, None, &c))
                .on_click(cx.listener(move |photos, e: &ClickEvent, _, cx| {
                    photos.picked.click(at, e.modifiers());
                    cx.notify();
                }));
            kit::round_ends(row, first, last).into_any_element()
        });
        let count = match self.picked.len() {
            0 => "None picked".to_owned(),
            n => format!("{n} picked"),
        };
        kit::group(kit::section(count, &c), kit::list(rows.collect(), px(0.), &c))
    }
}
// docs: end
