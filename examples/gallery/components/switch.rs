use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Settings { alerts: true }).into()),
    Sample::still("states", states),
    Sample::still("bare", bare),
];

// docs: example
struct Settings {
    alerts: bool,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Switch::new("alerts", "Delays", self.alerts)
            .help("Tells you when a train is late")
            .on_change(cx.listener(|settings, on, _, cx| {
                settings.alerts = *on;
                cx.notify();
            }))
    }
}
// docs: end

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child(Switch::new("on", "On", true))
        .child(Switch::new("off", "Off", false))
        .child(Switch::new("fixed", "On, disabled", true).disabled(true))
        .into_any_element()
}

fn bare(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: bare
    let rows = [("Delays", true), ("Offers", false)].map(|(name, on)| {
        kit::still_row(name)
            .child(kit::lines(name, None, &c))
            .child(kit::toggle("switch", name, on, &c).on_click(|_, _, _| println!("changed")))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}
