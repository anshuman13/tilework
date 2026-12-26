---
title: Checkbox
group: Input
summary: A yes or no that is saved with a form, or one of several picks.
names: [Checkbox, TriStateCheckbox, ChoiceSize, TickMark]
related: [switch, radio-group, combobox]
since: 0.1.0
---

## When to use

- In a form, for a yes or no that counts once the form is saved.
- For several picks out of a short list.
- To agree to something.

## When not to use

- For something that applies at once, use a [switch](switch.md).
- For one pick out of a few, use a [radio group](radio-group.md).
- For several picks out of a long list, use a [combobox](combobox.md).

## Example

![A ticked box called "Remind me" with a hint below](images/checkbox-example-light.png)

<!-- code: CheckboxSample -->
```kotlin
var checked by remember { mutableStateOf(true) }
Checkbox(checked, { checked = it }, label = "Remind me", hint = "One hour before")
```
<!-- end -->

## Variants

### All, some or none

One box above a list ticks all of it, and shows a dash when only some are ticked. Use a `TriStateCheckbox` and pass null for the dash.

![All seeds with a dash, Beans ticked and Dill not](images/checkbox-all-some-or-none-light.png)

<!-- code: TriStateCheckboxSample -->
```kotlin
val all = setOf("Beans", "Dill")
var done by remember { mutableStateOf(setOf("Beans")) }
Column {
    TriStateCheckbox(
        checked = if (done.isEmpty()) false else if (done == all) true else null,
        onClick = { done = if (done == all) emptySet() else all },
        label = "All seeds"
    )
    all.forEach { seed ->
        val flip = { done = if (seed in done) done - seed else done + seed }
        Checkbox(seed in done, { flip() }, label = seed)
    }
}
```
<!-- end -->

### Small

For a choice that matters less than the rest of the form. Set `size` to `ChoiceSize.Sm`; the row keeps its height.

![A small box called "Print it too"](images/checkbox-small-light.png)

<!-- code: SmallCheckboxSample -->
```kotlin
var print by remember { mutableStateOf(true) }
Checkbox(print, { print = it }, label = "Print it too", size = ChoiceSize.Sm)
```
<!-- end -->

### In a row of your own

Only the box, for a row that takes the tap. Use a `TickMark`.

![A ticked box before "Print the tickets"](images/checkbox-in-a-row-of-your-own-light.png)

<!-- code: TickMarkSample -->
```kotlin
var on by remember { mutableStateOf(true) }
ListRow("Print the tickets", "Two pages", leading = { TickMark(on) }, onClick = { on = !on })
```
<!-- end -->

## States

From top to bottom: ticked, not ticked with a hint, with an error, and off.

![Checkboxes that are on, off with a hint, off with an error, and turned off](images/checkbox-states-light.png)

## Do and don't

- Do write the label as something that is true when it is ticked: "Remind me".
- Do let a tap on the dash tick all of them.
- Don't write a label with a "not" in it.
- Don't tick a box that agrees to something for people.

## Accessibility

- The whole row toggles and is read as one checkbox with its label.
- A row is at least 48dp high, also with `ChoiceSize.Sm`.
- A long label wraps, and the box stays beside its first line.
- TalkBack reads the hint or the error with the label.

## API

### Checkbox

A yes or no that is saved with a form, or one of several picks; the whole row toggles.

| Name | Type | Default | What it does |
|---|---|---|---|
| `checked` | `Boolean` | required | Whether it is on. |
| `onCheckedChange` | `(Boolean) -> Unit` | required | Gets the new value after a tap. |
| `label` | `String` | required | The name above or beside it, which TalkBack reads. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `error` | `String?` | `null` | What is wrong, in red below it in place of the hint. |
| `size` | `ChoiceSize` | `ChoiceSize.Md` | How large it is drawn; the row stays 48dp high. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |

### TriStateCheckbox

The checkbox above a list of checkboxes; `checked` is null when only some of them are on.

| Name | Type | Default | What it does |
|---|---|---|---|
| `checked` | `Boolean?` | required | On, off, or null for some. |
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `label` | `String` | required | The name above or beside it, which TalkBack reads. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |

### ChoiceSize

How large a checkbox or switch is drawn; the row stays 48dp high with `Sm` too.

Values: `Sm`, `Md`.

### TickMark

Only the box of a `Checkbox`, for a row of your own that takes the tap.

| Name | Type | Default | What it does |
|---|---|---|---|
| `on` | `Boolean` | required | Whether it is ticked. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
