---
title: Time field
group: Fields
summary: Takes a time of the day, part by part.
names: [Field::time]
also: [time picker, clock]
related: [date-field, text-field, select]
since: 0.2.0
---

## Example

![A field called Check in with 15:30, where 15 is marked](images/time-field-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Stay {
    check_in: Entity<TimeFieldState>,
}

impl Stay {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            check_in: cx.new(|cx| {
                let mut state = TimeFieldState::new(window, cx);
                state.set_time(time(15, 30, 0, 0), window, cx);
                state
            }),
        }
    }
}

impl Render for Stay {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::time("Check in", &self.check_in)
    }
}
```
<!-- end -->

</details>

## Variants

`hour_cycle` gives AM and PM.

![A Wake me field with 7:00 AM](images/time-field-half-day-light.png)

<details>
<summary>Code</summary>

<!-- code: half-day -->
```rust
let wake = window.use_keyed_state("wake", cx, |window, cx| {
    let mut state = TimeFieldState::new(window, cx).hour_cycle(HourCycle::H12);
    state.set_time(time(7, 0, 0, 0), window, cx);
    state
});
Field::time("Wake me", &wake)
```
<!-- end -->

</details>

## States

![A Dinner field with an error, and a faded one](images/time-field-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(Field::time("Dinner", &wrong).error(Some("The kitchen opens at 17:00")))
    .child(Field::time("Check out", &fixed).disabled(true))
```
<!-- end -->

</details>

## When to use

- For an exact time

## When not to use

- A select, for a few fixed times
- A number field, for how long something takes

## Do and don't

- Do fill in a likely time. An empty field looks like midnight.
- Don't round what the user typed.

## Keyboard

Tab reaches the field once. The arrow keys move between the parts and change them.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::time(label, state)` | A time of the day. The digits go to the hour and then to the minute, and the arrow keys change them. The state says whether it has seconds, or AM and PM. |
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
