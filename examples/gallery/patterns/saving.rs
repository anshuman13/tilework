use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("form", |window, cx| {
        let profile = cx.new(|cx| Profile::new(window, cx));
        let name = profile.read(cx).name.clone();
        name.update(cx, |name, cx| name.set_value("Kim Berg", window, cx));
        profile.into()
    }),
    Sample::view("at-once", |_, cx| cx.new(|_| Reminders { on: [true, false] }).into()),
];

// docs: form
struct Profile {
    name: Entity<InputState>,
    saved: SharedString,
}

impl Profile {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let saved = SharedString::from("Kim");
        let name = cx.new(|cx| InputState::new(window, cx).default_value(saved.clone()));
        cx.subscribe(&name, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        Self { name, saved }
    }
}

impl Render for Profile {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let changed = self.name.read(cx).value() != self.saved;
        let drop = cx.listener(|profile, _: &ClickEvent, window, cx| {
            let saved = profile.saved.clone();
            profile.name.update(cx, |name, cx| {
                name.set_value(saved, window, cx);
                // The button goes, so the focus needs another place.
                name.focus(window, cx);
            });
            cx.notify();
        });
        let save = cx.listener(|profile, _: &ClickEvent, window, cx| {
            profile.saved = profile.name.read(cx).value();
            profile.name.update(cx, |name, cx| name.focus(window, cx));
            cx.notify();
        });
        // The bar is there only while there is something to save.
        let bar = changed.then(|| {
            div()
                .flex()
                .items_center()
                .gap(tokens::SPACE_8)
                .p(tokens::SPACE_12)
                .border_t_1()
                .border_color(c.border)
                .child(div().flex_1().text_color(c.fg_muted).child("Not saved yet"))
                .child(Button::new("drop", "Discard").quiet().on_click(drop))
                .child(Button::new("save", "Save").primary().on_click(save))
        });
        kit::card(&c)
            .child(div().p(tokens::SPACE_16).child(Field::text("Name", &self.name)))
            .children(bar)
    }
}
// docs: end

// docs: at-once
struct Reminders {
    on: [bool; 2],
}

impl Render for Reminders {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let names = ["The day before a trip", "When a price changes"];
        let rows = names.into_iter().enumerate().map(|(i, name)| {
            let set = cx.listener(move |reminders, on, _, cx| {
                // Save here, and set it back with a toast when that fails.
                reminders.on[i] = *on;
                cx.notify();
            });
            kit::still_row(name)
                .child(div().flex_1().child(Switch::new(name, name, self.on[i]).on_change(set)))
                .into_any_element()
        });
        kit::group(
            kit::section("Remind me", &c),
            kit::list(rows.collect(), kit::ROW_PAD, &c),
        )
    }
}
// docs: end
