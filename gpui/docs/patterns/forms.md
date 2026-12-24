---
title: Forms
group: Patterns
summary: Asks for several things at once and saves them together.
also: [form layout, input, submit]
related: [text-field, checkbox, dialog, page]
since: 0.2.0
---

## How it works

![A form with the fields Name and Budget, and under them Cancel and a filled Save trip](images/forms-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let buttons = div()
    .flex()
    .justify_end()
    .gap(tokens::SPACE_8)
    .child(Button::new("cancel", "Cancel"))
    .child(Button::new("save", "Save trip").primary());
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(Field::text("Name", &name))
    .child(Field::text("Budget", &budget))
    .child(buttons)
```
<!-- end -->

</details>

- **Ask only what is needed.** Mark a field that must be filled in with `required`.
- **Say what is wrong at the field,** when the user presses Save.
- **Keep Save enabled.** It points to what is missing.

## When to use

- For values that only make sense together, such as a new trip

## When not to use

- A switch, for a setting that works at once
- A dialog, for one value

## Do and don't

- Do put the fields in one column.
- Do divide more than five fields with `kit::section`.
- Do name the button after what it does.
- Don't put a rule in a placeholder. It goes in `help`.

## Accessibility

- `Field::text` and the others name their control for a screen reader. `Field::new` does not.
- In a dialog, focus the first field with `Modal::focus`.
