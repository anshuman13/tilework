use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::still("page", page),
    Sample::still("banner", banner),
    Sample::still("part", part),
    Sample::still("aside", aside).after(&[], 110.),
];

fn page(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: page
    let text = "It was deleted, or it was never shared with you. Ask the person who sent you the link.";
    kit::empty_state("lock", "You cannot open this trip", text, &c)
        .child(
            div()
                .pt(tokens::SPACE_8)
                .child(Button::new("trips", "Go to your trips")),
        )
        // docs: end
        .into_any_element()
}

fn banner(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: banner
    let failed = Banner::new("not-saved", Tone::Err, "Could not save the trip")
        .text("The server did not answer. Your changes are still here.")
        .button(Button::new("again", "Try again").on_click(|_, _, _| println!("again")));
    let rows = vec![
        kit::still_row("train")
            .child(kit::lines("Train to Bergen", Some("Friday at 08:25".into()), &c))
            .into_any_element(),
    ];
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(failed)
        .child(kit::list(rows, kit::ROW_PAD, &c))
        // docs: end
        .into_any_element()
}

fn part(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: part
    let retry = kit::button("retry", "Retry", &c).on_click(|_, _, _| println!("again"));
    kit::group(
        kit::section("Weather", &c),
        kit::failed("Could not load the weather", Some(retry), &c),
    )
    // docs: end
    .into_any_element()
}

fn aside(window: &mut Window, cx: &mut App) -> AnyElement {
    let toasts = window.use_keyed_state("toasts", cx, |_, cx| {
        let mut toasts = Toasts::default();
        // docs: aside
        let toast = Toast::new("The calendar is not connected. New trips will not show in it.")
            .tone(Tone::Warn)
            .action("Connect", |_, _| println!("connect"))
            .stays();
        toasts.push(toast, cx);
        // docs: end
        toasts
    });
    div().h(px(60.)).child(toasts).into_any_element()
}
