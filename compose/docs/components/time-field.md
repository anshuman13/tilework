---
title: Time field
group: Input
summary: A time of day, picked on a 24-hour clock.
names: [TimeField, TimeDialog]
related: [date-field]
since: 0.1.0
---

## When to use

- For a time in a form, such as when something starts.
- Use `TimeDialog` alone when a chip or a menu item asks for the time.

## When not to use

- For a day, use a [date field](date-field.md).
- For how long something takes, use a [number field](number-field.md) with minutes.
- For many times after each other, a [text field](text-field.md) is faster. The time is picked on the clock and cannot be typed.

## Example

![A field called Wake up with 07:30](images/time-field-example-light.png)

<!-- code: TimeFieldSample -->
```kotlin
var time by remember { mutableStateOf<LocalTime?>(LocalTime.of(7, 30)) }
TimeField(time, { time = it }, label = "Wake up")
```
<!-- end -->

## Variants

### Clock

It opens on a tap on the field, always with 24 hours. Use a `TimeDialog` alone when a chip or a menu item asks for the time.

![A clock with 7 chosen and the time 07:30 above it](images/time-field-clock-light.png)

<!-- code: TimeDialogSample -->
```kotlin
var time by remember { mutableStateOf(LocalTime.of(7, 30)) }
var open by remember { mutableStateOf(true) }
if (open) {
    TimeDialog(
        title = "Wake up",
        hour = time.hour,
        minute = time.minute,
        confirm = "Set",
        dismiss = "Cancel",
        onConfirm = { hour, minute ->
            time = LocalTime.of(hour, minute)
            open = false
        },
        onDismissButton = { open = false },
        onDismiss = { open = false }
    )
}
```
<!-- end -->

## States

From top to bottom: filled, with an error, and off. A time cannot be taken away again. For that, use a `TimeDialog` with "No time" as its second button.

![Time fields with a time, with an error, and turned off](images/time-field-states-light.png)

## Do and don't

- Do start with a time that is likely. Without a value the dialog opens on the time now.
- Don't use it when only a rough time matters. Offer "Morning" and "Evening" in a `SegmentedControl`.

## Accessibility

- TalkBack reads the label and the time, and that it is a button.
- It always shows 24 hours, also on a phone that is set to 12.

## API

### TimeField

A time of day on a 24-hour clock, picked in a `TimeDialog`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `value` | `LocalTime?` | required | The time; null for none. |
| `onValueChange` | `(LocalTime) -> Unit` | required | Gets the picked time. |
| `label` | `String` | required | The name above or beside it, which TalkBack reads. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `placeholder` | `String` | `LocalStrings.current.choose` | Muted text while it is empty. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `error` | `String?` | `null` | What is wrong, in red below it in place of the hint. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |

### TimeDialog

Asks for a time on a 24-hour clock; `onDismissButton` is the second button.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | What the time is for. |
| `hour` | `Int` | required | The hour that is chosen at first, 0 to 23. |
| `minute` | `Int` | required | The minute that is chosen at first. |
| `confirm` | `String` | required | The text of the main button. |
| `dismiss` | `String` | required | The text of the second button. |
| `onConfirm` | `(Int, Int) -> Unit` | required | Gets the hour and the minute; close the dialog here. |
| `onDismissButton` | `() -> Unit` | required | Runs after a tap on the second button. |
| `onDismiss` | `() -> Unit` | required | Runs when it is closed with Back or a tap outside; take it off the page here. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
