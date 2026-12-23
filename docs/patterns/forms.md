---
title: Forms
group: Patterns
summary: Asks for several things at once and saves them together.
related: [text-field, checkbox, dialog, page]
since: 0.2.0
---

## When to use

- When the values only make sense together, such as a new trip.

## When not to use

- For settings, let each one work at once. See Saving.
- For one value, use a dialog.

## How it works

![A form in two parts, Trip and Money, with Cancel and Save trip at its foot](images/forms-example-light.png)

<!-- code: example -->
```rust
struct NewTrip {
    name: Entity<InputState>,
    budget: Entity<InputState>,
    notes: Entity<TextareaState>,
    shared: bool,
}

impl NewTrip {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Weekend in Oslo")),
            budget: cx.new(|cx| InputState::new(window, cx)),
            notes: cx.new(|cx| TextareaState::new(window, cx).rows(3)),
            shared: false,
        }
    }
}

impl Render for NewTrip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        // Fields of one part are closer together than the parts.
        let part = |title: &'static str| {
            let head = kit::heading(title, None, &c);
            move |fields: Vec<AnyElement>| {
                let fields = div().flex().flex_col().gap(tokens::SPACE_16).children(fields);
                kit::group(head, fields)
            }
        };
        let share = cx.listener(|trip, on, _, cx| {
            trip.shared = *on;
            cx.notify();
        });
        let trip = part("Trip")(vec![
            Field::text("Name", &self.name)
                .help("Shown in the list of trips")
                .into_any_element(),
            Field::area("Notes (optional)", &self.notes).into_any_element(),
        ]);
        let money = part("Money")(vec![
            Field::text("Budget", &self.budget)
                .suffix("kr")
                .help("For the whole trip, without the train")
                .into_any_element(),
            Checkbox::new("shared", "Split the costs", self.shared)
                .help("Everyone on the trip sees what was paid")
                .on_change(share)
                .into_any_element(),
        ]);
        let buttons = div()
            .flex()
            .justify_end()
            .gap(tokens::SPACE_8)
            .child(Button::new("cancel", "Cancel"))
            .child(Button::new("save", "Save trip").primary());
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_24)
            .child(trip)
            .child(money)
            .child(buttons)
    }
}
```
<!-- end -->

### One column

Put the fields under each other. Two share a row only when they are one value, such as a first and a last day.

### Parts

Past about five fields, divide the form with `kit::heading`. Ask for the most important things first.

### Words

- The label is one to three words.
- `help` is one sentence: what to type, or why you ask.
- A placeholder is an example. Rules go in `help`.
- Mark the smaller group: "(optional)" or `required`.

### The main button

The main button is last, at the right, and says what happens: "Save trip".

## Do and don't

- Do leave out what you can work out or ask later.
- Do fill in what is known.
- Don't disable Save because a field is empty. See Validation.

## Accessibility

- Draw the fields in the order they are read. Tab follows it.
- `Field` names its control for a screen reader. A label drawn by hand does not.
- In a dialog, focus the first field with `Modal::focus`.
