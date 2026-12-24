use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[Sample::view("example", |_, cx| {
    cx.new(|_| Trips {
        open: false,
        mine: true,
        size: 1,
    })
    .into()
})
.after(&[Act::Click(30., 14.)], 340.)];

// docs: example
struct Trips {
    open: bool,
    mine: bool,
    size: usize,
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
            let size = cx.listener(|trips, at: &usize, _, cx| {
                trips.size = *at;
                cx.notify();
            });
            let sizes = Choices::radio("size", "Length", ["Any", "A weekend", "A week or more"], self.size);
            let hotel = Checkbox::new("hotel", "With a hotel", true);
            let filters = div()
                .flex()
                .flex_col()
                .gap(tokens::SPACE_16)
                .child(Switch::new("mine", "Only mine", self.mine).on_change(mine))
                .child(Field::new("Length", sizes.on_pick(size)))
                .child(hotel);
            Modal::new("filters", "Filters", show(false))
                .side()
                .width(px(300.))
                .child(filters)
                .button(Button::new("done", "Done").primary().on_click(show(false)))
        });
        let c = Theme::of(cx).c;
        let trips = ["Oslo", "Bergen", "Tromsø"]
            .map(|name| kit::row(name, &c).child(kit::lines(name, None, &c)).into_any_element());
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(tokens::SPACE_16)
            .child(Button::new("filter", "Filters").on_click(show(true)))
            .child(kit::list(trips.into(), kit::ROW_PAD, &c).w_full())
            .children(sheet)
    }
}
// docs: end
