use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Settings { alerts: true }).into()).narrow(),
    Sample::still("bare", bare).narrow(),
    Sample::still("quiet", quiet).narrow(),
    Sample::still("states", states).narrow(),
];

// docs: example
struct Settings {
    alerts: bool,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Switch::new("alerts", "Delays", self.alerts).on_change(cx.listener(|settings, on, _, cx| {
            settings.alerts = *on;
            cx.notify();
        }))
    }
}
// docs: end

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: states
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child(Switch::new("off", "Off", false))
        .child(Switch::new("fixed", "Disabled", true).disabled(true))
        // docs: end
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

fn quiet(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: quiet
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child(Switch::new("past", "Past trips", true).quiet())
        .child(Switch::new("empty", "Empty months", false).quiet())
        // docs: end
        .into_any_element()
}
