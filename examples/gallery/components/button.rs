use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Trip { saves: false }).into()),
    Sample::still("kinds", kinds),
    Sample::still("states", states),
    Sample::still("in-rows", in_rows),
];

// docs: example
struct Trip {
    saves: bool,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let save = cx.listener(|trip, _, _, cx| {
            trip.saves = true;
            cx.notify();
        });
        div()
            .flex()
            .gap(tokens::SPACE_8)
            .child(Button::new("cancel", "Cancel"))
            .child(
                Button::new("save", if self.saves { "Saving…" } else { "Save" })
                    .primary()
                    .loading(self.saves)
                    .on_click(save),
            )
    }
}
// docs: end

fn kinds(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: kinds
    div()
        .flex()
        .gap(tokens::SPACE_8)
        .child(Button::new("save", "Save").primary())
        .child(Button::new("share", "Copy link").icon("copy"))
        .child(Button::new("edit", "Edit").quiet().icon("edit"))
        .child(Button::new("delete", "Delete").danger())
        // docs: end
        .into_any_element()
}

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    let line = || div().flex().gap(tokens::SPACE_8);
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_12)
        .child(
            line()
                .child(Button::new("save-off", "Save").primary().disabled(true))
                .child(Button::new("share-off", "Copy link").icon("copy").disabled(true))
                .child(Button::new("edit-off", "Edit").quiet().icon("edit").disabled(true))
                .child(Button::new("delete-off", "Delete").danger().disabled(true)),
        )
        .child(
            line()
                .child(Button::new("saving", "Saving…").primary().loading(true))
                .child(Button::new("loading", "Loading…").loading(true)),
        )
        .into_any_element()
}

fn in_rows(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: in-rows
    let head = kit::section("Today", &c).child(kit::action("add", "Add", "add", &c));
    let row = kit::still_row("summary")
        .child(kit::lines("Morning summary", Some("Every day at 07:00".into()), &c))
        .child(kit::button("run", "Run now", &c));
    kit::group(head, kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c))
        // docs: end
        .into_any_element()
}
