use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let head = kit::section("Today", &c).child(kit::action("add", "Add", "add", &c));
    let rows = ["Book the train", "Call the hotel"]
        .map(|name| kit::row(name, &c).child(kit::lines(name, None, &c)).into_any_element());
    kit::group(head, kit::list(rows.into(), kit::ROW_PAD, &c))
        // docs: end
        .into_any_element()
}
