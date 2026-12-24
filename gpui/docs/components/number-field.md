---
title: Number field
group: Fields
summary: Takes an amount, by typing or with buttons for less and more.
names: [Field::number]
also: [number input, stepper, spin button]
related: [text-field, slider]
since: 0.1.0
---

## Example

![A field called Nights with 3 between a minus and a plus](images/number-field-example-light.png)

<details>
<summary>Code</summary>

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
        Field::number("Nights", &self.nights)
    }
}
```
<!-- end -->

</details>

## States

### Wrong and disabled

Say the limit with `error` when the number is too large, and turn the field off with `disabled`.

![A Luggage field with 31 kg and an error, and a faded Travellers field](images/number-field-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(
        Field::number("Luggage", &weight)
            .suffix("kg")
            .error(Some("At most 23 kg")),
    )
    .child(Field::number("Travellers", &fixed).disabled(true))
```
<!-- end -->

</details>

## When to use

- For a number the user knows, such as nights or kilos

## When not to use

- For a rough amount, use a [slider](slider.md).
- For a phone number or a postal code, use a [text field](text-field.md).
- For a code from a message, use a [one-time code](one-time-code.md).

## Do and don't

- Do show the unit with `suffix`.
- Do say the limit, such as "At most 23 kg".
- Don't change the number the user typed without saying so.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the field. |
| <kbd>↑</kbd>, <kbd>↓</kbd> | Makes the number larger or smaller by a step. |

## Accessibility

A screen reader says a plain text `suffix` after the label.

## API

<details>
<summary>API</summary>

<!-- api -->
### Field

A form control with its label, help and error. Make the state with gpui-kit (`InputState`, `SelectState`, ...), keep it in your view, and listen to its events there.

| Name | What it does |
| --- | --- |
| `Field::number(label, state)` | A number with a button to make it smaller and one to make it larger. The state holds its step and its ends. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field, which a screen reader says after the label. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. A screen reader says it as it comes, and with the field when the user comes back to it. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. The value keeps 96px: a longer plain text is cut and shows in full in a tooltip. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". A screen reader says plain text after the label. A long one is cut as in `prefix`. |
<!-- end -->

</details>
