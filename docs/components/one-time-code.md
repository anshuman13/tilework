---
title: One-time code
group: Fields
summary: Takes a short code, with a box for each sign.
names: [Field::code]
related: [text-field, number-field]
since: 0.1.0
---

## When to use

- For a code from a message or an app that is typed once, such as at sign in.

## When not to use

- For a password, use a text field with a masked state.

## Example

![A field called Code with six boxes. Three have a digit](images/one-time-code-example-light.png)

The state says how many signs there are.

<!-- code: example -->
```rust
struct SignIn {
    code: Entity<OtpState>,
}

impl SignIn {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            code: cx.new(|cx| OtpState::new(6, window, cx).default_value("493")),
        }
    }
}

impl Render for SignIn {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::code("Code", &self.code).help("Six digits, from the message we sent you")
    }
}
```
<!-- end -->

## States

![Six boxes with an error under them, and six faded boxes](images/one-time-code-states-light.png)

The error stands under the boxes. The boxes themselves do not turn red.

## Do and don't

- Do go on by yourself when the last sign is in.
- Do offer a new code beside the field.
- Do say where the code was sent.

## Accessibility

- The boxes are one stop for Tab.
- The field has no name for a screen reader yet, so say in the text before it what to type.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::code(label, state)` | A code of a few signs, each in its own box. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". |
<!-- end -->
