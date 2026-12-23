use gpui_kit::*;
use tilework_gpui::nav;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Trips { all: false }).into()),
    Sample::still("link", link),
    Sample::still("button", button).centred(),
];

const CITIES: [&str; 5] = ["Oslo", "Bergen", "Trondheim", "Tromsø", "Bodø"];

// docs: example
struct Trips {
    all: bool,
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let n = if self.all { CITIES.len() } else { 3 };
        let mut rows: Vec<_> = CITIES[..n]
            .iter()
            .map(|city| {
                kit::row(*city, &c)
                    .child(kit::icon("home", px(18.), c.fg_muted))
                    .child(*city)
                    .into_any_element()
            })
            .collect();
        if !self.all {
            let show = cx.listener(|trips, _, _, cx| {
                trips.all = true;
                cx.notify();
            });
            rows.push(kit::show_all("all", CITIES.len(), &c).on_click(show).into_any_element());
        }
        kit::list(rows, kit::LEAD_INSET, &c)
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
