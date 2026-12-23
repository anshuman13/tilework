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
            .child(div().flex_1().min_w_0().child(low.to_string()))
            .into_any_element()
    });
    kit::list(rows.collect(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui_kit::{TestAppContext, rgb};
    use tilework_gpui::{Palettes, Theme, contrast};

    #[gpui_kit::test]
    fn the_accent_of_the_page_can_be_read(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.update(tilework_gpui::init);
        cx.update(|cx| {
            // docs: accent
            // The accent for dark, then the one for light.
            let teal = Palettes::accents(rgb(0x00bfa6).into(), rgb(0x0b574b).into());
            Theme::set(teal, cx);
            // docs: end
            assert_eq!(contrast::check(&teal.dark), []);
            assert_eq!(contrast::check(&teal.light), []);
        });
    }
}
