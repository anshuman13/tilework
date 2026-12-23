use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[Sample::view("example", |_, cx| {
    cx.new(|_| Trips {
        open: false,
        mine: true,
    })
    .into()
})
.after(&[Act::Click(30., 14.)], 300.)];

// docs: example
struct Trips {
    open: bool,
    mine: bool,
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let show = |open: bool| {
            cx.listener(move |trips, _: &ClickEvent, _, cx| {
                trips.open = open;
                cx.notify();
            })
        };
        let sheet = self.open.then(|| {
            let mine = cx.listener(|trips, on, _, cx| {
                trips.mine = *on;
                cx.notify();
            });
            Modal::new("filters", "Filters", show(false))
                .side()
                .width(px(300.))
                .child(Switch::new("mine", "Only mine", self.mine).on_change(mine))
                .button(Button::new("done", "Done").primary().on_click(show(false)))
        });
        div()
            .flex()
            .child(Button::new("filter", "Filters").on_click(show(true)))
            .children(sheet)
    }
}
// docs: end
