use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("column", column),
    Sample::still("heading", heading),
    Sample::still("item", item),
];

fn frame(h: f32, cx: &App) -> Div {
    let c = Theme::of(cx).c;
    div().h(px(h)).border_1().border_color(c.border).overflow_hidden()
}

fn trips(c: &Colors) -> Div {
    let trips = [("Oslo", "Four days"), ("Bergen", "Two days"), ("Tromsø", "A week")].map(|(name, about)| {
        kit::row(name, c)
            .child(kit::lines(name, Some(about.into()), c))
            .into_any_element()
    });
    kit::list(trips.into(), kit::ROW_PAD, c)
}

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let side = Sidebar::new("pages", "Pages").width(px(110.)).group(
        "",
        [
            SideItem::new("trips", "Trips").icon("calendar").on(true),
            SideItem::new("map", "Map").icon("globe"),
            SideItem::new("bills", "Bills").icon("credit-card"),
        ],
    );
    let head = kit::title_bar("Trips", Some("3 this year".into()), &c).child(Button::new("plan", "New trip").primary());
    let page = kit::held(head, kit::page("list", kit::body().child(trips(&c))));
    let window = kit::root(&c)
        .child(side)
        .child(div().flex_1().min_w_0().h_full().child(page));
    // docs: end
    frame(300., cx).child(window).into_any_element()
}

fn column(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: column
    let about = "The night train leaves at 23:03 and is in Oslo for breakfast.";
    let page = kit::page(
        "oslo",
        kit::column()
            .child(kit::title_bar("Oslo", Some("Four days".into()), &c))
            .child(about)
            .child(kit::group(kit::section("Next trips", &c), trips(&c))),
    );
    // docs: end
    frame(300., cx).child(page).into_any_element()
}

fn heading(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: heading
    let head = kit::heading("Reminders", Some("When the app tells you about a trip".into()), &c)
        .child(kit::action("reset", "Reset", "discard", &c));
    // docs: end
    head.into_any_element()
}

fn item(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: item
    let way = Breadcrumbs::new("way")
        .step("Trips", |_, _| println!("back"))
        .here("Oslo");
    let bar = kit::page_bar(&c).child(way).child(Button::new("share", "Share"));
    let column = kit::column()
        .max_w(tokens::W_READING)
        .child(kit::item_title("Four days in Oslo", &c))
        .child("The night train leaves at 23:03 and is in Oslo for breakfast.");
    let page = div().child(bar).child(kit::page("oslo", column));
    // docs: end
    frame(220., cx).child(page).into_any_element()
}
