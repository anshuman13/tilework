---
title: Date field
group: Fields
summary: Takes a day, or a first and a last day, from a calendar.
names: [Field::date]
also: [date picker, calendar, date range]
related: [select, text-field]
since: 0.1.0
---

## Example

![A field called Leaves with 14 May 2027, and an open calendar under it](images/date-field-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Trip {
    leaves: Entity<DatePickerState>,
}

impl Trip {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            leaves: cx.new(|cx| {
                let mut state = DatePickerState::new(window, cx).date_format("%-d %b %Y");
                state.set_date(date(2027, 5, 14), window, cx);
                state
            }),
        }
    }
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::date("Leaves", &self.leaves)
    }
}
```
<!-- end -->

</details>

## Variants

### First and last day

For a stay or a trip, make the state with `range`. The first click takes the first day and the second the last.

![A field called Stay from 14 to 18 May 2027, and under it a calendar with those days marked](images/date-field-range-light.png)

<details>
<summary>Code</summary>

<!-- code: range -->
```rust
let stay = window.use_keyed_state("stay", cx, |window, cx| {
    let mut state = DatePickerState::range(window, cx).date_format("%-d %b %Y");
    state.set_date((date(2027, 5, 14), date(2027, 5, 18)), window, cx);
    state
});
Field::date("Stay", &stay)
    .placeholder("From and to")
```
<!-- end -->

</details>

## States

### Wrong and disabled

Say which day is missing with `error`, and turn the field off with `disabled`.

![A Leaves field with an error, and a faded one](images/date-field-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(Field::date("Leaves", &wrong).error(Some("Choose the day you leave")))
    .child(Field::date("Comes back", &fixed).disabled(true))
```
<!-- end -->

</details>

## When to use

- For a day that is near
- For a period, such as a hotel stay

## When not to use

- For a day people know by heart, such as a birthday, use a [text field](text-field.md).
- For Today or Tomorrow, use a [segmented control](segmented-control.md).
- For a time, use a [time field](time-field.md).

## Do and don't

- Do limit the calendar to the days that can be chosen.
- Do write the date the way the user's language does.
- Don't use two fields for the first and the last day.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Enter</kbd> | Opens the calendar, and chooses the filled day. |
| <kbd>←</kbd>, <kbd>→</kbd>, <kbd>↑</kbd>, <kbd>↓</kbd> | Moves by a day or a week. |
| <kbd>Page Up</kbd>, <kbd>Page Down</kbd> | Moves by a month. |
| <kbd>Escape</kbd> | Closes the calendar. |

## Accessibility

A screen reader says the label with the help or error after it.

## API

<details>
<summary>API</summary>

<!-- api -->
### Field

A form control with its label, help and error. Make the state with gpui-kit (`InputState`, `SelectState`, ...), keep it in your view, and listen to its events there.

| Name | What it does |
| --- | --- |
| `Field::date(label, state)` | A day, or a period with `DatePickerState::range`, from a calendar that opens under the field. Make the state after `init`, or the keys do not reach its days. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field, which a screen reader says after the label. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. A screen reader says it as it comes, and with the field when the user comes back to it. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
<!-- end -->

</details>
