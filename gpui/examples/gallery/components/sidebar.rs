use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Pages { at: "Trips" }).into()),
    Sample::still("within", within).centred(),
    Sample::still("folds", folds).centred(),
    Sample::still("narrow", narrow).centred(),
];

// docs: example
struct Pages {
    at: &'static str,
}

impl Render for Pages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let item = |name: &'static str, icon| {
            SideItem::new(name, name)
                .icon(icon)
                .on(self.at == name)
                .on_click(cx.listener(move |pages, _, _, cx| {
                    pages.at = name;
                    cx.notify();
                }))
        };
        let side = Sidebar::new("pages", "Pages")
            .width(px(160.))
            .group("", [item("Trips", "calendar"), item("Map", "globe")])
            .group("Money", [item("Bills", "credit-card"), item("Budget", "graph")])
            .foot(
                SideItem::new("settings", "Settings")
                    .icon("settings-gear")
                    .on_click(|_, _, _| println!("settings")),
            );
        div()
            .flex()
            .h(px(280.))
            .border_1()
            .border_color(c.border)
            .bg(c.surf_bg)
            .child(side)
            .child(div().p(tokens::SPACE_24).child(self.at))
    }
}
// docs: end

fn within(_: &mut Window, cx: &mut App) -> AnyElement {
    // docs: within
    let trips = ["Lofoten", "Visby"].map(|name| SideItem::new(name, name).icon("hexagon").on(name == "Visby"));
    let side = Sidebar::new("deep", "Pages").group(
        "",
        [
            SideItem::new("deep-trips", "Trips").icon("calendar").within(trips),
            SideItem::new("deep-map", "Map").icon("globe"),
        ],
    );
    // docs: end
    framed(px(150.), side, cx).into_any_element()
}

fn folds(_: &mut Window, cx: &mut App) -> AnyElement {
    // docs: folds
    let items = |names: [&'static str; 3], on: &str| names.map(|name| SideItem::new(name, name).on(name == on));
    let side = Sidebar::new("places", "Places")
        .folds()
        .group("Norway", items(["Oslo", "Bergen", "Tromsø"], "Bergen"))
        .group("Sweden", items(["Stockholm", "Gothenburg", "Malmö"], ""));
    // docs: end
    framed(px(170.), side, cx).into_any_element()
}

fn narrow(_: &mut Window, cx: &mut App) -> AnyElement {
    // docs: narrow
    let side = Sidebar::new("slim", "Pages").narrow(true).group(
        "",
        [
            SideItem::new("slim-trips", "Trips").icon("calendar").on(true),
            SideItem::new("slim-map", "Map").icon("globe"),
            SideItem::new("slim-bills", "Bills").icon("credit-card"),
        ],
    );
    // docs: end
    framed(px(120.), side, cx).into_any_element()
}

// Its own ground is that of the samples too.
fn framed(h: Pixels, side: Sidebar, cx: &App) -> Div {
    div()
        .h(h)
        .border_y_1()
        .border_l_1()
        .border_color(Theme::of(cx).c.border)
        .child(side)
}
