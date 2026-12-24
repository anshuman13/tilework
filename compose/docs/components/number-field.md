---
title: Number field
group: Input
summary: A whole number with buttons for one less and one more.
names: [NumberField]
related: [slider, text-field]
since: 0.1.0
---

## When to use

- For a count people change by a little: guests, copies, days.

## When not to use

- For a value where a rough choice is enough, use a [slider](slider.md).
- For a phone number, a postal code or an amount with decimals, use a [text field](text-field.md) with the right keyboard.
- For a code from a message, use a [one-time code](one-time-code.md).

## Example

![A field called Guests with a 4 and buttons for less and more](images/number-field-example-light.png)

<!-- code: NumberFieldSample -->
```kotlin
var guests by remember { mutableStateOf<Int?>(4) }
NumberField(guests, { guests = it }, label = "Guests", range = 1..12, hint = "At most 12")
```
<!-- end -->

## States

From top to bottom: filled with a hint, empty, with an error, and off. A button turns off at the end of the `range`. A typed number outside it counts as the nearest end, so your app never gets a number it has to refuse. An empty field gives null, and a tap on either button then starts at 0, or at the end of the `range` nearest to it.

![Number fields with a value and a hint, empty, with an error, and turned off](images/number-field-states-light.png)

## Do and don't

- Do set a `range`, and say it in the `hint` when it is not obvious.
- Do start with the most common number.
- Don't use it for large numbers that take many taps. Set `step`, or take another field.

## Accessibility

- The buttons are read as "Decrease" and "Increase". The words are fields of `Strings`.
- TalkBack reads the label together with the number.
- It takes digits only, and a minus when the `range` starts below 0.

## API

### NumberField

A whole number with buttons for one `step` less or more; what is typed is kept inside `range`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `value` | `Int?` | required | The number; null while the box is empty. |
| `onValueChange` | `(Int?) -> Unit` | required | Gets the number, already inside `range`; null when the box is emptied. |
| `label` | `String` | required | The name above or beside it, which TalkBack reads. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `range` | `IntRange` | `0..Int.MAX_VALUE` | The lowest and the highest number. |
| `step` | `Int` | `1` | How much one tap on a button adds or takes away. |
| `placeholder` | `String` | `""` | Muted text while it is empty. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `error` | `String?` | `null` | What is wrong, in red below it in place of the hint. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
