use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::{keys, nav};

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Trips::default()).into()),
    Sample::still("link", link),
    Sample::still("button", button).centred(),
];

const CITIES: [&str; 5] = ["Oslo", "Bergen", "Trondheim", "Tromsø", "Bodø"];

// docs: example
#[derive(Default)]
struct Trips {
    all: bool,
    scroll: ScrollHandle,
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let n = if self.all { CITIES.len() } else { 3 };
        let mut rows: Vec<_> = CITIES[..n]
            .iter()
            .map(|city| {
                let row = kit::row(*city, &c)
                    .aria_label(*city)
                    .child(kit::icon("home", px(18.), c.fg_muted))
                    .child(*city)
                    .on_click(move |_, _, _| println!("{city}"));
                kit::stop(row, &c, cx).into_any_element()
            })
            .collect();
        if !self.all {
            let show = cx.listener(move |trips, _, window, cx| {
                trips.all = true;
                keys::go(CITIES[n], &trips.scroll, window, cx);
                cx.notify();
            });
            rows.push(kit::show_all("all", CITIES.len(), &c).on_click(show).into_any_element());
        }
        let page = div().id("trips").overflow_y_scroll().track_scroll(&self.scroll);
        keys::over(
            page.child(kit::list(rows, kit::LEAD_INSET, &c)),
            "Trips",
            Some(&self.scroll),
        )
    }
}
// docs: end

fn link(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: link
    let oslo = kit::row("oslo", &c).child("Oslo").into_any_element();
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(tokens::SPACE_8)
        .child(kit::list(vec![oslo], kit::ROW_PAD, &c).w_full())
        .child(kit::more_link("archive", "12 more in the archive", &c))
        // docs: end
        .into_any_element()
}

fn button(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: button
    div()
        .child(nav::load_more("more", "Load more", false, |_, _, _| {
            println!("next rows")
        }))
        .child(nav::load_more("busy", "Loading…", true, |_, _, _| {}))
        // docs: end
        .into_any_element()
}
