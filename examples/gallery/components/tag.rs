use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| {
        cx.new(|_| Trip {
            tags: vec!["Family", "Winter", "By train"],
        })
        .into()
    }),
    Sample::still("states", states),
    Sample::still("pill", pill),
];

// docs: example
struct Trip {
    tags: Vec<&'static str>,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tags = self.tags.iter().map(|name| {
            let name = *name;
            Tag::new(name, name).on_remove(cx.listener(move |trip, _, _, cx| {
                trip.tags.retain(|tag| *tag != name);
                cx.notify();
            }))
        });
        div().flex().flex_wrap().gap(tokens::SPACE_8).children(tags)
    }
}
// docs: end

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .gap(tokens::SPACE_8)
        .child(Tag::new("plain", "Family"))
        .child(Tag::new("ok", "Booked").tone(Tone::Ok))
        .child(Tag::new("warn", "Almost full").tone(Tone::Warn))
        .child(Tag::new("off", "Family").disabled(true).on_remove(|_, _, _| {}))
        .into_any_element()
}

fn pill(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: pill
    let rows = [("Train to Oslo", "Booked", c.ok), ("Hotel", "Not paid", c.warn)].map(|(name, state, color)| {
        kit::row(name, &c)
            .child(kit::lines(name, None, &c))
            .child(kit::pill(state, color))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}
