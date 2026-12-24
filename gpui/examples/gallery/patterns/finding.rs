use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use tilework_gpui::keys;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Hotels::new(window, cx)).into()),
    Sample::view("none", |window, cx| {
        let hotels = cx.new(|cx| Hotels::new(window, cx));
        let words = hotels.read(cx).words.clone();
        words.update(cx, |words, cx| words.set_value("Castle", window, cx));
        hotels.into()
    }),
];

// docs: example
const HOTELS: [(&str, &str); 4] = [
    ("Harbour House", "Bergen"),
    ("Old Mill", "Oslo"),
    ("Station Hotel", "Oslo"),
    ("The Lantern", "Bergen"),
];

struct Hotels {
    words: Entity<InputState>,
    city: Option<&'static str>,
}

impl Hotels {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let words = cx.new(|cx| InputState::new(window, cx).placeholder("Find a hotel by name"));
        cx.subscribe(&words, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        Self { words, city: None }
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.city = None;
        self.words.update(cx, |words, cx| words.set_value("", window, cx));
        cx.notify();
    }
}

impl Render for Hotels {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let words = self.words.read(cx).value().trim().to_lowercase();
        let found: Vec<_> = HOTELS
            .iter()
            .filter(|(name, city)| name.to_lowercase().contains(&words) && self.city.is_none_or(|only| only == *city))
            .collect();
        let chips = ["Oslo", "Bergen"].map(|city| {
            let on = self.city == Some(city);
            kit::chip(city, city, on, &c).on_click(cx.listener(move |hotels, _, _, cx| {
                hotels.city = (!on).then_some(city);
                cx.notify();
            }))
        });
        let count = match found.len() {
            1 => "1 hotel".to_owned(),
            n => format!("{n} hotels"),
        };
        let rows = found.iter().map(|(name, city)| {
            let row = kit::row(*name, &c)
                .aria_label(*name)
                .child(kit::lines(*name, None, &c))
                .child(kit::end(*city, c.fg_muted))
                .on_click(move |_, _, _| println!("open {name}"));
            kit::stop(row, &c, cx).into_any_element()
        });
        let list = if found.is_empty() {
            let clear = cx.listener(|hotels, _, window, cx| hotels.clear(window, cx));
            kit::empty("No hotel fits", &c).child(
                div()
                    .flex()
                    .justify_center()
                    .pb(tokens::SPACE_16)
                    .child(Button::new("clear", "Clear search and filters").on_click(clear)),
            )
        } else {
            kit::list(rows.collect(), kit::ROW_PAD, &c)
        };
        // The down arrow goes from the search to the first hotel.
        keys::over(div(), "Hotels", None)
            .flex()
            .flex_col()
            .gap(tokens::SPACE_12)
            .child(kit::search(&self.words, &c))
            .child(div().flex().gap(tokens::SPACE_8).children(chips))
            .child(kit::group(
                kit::section(count.clone(), &c).child(kit::tell("count", count)),
                list,
            ))
    }
}
// docs: end
