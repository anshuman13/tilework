---
title: Number field
group: Fields
summary: Takes an amount, by typing or with buttons for less and more.
names: [Field::number]
related: [text-field, slider]
since: 0.1.0
---

## When to use

- For a number the user knows, such as nights, people or kilos.

## When not to use

- For a rough amount between two ends, use a slider.
- For a phone number or a postal code, use a text field. Nobody adds one to them.

## Example

![A field called Nights with 3 between a minus and a plus](images/number-field-example-light.png)

The state holds the step and the ends.

<!-- code: example -->
```rust
struct Stay {
    nights: Entity<InputState>,
}

impl Stay {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let nights = cx.new(|cx| InputState::new(window, cx).default_value("3").min(1.).max(30.).step(1.));
        Self { nights }
    }
}

impl Render for Stay {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::number("Nights", &self.nights).help("Up to 30")
    }
}
```
<!-- end -->

## States

![A Luggage field with 31 kg and an error, and a faded Travellers field](images/number-field-states-light.png)

## Do and don't

- Do show the unit with `suffix`.
- Do say the limit in the help or the error: "At most 23 kg".

## Accessibility

- The arrow keys make the number larger and smaller.
- A screen reader says the label. The unit in `suffix` is not read out, so put it in the label or the help when it is not obvious.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::number(label, state)` | A number with a button to make it smaller and one to make it larger. The state holds its step and its ends. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". |
<!-- end -->
