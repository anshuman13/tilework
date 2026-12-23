use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Hotels::new(window, cx)).into()),
    Sample::view("none", |window, cx| cx.new(|cx| Hotels::new(window, cx)).into())
        .after(&[Act::Click(100., 14.), Act::Key("z")], 0.),
];

// docs: example
const PAGE: usize = 4;
const HOTELS: [(&str, &str); 9] = [
    ("Harbour House", "Bergen"),
    ("Old Mill", "Oslo"),
    ("Station Hotel", "Oslo"),
    ("North Light", "Tromsø"),
    ("The Lantern", "Bergen"),
    ("River Inn", "Trondheim"),
    ("Garden Rooms", "Oslo"),
    ("Fjord View", "Bergen"),
    ("The Attic", "Trondheim"),
];

struct Hotels {
    words: Entity<InputState>,
    city: Option<&'static str>,
    page: usize,
}

impl Hotels {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let words = cx.new(|cx| InputState::new(window, cx).placeholder("Find a hotel by name"));
        cx.subscribe(&words, |hotels, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                // Another list starts at its first page.
                hotels.page = 0;
                cx.notify();
            }
        })
        .detach();
        Self {
            words,
            city: None,
            page: 0,
        }
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.city = None;
        self.page = 0;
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
        let chips = ["Oslo", "Bergen", "Trondheim"].map(|city| {
            let on = self.city == Some(city);
            kit::chip(city, city, on, &c).on_click(cx.listener(move |hotels, _, _, cx| {
                hotels.city = (!on).then_some(city);
                hotels.page = 0;
                cx.notify();
            }))
        });
        let count = match found.len() {
            1 => "1 hotel".to_owned(),
            n => format!("{n} hotels"),
        };
        let rows = found.iter().skip(self.page * PAGE).take(PAGE).map(|(name, city)| {
            kit::row(*name, &c)
                .aria_label(*name)
                .child(kit::lines(*name, None, &c))
                .child(kit::end(*city, c.fg_muted))
                .into_any_element()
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
        let pages = found.len().div_ceil(PAGE);
        let turn = cx.listener(|hotels, page, _, cx| {
            hotels.page = *page;
            cx.notify();
        });
        let foot = (pages > 1).then(|| {
            div()
                .flex()
                .justify_center()
                .child(Pagination::new("pages", self.page, pages).on_pick(turn))
        });
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_12)
            .child(kit::search(&self.words, &c))
            .child(div().flex().gap(tokens::SPACE_8).children(chips))
            .child(kit::group(kit::section(count, &c), list))
            .children(foot)
    }
}
// docs: end
