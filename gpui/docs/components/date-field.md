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

![A field called Leaves with an open calendar under it](images/date-field-example-light.png)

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

A state made with `range` takes a first and a last day.

![A field called Stay with the text From and to](images/date-field-range-light.png)

<details>
<summary>Code</summary>

<!-- code: range -->
```rust
let stay = window.use_keyed_state("stay", cx, DatePickerState::range);
Field::date("Stay", &stay)
    .placeholder("From and to")
```
<!-- end -->

</details>

## States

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

- A text field, for a date of birth
- A segmented control, for Today or Tomorrow

## Do and don't

- Do limit the calendar to the days that can be chosen.
- Do write the date the way the user's language does.

## Keyboard

Enter opens the calendar and chooses the filled day. Arrows move a day or week, Page Up and Down a month. Escape closes.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::date(label, state)` | A day, or a period with `DatePickerState::range`, from a calendar that opens under the field. Make the state after `init`, or the keys do not reach its days. |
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
