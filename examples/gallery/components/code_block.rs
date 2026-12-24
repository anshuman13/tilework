use gpui_kit::*;
use tilework_gpui::code_block;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("wide", wide)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let code = [
        "// Four days, starting on a Friday.",
        r#"let trip = Trip::new("Oslo").days(4);"#,
        r#"println!("{}", trip.price());"#,
    ];
    let block = code_block("trip", code.join("\n"), "rust", &c);
    // docs: end
    block.into_any_element()
}

fn wide(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: wide
    let line =
        r#"{ "trip": "Oslo", "days": 4, "hotel": "Harbour Hotel", "train": "08:25 from Bergen", "museum": "10:00" }"#;
    let block = code_block("json", line, "json", &c);
    // docs: end
    block.into_any_element()
}
