use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Open::new()).into()),
    Sample::still("unsaved", unsaved),
];

// docs: example
struct Open {
    trips: Vec<&'static str>,
    at: usize,
}

impl Open {
    fn new() -> Self {
        Self {
            trips: vec!["Oslo", "Bergen", "Tromsø"],
            at: 0,
        }
    }

    fn close(&mut self, at: usize) {
        self.trips.remove(at);
        // The tab after the closed one, or the last.
        if at < self.at || self.at == self.trips.len() {
            self.at = self.at.saturating_sub(1);
        }
    }
}

impl Render for Open {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tabs = self.trips.iter().map(|trip| DocTab::new(*trip));
        let tabs = DocTabs::new("open", "Open trips", tabs, self.at)
            .on_pick(cx.listener(|open, at, _, cx| {
                open.at = *at;
                cx.notify();
            }))
            .on_close(cx.listener(|open, at, _, cx| {
                open.close(*at);
                cx.notify();
            }));
        let page = self.trips.get(self.at).copied().unwrap_or("No trip is open");
        div()
            .flex()
            .flex_col()
            .child(tabs)
            .child(div().p(tokens::SPACE_16).child(page))
    }
}
// docs: end

fn unsaved(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: unsaved
    let tabs = [DocTab::new("Oslo"), DocTab::new("Bergen").unsaved(true)];
    DocTabs::new("changed", "Open trips", tabs, 0)
        .on_close(|at, _, _| println!("ask before closing {at}"))
        // docs: end
        .into_any_element()
}
