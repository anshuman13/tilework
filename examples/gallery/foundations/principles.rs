use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("calm", calm), Sample::still("busy", busy)];

fn calm(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: calm
    // One filled button, one coloured mark, and the row that needs someone stands first.
    let trips = [
        ("Bergen", "Fri 8 May, 3 nights", Some("Not paid")),
        ("Oslo", "Mon 18 May, 4 nights", None),
        ("Tromsø", "Sat 6 June, 2 nights", None),
    ];
    let rows = trips.map(|(name, when, late)| {
        kit::row(name, &c)
            .child(kit::lines(name, Some(when.into()), &c))
            .children(late.map(|text| Tag::new(name, text).tone(Tone::Warn)))
            .into_any_element()
    });
    let new = Button::new("new", "New trip").primary();
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_24)
        .child(kit::title_bar("Trips", None, &c).child(new))
        .child(kit::list(rows.into(), kit::ROW_PAD, &c))
        // docs: end
        .into_any_element()
}

// The same trips without the principles, to compare.
fn busy(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let trips = [
        ("Oslo", "Mon 18 May, 4 nights", "Paid", Tone::Ok, c.hue_violet),
        ("Tromsø", "Sat 6 June, 2 nights", "Paid", Tone::Ok, c.hue_teal),
        ("Bergen", "Fri 8 May, 3 nights", "Not paid", Tone::Warn, c.hue_amber),
    ];
    let cards = trips.map(|(name, when, state, tone, hue)| {
        let row = kit::still_row(name)
            .child(kit::tile("globe", hue))
            .child(kit::lines(name, Some(when.into()), &c))
            .child(Tag::new((name, 0usize), "Trip").tone(Tone::Info))
            .child(Tag::new((name, 1usize), state).tone(tone))
            .child(Button::new((name, 2usize), "Open").primary())
            .child(Button::new((name, 3usize), "Delete").danger());
        kit::card(&c).child(row)
    });
    let head = kit::title_bar(
        "Trips",
        Some("Here you can see and manage all of your trips!".into()),
        &c,
    )
    .child(Button::new("new", "New trip").primary())
    .child(Button::new("export", "Export").primary());
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_12)
        .child(head)
        .children(cards)
        .into_any_element()
}
