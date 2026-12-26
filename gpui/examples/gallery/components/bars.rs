use gpui_kit::*;
use tilework_gpui::chart::{self, Part, Scale};
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("changes", changes),
    Sample::still("split", split),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let days = [("Monday", 8.), ("Tuesday", 5.), ("Wednesday", 12.)];
    let scale = Scale::of(days.map(|(_, km)| km));
    let rows = days.map(|(day, km)| {
        kit::still_row(day)
            .child(div().w(px(96.)).child(day))
            .child(chart::bar(km, scale, c.accent, &c))
            .child(kit::end(format!("{km} km"), c.fg_strong))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}

fn changes(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: changes
    let budget = [("Food", 120.), ("Travel", -80.), ("Home", 45.)];
    let scale = Scale::of(budget.map(|(_, left)| left));
    let rows = budget.map(|(name, left)| {
        let color = if left < 0. { c.loss } else { c.gain };
        kit::still_row(name)
            .child(div().w(px(96.)).child(name))
            .child(chart::bar(left, scale, color, &c))
            .child(kit::end(chart::number_text(left), color))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}

fn split(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: split
    let parts = [
        Part::new("Photos", 6., c.chart1),
        Part::new("Music", 3., c.chart2),
        Part::new("Notes", 1., c.chart3),
    ];
    let legend = chart::split_legend(&parts, |gb| format!("{gb} GB"), &c);
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_12)
        .child(chart::split_bar(&parts))
        .child(legend)
        // docs: end
        .into_any_element()
}
