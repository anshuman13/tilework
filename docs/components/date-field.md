---
title: Date field
group: Input
summary: A day or a period, picked in a calendar.
names: [DateField, DateRangeField, DateDialog, DateRangeDialog]
related: [time-field, select]
since: 0.1.0
---

## When to use

- For a day in a form, such as a due date.
- Use `DateRangeField` for a first and a last day, such as a trip.
- Use `DateDialog` or `DateRangeDialog` alone when a chip or a menu item asks for the day.

## When not to use

- For a time, use a [`TimeField`](time-field.md).
- For a day far away that people know by heart, such as a birthday, typing in a [`TextField`](text-field.md) is faster.
- For "today", "tomorrow" and "next week", offer them in a [`Menu`](menu.md) first.

## Example

<!-- code: DateFieldSample -->
```kotlin
var day by remember { mutableStateOf<LocalDate?>(LocalDate.of(2026, 5, 17)) }
DateField(day, { day = it }, label = "Due", clearable = true)
```
<!-- end -->

## Variants

### Day

![The dialog with a month and a chosen day](images/date-field-day-light.png)

The calendar opens on a tap.

### Period

![The dialog with a chosen period](images/date-field-period-light.png)

A first and a last day in one calendar.

<!-- code: DateRangeFieldSample -->
```kotlin
var trip by remember {
    mutableStateOf<ClosedRange<LocalDate>?>(LocalDate.of(2026, 7, 3)..LocalDate.of(2026, 7, 12))
}
DateRangeField(trip, { trip = it }, label = "Trip")
```
<!-- end -->

In the dialogs you name both buttons yourself, so the second one can also say "No date".

## States

![Date fields with a day, with an error, and turned off](images/date-field-states-light.png)

![Period fields with two days, empty with a hint, and turned off](images/date-field-periods-light.png)

- With `clearable` the second button of the dialog is Clear in place of Cancel.
- The main button for a period stays off until both days are picked.

## Do and don't

- Do pass `DateDialog` a day that is likely. A `DateField` without a value opens on today.
- Do set `format` when the weekday matters.
- Do check the day in your app and show the `error`. People can pick any day in the calendar.
- Don't ask for two separate days when they belong together.

## Accessibility

- TalkBack reads the label and the day, and that it is a button.
- The calendar can be switched to typing, with the pencil in the dialog.
- The day is written the way the language of the phone does it.

## API

### DateField

A day, picked in a `DateDialog`; with `clearable` the dialog can also take the day away.

| Name | Type | Default | What it does |
|---|---|---|---|
| `value` | `LocalDate?` | required | The day; null for none. |
| `onValueChange` | `(LocalDate?) -> Unit` | required | Gets the picked day, or null when it is cleared. |
| `label` | `String` | required | The name above or beside it, which TalkBack reads. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `placeholder` | `String` | `LocalStrings.current.choose` | Muted text while it is empty. |
| `format` | `(LocalDate) -> String` | `::mediumDate` | Writes the day in the box. |
| `clearable` | `Boolean` | `false` | Gives the dialog a Clear button in place of Cancel. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `error` | `String?` | `null` | What is wrong, in red below it in place of the hint. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |

### DateRangeField

A period from one day to another, picked in a `DateRangeDialog`; `clearable` is as in `DateField`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `value` | `ClosedRange<LocalDate>?` | required | The first and the last day; null for none. |
| `onValueChange` | `(ClosedRange<LocalDate>?) -> Unit` | required | Gets the picked period, or null when it is cleared. |
| `label` | `String` | required | The name above or beside it, which TalkBack reads. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `placeholder` | `String` | `LocalStrings.current.choose` | Muted text while it is empty. |
| `format` | `(LocalDate) -> String` | `::mediumDate` | Writes each of the two days in the box. |
| `clearable` | `Boolean` | `false` | Gives the dialog a Clear button in place of Cancel. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `error` | `String?` | `null` | What is wrong, in red below it in place of the hint. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |

### DateDialog

Asks for a day; `onDismissButton` is the second button, so it can also mean "No date".

| Name | Type | Default | What it does |
|---|---|---|---|
| `initial` | `LocalDate` | required | The day that is chosen at first. |
| `confirm` | `String` | required | The text of the main button. |
| `dismiss` | `String` | required | The text of the second button. |
| `onConfirm` | `(LocalDate?) -> Unit` | required | Gets the day; close the dialog here. |
| `onDismissButton` | `() -> Unit` | required | Runs after a tap on the second button. |
| `onDismiss` | `() -> Unit` | required | Runs when it is closed with Back or a tap outside; take it off the page here. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### DateRangeDialog

Asks for a period; the button stays off until both ends are picked. `onDismissButton` is the second button.

| Name | Type | Default | What it does |
|---|---|---|---|
| `initial` | `ClosedRange<LocalDate>?` | required | The period that is chosen at first; null for none. |
| `confirm` | `String` | required | The text of the main button. |
| `dismiss` | `String` | required | The text of the second button. |
| `onConfirm` | `(ClosedRange<LocalDate>) -> Unit` | required | Gets the period; close the dialog here. |
| `onDismissButton` | `() -> Unit` | required | Runs after a tap on the second button. |
| `onDismiss` | `() -> Unit` | required | Runs when it is closed with Back or a tap outside; take it off the page here. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
