---
title: One-time code
group: Fields
summary: Takes a short code, with a box for each character.
names: [Field::code]
also: [otp, input otp, pin input, verification code]
related: [text-field, number-field]
since: 0.1.0
---

## Example

![A field called Code with six boxes. Three have a digit](images/one-time-code-example-light.png)

<details>
<summary>Code</summary>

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
        Field::code("Code", &self.code).help("From the message we sent you")
    }
}
```
<!-- end -->

</details>

## States

![Six red boxes with an error under them, and six faded boxes](images/one-time-code-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(Field::code("Code", &wrong).error(Some("This code is too old. Ask for a new one.")))
    .child(Field::code("Code", &off).disabled(true))
```
<!-- end -->

</details>

## When to use

- For a code that is typed once, such as at sign in

## When not to use

- A text field, for a password

## Do and don't

- Do continue when the last character is typed.
- Do offer a new code beside the field.

## Keyboard

Tab reaches the field once, and Backspace removes the last character.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::code(label, state)` | A code of a few signs, each in its own box. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field, which a screen reader says after the label. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. A screen reader says it as it comes, and with the field when the user comes back to it. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. The value keeps 96px: a longer plain text is cut and shows in full in a tooltip. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". A screen reader says plain text after the label. A long one is cut as in `prefix`. |
<!-- end -->

</details>
