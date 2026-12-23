use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::{Palettes, contrast};

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("check", check)];

fn check(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: check
    // The accent for dark, then the one for light. This grey is too close to both pages.
    let grey = Palettes::accents(rgb(0x777777).into(), rgb(0x777777).into());
    let rows = contrast::check(&grey.light).into_iter().take(4).map(|low| {
        kit::still_row(SharedString::from(low.to_string()))
            .child(kit::icon("warning", tokens::ICON, c.warn))
            .child(low.to_string())
            .into_any_element()
    });
    kit::list(rows.collect(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}
