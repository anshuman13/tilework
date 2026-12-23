use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Booking::new(window, cx)).into())
        .after(&[Act::Click(40., 156.)], 320.),
];

// docs: example
struct Booking {
    name: Entity<InputState>,
    email: Entity<InputState>,
    // Nothing is wrong before the first Save.
    tried: bool,
}

impl Booking {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx));
        let email = cx.new(|cx| InputState::new(window, cx).default_value("kim@"));
        for field in [&name, &email] {
            // Checks again while the user corrects it.
            cx.subscribe(field, |_, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            })
            .detach();
        }
        let tried = false;
        Self { name, email, tried }
    }

    // What is wrong with the name and with the email.
    fn wrong(&self, cx: &App) -> [Option<&'static str>; 2] {
        // Spaces around a value are not the user's mistake.
        let value = |field: &Entity<InputState>| field.read(cx).value().trim().to_owned();
        let whole = value(&self.email)
            .split_once('@')
            .is_some_and(|(who, at)| !who.is_empty() && at.contains('.'));
        [
            value(&self.name).is_empty().then_some("Enter your name"),
            (!whole).then_some("Enter the whole address, such as kim@example.com"),
        ]
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.tried = true;
        let fields = [&self.name, &self.email];
        let first = self.wrong(cx).iter().position(Option::is_some);
        match first {
            Some(i) => fields[i].focus_handle(cx).focus(window, cx),
            None => println!("saved"),
        }
        cx.notify();
    }
}

impl Render for Booking {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let [name, email] = if self.tried { self.wrong(cx) } else { [None; 2] };
        let n = [name, email].iter().flatten().count();
        let title = if n == 1 {
            "One field needs a change".to_owned()
        } else {
            format!("{n} fields need a change")
        };
        let save = cx.listener(|booking, _, window, cx| booking.save(window, cx));
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_16)
            .children((n > 0).then(|| Banner::new("wrong", Tone::Err, title)))
            .child(Field::text("Name", &self.name).error(name))
            .child(Field::text("Email", &self.email).error(email))
            .child(div().flex().child(Button::new("book", "Book").primary().on_click(save)))
    }
}
// docs: end
