use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example)
        .after(&[Act::Hover(14., 14.)], 100.)
        .centred(),
    Sample::still("reason", reason)
        .after(&[Act::Hover(40., 14.)], 100.)
        .centred(),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let refresh = kit::icon_button("refresh", "Get new prices", "refresh", &c).tip("Get new prices");
    // docs: end
    div().flex().child(refresh).into_any_element()
}

fn reason(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: reason
    let book = Button::new("book", "Book").disabled(true).tip("Choose the dates first");
    // docs: end
    div().flex().child(book).into_any_element()
}
