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

### AM and PM

For people who write the time that way, set `hour_cycle` on the state.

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

### Wrong and disabled

Say which times are possible with `error`, and turn the field off with `disabled`.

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

- For a few fixed times, use a [select](select.md).
- For how long something takes, use a [number field](number-field.md).
- For a day, use a [date field](date-field.md).

## Do and don't

- Do fill in a likely time. An empty field looks like midnight.
- Don't round what the user typed.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the field, which is one stop. |
| <kbd>←</kbd>, <kbd>→</kbd> | Moves between the hour and the minute. |
| <kbd>↑</kbd>, <kbd>↓</kbd> | Changes the part by one. |
| <kbd>0</kbd> to <kbd>9</kbd> | Types the hour and then the minute. |

## Accessibility

A screen reader finds the parts in one group with the label of the field.

## API

<details>
<summary>API</summary>

<!-- api -->
### Field

A form control with its label, help and error. Make the state with gpui-kit (`InputState`, `SelectState`, ...), keep it in your view, and listen to its events there.

| Name | What it does |
| --- | --- |
| `Field::time(label, state)` | A time of the day. The digits go to the hour and then to the minute, and the arrow keys change them. The state says whether it has seconds, or AM and PM. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field, which a screen reader says after the label. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. A screen reader says it as it comes, and with the field when the user comes back to it. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
<!-- end -->

</details>
