---
title: Text field
group: Fields
summary: Takes one line of text, with a label above and help or an error below.
names: [Field::text, Field::new, kit::field]
also: [text input, input group, form control, form row, label, password field]
related: [text-area, search-field, number-field]
since: 0.1.0
---

## Example

![A field called Name with the grey example text Weekend in Oslo and a line of help](images/text-field-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Form {
    name: Entity<InputState>,
}

impl Form {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Weekend in Oslo")),
        }
    }
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::text("Name", &self.name).help("Shown in the list of trips")
    }
}
```
<!-- end -->

</details>

## Variants

### Icon and unit

Show what belongs in the field with an icon as its `prefix`, or the unit as its `suffix`.

![A Website field that starts with a globe, and a Weight field that ends in kg](images/text-field-parts-light.png)

<details>
<summary>Code</summary>

<!-- code: parts -->
```rust
let globe = kit::icon("globe", tokens::ICON, c.fg_muted);
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(Field::text("Website", &site).prefix(globe))
    .child(Field::text("Weight", &weight).suffix("kg"))
```
<!-- end -->

</details>

### Password

For a secret, make the state `masked`. The field then shows dots.

![A Password field with dots, and the help At least 10 characters](images/text-field-password-light.png)

<details>
<summary>Code</summary>

<!-- code: password -->
```rust
let secret = window.use_keyed_state("secret", cx, |window, cx| {
    InputState::new(window, cx).masked(true).default_value("night train")
});
Field::text("Password", &secret)
    .help("At least 10 characters")
```
<!-- end -->

</details>

## States

### Required, wrong and disabled

Mark a field with `required`, say what is wrong with `error`, and turn it off with `disabled`.

![Name with a red star, Email with a red border and an error, and Kind faded](images/text-field-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(Field::text("Name", &name).required())
    .child(Field::text("Email", &email).error(Some("This is not a whole address")))
    .child(Field::text("Kind", &kind).disabled(true))
```
<!-- end -->

</details>

## When to use

- For a short text, such as a name
- For a password, with a state that is `masked`

## When not to use

- For more than one line, use a [text area](text-area.md).
- For an amount, use a [number field](number-field.md).
- To search a list, use a [search field](search-field.md).

## Do and don't

- Do wait until the user saves before you check it.
- Do say how to fix it, such as "Give the trip a name".
- Don't use the placeholder as the label. It goes when the user types.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the field, past a disabled one. |
| <kbd>←</kbd>, <kbd>→</kbd>, <kbd>Home</kbd>, <kbd>End</kbd> | Moves the cursor in the text. |

## Accessibility

- Every field needs a label. `label_hidden` hides it but still reads it out, with the help or error after it.
- In `kit::field`, name the control yourself.

## API

<details>
<summary>API</summary>

<!-- api -->
### Field

A form control with its label, help and error. Make the state with gpui-kit (`InputState`, `SelectState`, ...), keep it in your view, and listen to its events there.

| Name | What it does |
| --- | --- |
| `Field::text(label, state)` | A line of text. A state that is `masked` makes it a password field. |
| `Field::new(label, control)` | Any other control under a label, such as `Choices` or a row of `Checkbox`es. It shows by itself that it is disabled. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field, which a screen reader says after the label. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. A screen reader says it as it comes, and with the field when the user comes back to it. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. The value keeps 96px: a longer plain text is cut and shows in full in a tooltip. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". A screen reader says plain text after the label. A long one is cut as in `prefix`. |

### Functions

| Name | What it does |
| --- | --- |
| `kit::field(c)` | A rounded field around an input, as the search boxes use. |
<!-- end -->

</details>
