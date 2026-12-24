---
title: Validation
group: Patterns
summary: How a form shows mistakes and keeps what was typed.
also: [form errors, required field, inline error]
related: [text-field, banner, checkbox]
since: 0.2.0
---

## How it works

![The fields Name and Email in red, each with a line that says what to enter, over a button Book](images/validation-example-light.png)

<details>
<summary>Code</summary>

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
        let save = cx.listener(|booking, _, window, cx| booking.save(window, cx));
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_16)
            .child(Field::text("Name", &self.name).error(name))
            .child(Field::text("Email", &self.email).error(email))
            .child(div().flex().child(Button::new("book", "Book").primary().on_click(save)))
    }
}
```
<!-- end -->

</details>

- **Check on Save.** Check again while the user corrects a field.
- **Say what to enter,** with the limit or an example.
- **Go to the first wrong field.** Keep everything that was typed.

## When to use

- When a value is missing or wrong

## When not to use

- A banner, when saving fails
- Nothing, when the app can understand the value anyway

## Do and don't

- Do show one error per field.
- Do show the server's errors at the field too.
- Don't disable Save because a field is empty.
- Don't show errors before the first Save.

## Accessibility

- Errors are read out as they appear, and with the field when the user comes back. `Field::new` has only the first.
- In a long form, a `Banner` over it says how many fields are wrong, and is read out.
