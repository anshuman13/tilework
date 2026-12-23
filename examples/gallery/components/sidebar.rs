use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Pages { at: "trips" }).into()),
    Sample::still("folds", folds),
    Sample::still("narrow", narrow),
];

// docs: example
struct Pages {
    at: &'static str,
}

impl Render for Pages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let item = |id: &'static str, label, icon| {
            SideItem::new(id, label)
                .icon(icon)
                .on(self.at == id)
                .on_click(cx.listener(move |pages, _, _, cx| {
                    pages.at = id;
                    cx.notify();
                }))
        };
        let side = Sidebar::new("pages", "Pages")
            .head(kit::section("Travel", &c).px(tokens::SPACE_8))
            .group("", [item("trips", "Trips", "calendar"), item("map", "Map", "globe")])
            .group(
                "Money",
                [
                    item("bills", "Bills", "credit-card").count(3),
                    item("budget", "Budget", "graph"),
                ],
            )
            .foot(
                SideItem::new("settings", "Settings")
                    .icon("settings-gear")
                    .on_click(|_, _, _| println!("settings")),
            );
        div()
            .flex()
            .h(px(340.))
            .child(side)
            .child(div().p(tokens::SPACE_24).child(format!("The page {}", self.at)))
    }
}
// docs: end

fn folds(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: folds
    let items = |names: [&'static str; 3], on: &str| names.map(|name| SideItem::new(name, name).on(name == on));
    let side = Sidebar::new("places", "Places")
        .folds()
        .group("Norway", items(["Oslo", "Bergen", "Tromsø"], "Bergen"))
        .group("Sweden", items(["Stockholm", "Gothenburg", "Malmö"], ""))
        .group("Denmark", items(["Copenhagen", "Aarhus", "Odense"], ""));
    // docs: end
    div().h(px(250.)).child(side).into_any_element()
}

fn narrow(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: narrow
    let side = Sidebar::new("slim", "Pages")
        .narrow(true)
        .group(
            "Plan",
            [
                SideItem::new("slim-trips", "Trips").icon("calendar").on(true),
                SideItem::new("slim-map", "Map").icon("globe"),
            ],
        )
        .group("Money", [SideItem::new("slim-bills", "Bills").icon("credit-card")]);
    // docs: end
    div().h(px(170.)).child(side).into_any_element()
}
