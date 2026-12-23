---
title: Date field
group: Fields
summary: Takes a day, or a first and a last day, from a calendar.
names: [Field::date]
related: [select, text-field]
since: 0.1.0
---

## When to use

- For a day that is near, where the day of the week matters.
- For a period, such as a stay in a hotel.

## When not to use

- For a date of birth, use a text field. Paging back 40 years in a calendar is slow.
- For Today, Tomorrow or Next week, use a segmented control or a menu.

## Example

![A field called Leaves with an open calendar under it](images/date-field-example-light.png)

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

## Variants

A state made with `range` takes a first and a last day.

<!-- code: states -->
```rust
// A period: the first and the last day.
let stay = window.use_keyed_state("stay", cx, DatePickerState::range);
let field = Field::date("Stay", &stay).placeholder("From and to");
```
<!-- end -->

## States

![A Stay field for two days, a Leaves field with an error, and a faded one](images/date-field-states-light.png)

## Do and don't

- Do limit the calendar to the days that can be chosen.
- Do show the date the way the user's language writes it.

## Accessibility

- Enter opens the calendar, the arrow keys go from day to day, and Escape closes it.
- A screen reader says the label and the date.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::date(label, state)` | A day, or a period with `DatePickerState::range`, from a calendar that opens under the field. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". |
<!-- end -->
