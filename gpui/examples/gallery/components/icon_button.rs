use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example)
        .centred()
        .after(&[Act::Hover(14., 14.)], 100.),
    Sample::still("in-rows", in_rows)
        .narrow()
        .after(&[Act::Hover(200., 22.)], 0.),
    Sample::still("states", states).centred(),
];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    IconButton::new("search", "Search", "search")
        .on_click(|_, _, _| println!("search"))
        // docs: end
        .into_any_element()
}

fn in_rows(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: in-rows
    let row = kit::row("oslo", &c)
        .aria_label("Oslo")
        .child(kit::lines("Oslo", None, &c))
        .child(kit::hover_button("archive", "Archive", "archive", &c).tip("Archive"))
        .child(kit::icon_button("edit", "Edit", "edit", &c).tip("Edit"));
    kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: states
    div()
        .flex()
        .gap(tokens::SPACE_4)
        .child(IconButton::new("plain", "Pin", "pinned"))
        .child(IconButton::new("on", "Pin", "pinned").on(true))
        .child(IconButton::new("off", "Pin", "pinned").disabled(true))
        // docs: end
        .into_any_element()
}
