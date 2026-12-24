use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("action", action)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let rows = ["Book the train", "Call the hotel"]
        .map(|name| kit::row(name, &c).child(kit::lines(name, None, &c)).into_any_element());
    kit::group(kit::section("Today", &c), kit::list(rows.into(), kit::ROW_PAD, &c))
        // docs: end
        .into_any_element()
}

fn action(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: action
    let head = kit::section("Later", &c).child(kit::action("add", "Add", "add", &c));
    kit::group(head, kit::empty("Nothing to do later", &c))
        // docs: end
        .into_any_element()
}
