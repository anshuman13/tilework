// The look of a control while the mouse button is down on it. A control sets it with `active`, so a press on a button in a
// row leaves the row as it is: the button takes the focus, and then GPUI does not go on to the row.
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::contrast::{clearer, reads};
use crate::tokens;

// How much of another colour a pressed fill takes on.
const STEP: f32 = 0.2;

// For a control that is `fill` under the pointer: the same with a line inside its edge. The greys have no room for another
// fill, since coloured text on the hover of dark mode is close to 4.5:1. A shadow takes no room, so nothing moves.
pub(crate) fn pressed(fill: Hsla, c: &Colors) -> impl FnOnce(StyleRefinement) -> StyleRefinement + use<> {
    // See-through, so that it also shows on the fill of a button in a hovered row.
    let line = BoxShadow::new(px(0.), px(0.), c.fg_muted.opacity(tokens::TINT * 3.))
        .spread_radius(tokens::LINE * 2.)
        .inset();
    move |d| d.bg(fill).shadow(vec![line])
}

// For one filled with `fill` whose text is in `ink`.
pub(crate) fn pressed_filled(
    fill: Hsla,
    ink: Hsla,
    c: &Colors,
) -> impl FnOnce(StyleRefinement) -> StyleRefinement + use<> {
    let fill = darker_or_lighter(fill, ink, c);
    // The hover of some is an opacity.
    move |d| d.bg(fill).border_color(fill).opacity(1.)
}

// A step from `fill` towards its text, as a hover goes in light mode, or away from it where the text would be hard to read.
pub(crate) fn darker_or_lighter(fill: Hsla, ink: Hsla, c: &Colors) -> Hsla {
    let near = fill.blend(ink.opacity(STEP));
    if reads(ink, near) {
        return near;
    }
    let far = clearer(ink, [c.fg_strong, c.surf_bg], f64::INFINITY);
    fill.blend(far.opacity(STEP))
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use super::*;
    use crate::theme::follow_accent;
    use crate::{contrast, dark, light};

    #[test]
    fn text_reads_on_every_pressed_fill() {
        let hues = |c: Colors| {
            [
                c.accent,
                c.hue_amber,
                c.hue_teal,
                c.hue_blue,
                c.hue_magenta,
                c.fg_strong,
            ]
        };
        for (c, own) in [(dark(), rgb(0x8ec5ff)), (light(), rgb(0x1447e6))] {
            for accent in hues(c).into_iter().chain([own.into()]) {
                let c = follow_accent(&Colors { accent, ..c });
                // The fill of a pressed row is `list_hover`, which is one of the pairs.
                assert_eq!(contrast::check(&c), [], "{accent:?}");
                for (fill, ink) in [(c.primary, c.on_primary), (c.err_fill, c.on_err_fill)] {
                    let pressed = darker_or_lighter(fill, ink, &c);
                    assert!(reads(ink, pressed), "{accent:?}: {pressed:?}");
                    assert_ne!(pressed, fill);
                }
            }
        }
    }
}
