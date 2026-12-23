---
title: Validation
group: Patterns
summary: Shows what is wrong in a form, and where, without losing what was typed.
related: [text-field, banner, checkbox]
since: 0.2.0
---

## When to use

- When a value is missing, or is not what the app can use.

## When not to use

- When the form is right and saving fails, use a banner. See Error messages.
- When the app can understand what was typed, correct it without a word.

## How it works

![A red banner says that two fields need a change. Under it Name and Email have a red frame and a line that says what to enter](images/validation-example-light.png)

<!-- code: example -->
```rust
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
```
<!-- end -->

1. Save can always be pressed. The first press checks all the fields.
2. Each wrong field says under itself what to do. `error` takes the place of `help`, so nothing below it moves.
3. The focus goes to the first wrong field.
4. In a form longer than the window, or with two or more mistakes, a `Banner` over it says how many there are.
5. While the user corrects a field it is checked again, and its error goes as soon as it is right.

A value that only the server can judge, such as a name that is taken, gets its error under the same field when the answer comes.

### What it says

Say what to do. Name the limit or the example the user needs.

| Instead of | Write |
| --- | --- |
| Invalid email | Enter the whole address, such as kim@example.com |
| Required | Enter your name |
| Too long | Use at most 60 letters. This has 74. |
| Bad date | The last day is before the first |
| Already exists | A trip has this name. Choose another. |

### Fewer mistakes

- Take away spaces at the ends, and accept "10 %", "10%" and "10" alike.
- Offer a choice or a date field instead of a format to remember.
- Say a rule in `help` before the user breaks it.

## Do and don't

- Do keep everything that was typed, also in the fields that were right.
- Do show one error per field, the first to put right.
- Don't show errors in a form that nobody has tried to save.
- Don't check while the first value is typed. "k" is not a wrong address yet.
- Don't clear a wrong value. It is easier to correct than to write again.

## Accessibility

- The error is a text with an icon, so the red frame is not the only sign.
- Moving the focus to the first wrong field makes a screen reader say its label and what is wrong.
- `Banner` is read out when it shows.
