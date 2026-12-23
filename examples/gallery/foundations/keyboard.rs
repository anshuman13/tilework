use gpui_kit::*;
use tilework_gpui::kbd;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::still("focus", focus)
        .after(&[Act::Key("tab"), Act::Key("tab")], 0.)
        .centred(),
    Sample::still("keys", keys),
];

fn focus(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: focus
    div()
        .flex()
        .gap(tokens::SPACE_8)
        .child(Button::new("save", "Save").primary())
        .child(Button::new("copy", "Copy link"))
        .child(Button::new("cancel", "Cancel").quiet())
        // docs: end
        .into_any_element()
}

fn keys(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: keys
    let common = [
        ("Find a command", "secondary-k"),
        ("Find in this page", "secondary-f"),
        ("New", "secondary-n"),
        ("Save", "secondary-s"),
        ("Undo", "secondary-z"),
        ("Pick all", "secondary-a"),
        ("Close the tab", "secondary-w"),
        ("Settings", "secondary-,"),
    ];
    let rows = common.map(|(name, keys)| {
        kit::still_row(name)
            .child(kit::lines(name, None, &c))
            .child(kbd(keys, &c))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}
