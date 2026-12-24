use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| {
        cx.new(|_| Search {
            on: [true, false, false],
        })
        .into()
    })
    .centred(),
    Sample::still("states", states).centred(),
    Sample::still("list", list),
];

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

fn states(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: states
    div()
        .flex()
        .gap(tokens::SPACE_8)
        .child(kit::chip("on", "Direct", true, &c))
        .child(kit::chip("off", "Refundable", false, &c))
        // docs: end
        .into_any_element()
}

fn list(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: list
    let chips = div()
        .flex()
        .flex_wrap()
        .gap(tokens::SPACE_8)
        .child(kit::chip("direct", "Direct", true, &c))
        .child(kit::chip("bed", "With a bed", false, &c));
    let trains = [("08:25", "Direct, 6 h 40 min"), ("23:03", "Direct, 7 h 55 min")].map(|(time, about)| {
        kit::row(time, &c)
            .child(kit::lines(time, Some(about.into()), &c))
            .into_any_element()
    });
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_12)
        .child(chips)
        .child(kit::list(trains.into(), kit::ROW_PAD, &c))
        // docs: end
        .into_any_element()
}
