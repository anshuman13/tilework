use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Share { copy: true }).into()),
    Sample::view("some", |_, cx| {
        cx.new(|_| Packing {
            packed: [true, false, false],
        })
        .into()
    }),
    Sample::still("states", states),
    Sample::still("task", task),
];

// docs: example
struct Share {
    copy: bool,
}

impl Render for Share {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Checkbox::new("copy", "Send me a copy", self.copy)
            .help("It goes to your own address")
            .on_change(cx.listener(|share, on, _, cx| {
                share.copy = *on;
                cx.notify();
            }))
    }
}
// docs: end

// docs: some
struct Packing {
    packed: [bool; 3],
}

impl Render for Packing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // `None` when some are on and some are not.
        let all = self.packed.iter().all(|on| *on == self.packed[0]);
        let all = all.then_some(self.packed[0]);
        let every = cx.listener(|list, on, _, cx| {
            list.packed = [*on; 3];
            cx.notify();
        });
        let things = ["Passport", "Tickets", "Charger"];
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

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    let line = || div().flex().gap(tokens::SPACE_16);
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child(
            line()
                .child(Checkbox::new("off", "Off", false))
                .child(Checkbox::new("on", "On", true))
                .child(Checkbox::new("some", "Some", None))
                .child(Checkbox::new("wrong", "Wrong", false).invalid(true)),
        )
        .child(
            line()
                .child(Checkbox::new("fixed-off", "Off, disabled", false).disabled(true))
                .child(Checkbox::new("fixed-on", "On, disabled", true).disabled(true)),
        )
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
