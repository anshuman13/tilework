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

### Wrong and disabled

Say what to do next with `error`, and turn the field off with `disabled` while you check the code.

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

- For a password, use a [text field](text-field.md).
- For a count, use a [number field](number-field.md).

## Do and don't

- Do continue when the last character is typed.
- Do offer a new code beside the field.
- Don't clear the code when the connection fails.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the field, which is one stop. |
| <kbd>Backspace</kbd> | Removes the last character. |

## Accessibility

A screen reader finds one field with its label, and not six boxes.

## API

<details>
<summary>API</summary>

<!-- api -->
### Field

A form control with its label, help and error. Make the state with gpui-kit (`InputState`, `SelectState`, ...), keep it in your view, and listen to its events there.

| Name | What it does |
| --- | --- |
| `Field::code(label, state)` | A code of a few signs, each in its own box. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field, which a screen reader says after the label. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. A screen reader says it as it comes, and with the field when the user comes back to it. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
<!-- end -->

</details>
