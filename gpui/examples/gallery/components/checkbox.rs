use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Share { copy: true }).into()).centred(),
    Sample::view("some", |_, cx| cx.new(|_| Packing { packed: [true, false] }).into()).centred(),
    Sample::still("task", task).narrow(),
    Sample::still("answers", answers).narrow(),
    Sample::still("states", states).centred(),
];

// docs: example
struct Share {
    copy: bool,
}

impl Render for Share {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Checkbox::new("copy", "Send me a copy", self.copy).on_change(cx.listener(|share, on, _, cx| {
            share.copy = *on;
            cx.notify();
        }))
    }
}
// docs: end

// docs: some
struct Packing {
    packed: [bool; 2],
}

impl Render for Packing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // `None` when some are on and some are not.
        let [first, second] = self.packed;
        let all = (first == second).then_some(first);
        let every = cx.listener(|list, on, _, cx| {
            list.packed = [*on; 2];
            cx.notify();
        });
        let things = ["Passport", "Tickets"];
        let boxes = things.into_iter().enumerate().map(|(i, name)| {
            Checkbox::new(name, name, self.packed[i]).on_change(cx.listener(move |list, on, _, cx| {
                list.packed[i] = *on;
                cx.notify();
            }))
        });
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_4)
            .child(Checkbox::new("all", "Everything", all).on_change(every))
            .child(div().flex().flex_col().pl(tokens::SPACE_24).children(boxes))
    }
}
// docs: end

fn states(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: states
    let wrong = div()
        .child(Checkbox::new("terms", "I accept the terms", false).invalid(true))
        .child(
            div()
                .text_size(tokens::TEXT_SMALL)
                .text_color(c.err)
                .child("Accept the terms to book"),
        );
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_12)
        .child(Checkbox::new("off", "Send me a copy", false))
        .child(wrong)
        .child(Checkbox::new("fixed", "Breakfast, which is included", true).disabled(true))
        // docs: end
        .into_any_element()
}

fn task(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: task
    let rows = [("Book the train", true), ("Call the hotel", false)].map(|(name, done)| {
        kit::row(name, &c)
            .role(Role::CheckBox)
            .aria_label(name)
            .aria_toggled(done.into())
            .child(kit::check(done, &c))
            .child(kit::lines(name, None, &c))
            .into_any_element()
    });
    kit::list(rows.into(), kit::LEAD_INSET, &c)
        // docs: end
        .into_any_element()
}

fn answers(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: answers
    let rows = [("By train", "Seven hours", true), ("By plane", "One hour", false)].map(|(name, about, on)| {
        kit::row(name, &c)
            .role(Role::RadioButton)
            .aria_label(name)
            .aria_toggled(on.into())
            .child(kit::pick_mark(on, false, &c))
            .child(kit::lines(name, Some(about.into()), &c))
            .into_any_element()
    });
    kit::list(rows.into(), kit::LEAD_INSET, &c)
        // docs: end
        .into_any_element()
}
