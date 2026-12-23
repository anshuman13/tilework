---
title: Choosing a field
group: Patterns
summary: Which control to take for a choice, by how many values there are.
related: [radio-group, segmented-control, select, combobox, checkbox, switch]
since: 0.2.0
---

## When to use

- When the user picks from values you know. For anything they make up, use a text field.

## How it works

| What is asked | Values | Component |
| --- | --- | --- |
| One | 2 to 6 short ones | `Choices::segments` |
| One | up to 6 that need a line of explanation | `Choices::radio` |
| One | 7 to 12, or fewer where room is scarce | `Field::select` |
| One | more than 12 | `Field::combobox`, or a select that is `searchable` |
| Several | up to 6 | a `Checkbox` for each |
| Several | more than 6 | `Field::combobox` with `multiple` |
| Yes or no, works at once | | `Switch` |
| Yes or no, saved with a form | | `Checkbox` |
| A number on a scale, where near enough is fine | | `Field::slider` |
| An exact number | | `Field::number` |

### One of several values

![A segmented control with Day, Week and Month, two radio buttons with a line of help each, and a select with a city](images/choosing-a-field-one-light.png)

<!-- code: one -->
```rust
let rooms = [
    Choice::new("Single").help("One bed, 14 m²"),
    Choice::new("Double").help("One wide bed, 20 m²"),
];
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_24)
    // A few short values, all in sight.
    .child(Field::new(
        "Show",
        Choices::segments("show", "Show", ["Day", "Week", "Month"], 1),
    ))
    // A few values that need a line each.
    .child(Field::new("Room", Choices::radio("room", "Room", rooms, 0)))
    // More values, of which only the chosen one matters.
    .child(Field::select("City", &city))
```
<!-- end -->

Values in sight are quicker to compare than values behind a click. Take a select when only the chosen one matters afterwards.

### More than one

![Two checkboxes under Extras, and a field called Stops that says Add cities](images/choosing-a-field-several-light.png)

<!-- code: several -->
```rust
let extras = div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_8)
    .child(Checkbox::new("breakfast", "Breakfast", true))
    .child(Checkbox::new("late", "Late check-out", false));
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_24)
    .child(Field::new("Extras", extras))
    .child(Field::combobox("Stops", &stops).placeholder("Add cities"))
```
<!-- end -->

### What each can do

| | Radio | Segments | Select | Combobox | Checkboxes |
| --- | --- | --- | --- | --- | --- |
| Several at once | no | no | no | yes | yes |
| Search | no | no | yes | yes | no |
| Help under a value | yes | no | no | no | yes |
| All values in sight | yes | yes | no | no | yes |

## Do and don't

- Do choose the usual answer beforehand, when there is one.
- Do order values the way people look for them: by size, by day, or from A to Z.
- Do add "None" when it can be left open. A radio button cannot be cleared.
- Don't use a select for two values. Show both.
- Don't mix a switch into a form that has a Save button.

## Accessibility

- Give the group a label, which `Choices` and `Field` take as their first text.
- In radio buttons and segments the arrow keys move the choice, so Tab passes the whole group in one step.
- `Field::combobox` has no name for a screen reader yet. Where that matters, take a `searchable` select.
