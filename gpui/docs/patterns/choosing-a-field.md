---
title: Choosing a field
group: Patterns
summary: Which control to use, based on how many values there are.
also: [input, form control, which control]
related: [radio-group, segmented-control, select, combobox, checkbox, switch]
since: 0.2.0
---

## How it works

![A segmented control with Day, Week and Month, over a select with a city](images/choosing-a-field-one-light.png)

<details>
<summary>Code</summary>

<!-- code: one -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_24)
    // A few short values, all in sight.
    .child(Field::new(
        "Show",
        Choices::segments("show", "Show", ["Day", "Week", "Month"], 1),
    ))
    // More values, of which only the chosen one matters.
    .child(Field::select("City", &city))
```
<!-- end -->

</details>

- **Up to 5 values:** show them all with `Choices::segments` for up to 4 short ones, or with `Choices::radio`.
- **Up to 15:** hide them in a `Field::select`.
- **More:** let people search in a `Field::combobox`.

### Several values

Past six, use a `Field::combobox` with `multiple`.

![Two checkboxes under Extras: Breakfast is ticked, Late check-out is not](images/choosing-a-field-several-light.png)

<details>
<summary>Code</summary>

<!-- code: several -->
```rust
let extras = div()
    .id("extras")
    .role(Role::Group)
    .aria_label("Extras")
    .flex()
    .flex_col()
    .gap(tokens::SPACE_8)
    .child(Checkbox::new("breakfast", "Breakfast", true))
    .child(Checkbox::new("late", "Late check-out", false));
Field::new("Extras", extras)
```
<!-- end -->

</details>

## When to use

- A `Switch`, for yes or no at once
- A `Checkbox`, for yes or no in a form with Save
- `Field::number`, for an exact number
- `Field::slider`, where near enough is fine

## Do and don't

- Do choose the usual answer beforehand.
- Do order values by size, by day, or from A to Z.
- Do add "None" when it can be left open.

## Accessibility

- `Field::new` only shows its label. Give a group of checkboxes an `aria_label`.
