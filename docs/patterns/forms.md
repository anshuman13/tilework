---
title: Forms
group: Patterns
summary: Asks for several things at once and saves them together.
related: [text-field, checkbox, dialog, page]
since: 0.2.0
---

## When to use

- When the values belong together and make sense only once all are there, such as a new trip.

## When not to use

- For settings that stand on their own, let each one work at once. See Saving.
- For one value, such as a new name, use a dialog with one field.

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
        // Fields of one part stand closer together than the parts.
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

Put the fields under each other in one column, so the eye moves down one line. Two fields share a row only when they are read
as one value, such as a first and a last day.

### Parts

Past about five fields, divide the form with `kit::heading`. Fields stand 16px apart and parts 24px, which shows what belongs
together without a box around each part. Ask for the most important things first, in the order people know them.

### Words

- The label says what the field is, in one to three words.
- `help` tells what to type, where to find it or why you ask. It stays in sight while the user types. One sentence is enough.
- A placeholder is an example of a value. It goes at the first letter, so never put a rule in it.
- Mark the few: if most fields must be filled in, write "(optional)" after the others. If most are optional, use `required`.

### The end

The main button comes last, at the right, and says what happens: "Save trip". Cancel stands before it.

## Do and don't

- Do leave out every field you can work out or ask for later.
- Do fill in what is known, such as today's date or the last city.
- Do keep a long form on one page. Steps hide how much there is and what was typed.
- Don't put cards inside the form.
- Don't disable Save because a field is empty. See Validation.

## Accessibility

- Tab goes through the fields in the order they are drawn, so draw them in the order they are read.
- `Field` gives its control the label, help and error for a screen reader. A label drawn by hand does not.
- In a dialog, put the focus in the first field with `Modal::focus`.
