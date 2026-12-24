use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::view("example", |_, cx| {
    cx.new(|_| Search {
        on: [true, false, false],
    })
    .into()
})
.centred()];

// docs: example
struct Search {
    on: [bool; 3],
}

impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let chips = ["Direct", "With a bed", "Refundable"].into_iter().enumerate();
        let chips = chips.map(|(i, name)| {
            kit::chip(i, name, self.on[i], &c).on_click(cx.listener(move |search, _, _, cx| {
                search.on[i] = !search.on[i];
                cx.notify();
            }))
        });
        div().flex().flex_wrap().gap(tokens::SPACE_8).children(chips)
    }
}
// docs: end
