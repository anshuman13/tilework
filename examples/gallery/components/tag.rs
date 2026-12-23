use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| {
        cx.new(|_| Trip {
            tags: vec!["Family", "Winter"],
        })
        .into()
    })
    .centred(),
    Sample::still("pill", pill).narrow(),
    Sample::still("states", states).centred(),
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
        div().flex().gap(tokens::SPACE_8).children(tags)
    }
}
// docs: end

fn pill(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: pill
    let row = kit::row("train", &c)
        .child(kit::lines("Train to Oslo", None, &c))
        .child(kit::pill("Booked", c.ok));
    // docs: end
    kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c).into_any_element()
}

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: states
    let tags = [
        Tag::new("plain", "Family"),
        Tag::new("warn", "Almost full").tone(Tone::Warn),
        Tag::new("off", "Winter").on_remove(|_, _, _| {}).disabled(true),
    ];
    // docs: end
    div().flex().gap(tokens::SPACE_8).children(tags).into_any_element()
}
