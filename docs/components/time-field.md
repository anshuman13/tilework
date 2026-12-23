---
title: Time field
group: Fields
summary: Takes a time of the day, part by part.
names: [Field::time]
related: [date-field, text-field, select]
since: 0.2.0
---

## When to use

- For an exact time, such as when a train leaves.
- Beside a date field when both the day and the time matter.

## When not to use

- For a few fixed times, such as the tables a restaurant has left, use a select or chips.
- For how long something takes, use a number field with "min" after it.

## Example

![A field called Check in with 15:30, where 15 is marked](images/time-field-example-light.png)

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
        Field::time("Check in", &self.check_in).help("The desk is open until 22:00")
    }
}
```
<!-- end -->

## Variants

A state made with `hour_cycle` can have AM and PM, and one made with `precision` can have seconds.

<!-- code: states -->
```rust
let wake = window.use_keyed_state("wake", cx, |window, cx| {
    TimeFieldState::new(window, cx).hour_cycle(HourCycle::H12)
});
let field = Field::time("Wake me", &wake);
```
<!-- end -->

## States

![A Wake me field with AM, a Dinner field with an error, and a faded one](images/time-field-states-light.png)

## Do and don't

- Do use the 12 or 24 hour clock the user has.
- Do fill in a likely time. The field always has one, so an empty one looks like midnight.
- Don't round what the user typed. Say what is wrong with it.

## Accessibility

- Tab reaches the field once. The left and right keys go from part to part, and up and down change the part.
- Digits fill the hour and then the minute.
- A screen reader says the label and the time.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::time(label, state)` | A time of the day. The digits go to the hour and then to the minute, and the arrow keys change them. The state says whether it has seconds, or AM and PM. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". |
<!-- end -->
