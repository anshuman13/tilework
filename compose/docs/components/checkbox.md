---
title: Checkbox
group: Input
summary: A yes or no that is saved with a form, or one of several picks.
names: [Checkbox, TriStateCheckbox, ChoiceSize]
related: [switch, radio-group, combobox]
since: 0.1.0
---

## When to use

- In a form, for a yes or no that counts once the form is saved.
- For several picks out of a short list.
- To agree to something.

## When not to use

- For something that applies at once, use a [`Switch`](switch.md).
- For one pick out of a few, use a [`RadioGroup`](radio-group.md).
- For several picks out of a long list, use a [`MultiCombobox`](combobox.md).

## Example

<!-- code: CheckboxSample -->
```kotlin
var checked by remember { mutableStateOf(true) }
Checkbox(checked, { checked = it }, label = "Remind me", hint = "One hour before")
```
<!-- end -->

## Variants

### All, some or none

![A checkbox that is on for all, one with a dash for some and one that is off](images/checkbox-three-states-light.png)

One box above a list, with a dash for some.

A `TriStateCheckbox` stands above a list of checkboxes.

<!-- code: TriStateCheckboxSample -->
```kotlin
var done by remember { mutableStateOf(setOf("Beans")) }
val all = setOf("Beans", "Dill")
Column {
    TriStateCheckbox(
        checked = if (done.size == all.size) true else if (done.isEmpty()) false else null,
        onClick = { done = if (done == all) emptySet() else all },
        label = "All seeds"
    )
    all.forEach { seed ->
        Checkbox(seed in done, { done = if (it) done + seed else done - seed }, label = seed)
    }
}
```
<!-- end -->

## States

![Checkboxes that are on, off with a hint, off with an error, on and turned off, and small](images/checkbox-states-light.png)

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
