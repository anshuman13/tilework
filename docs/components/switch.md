---
title: Switch
group: Controls
summary: An on or off that applies at once.
names: [Switch, Toggle]
related: [checkbox, list-row, segmented-control]
since: 0.1.0
---

## When to use

- For a setting that works as soon as it is changed.
- In a list of settings, give a `SettingsRow` or `ListRow` a `Toggle`. The whole row is then the switch.

## When not to use

- In a form that is saved with a button, use a [`Checkbox`](checkbox.md).
- For a choice between two things that are not on and off, use a [`SegmentedControl`](segmented-control.md).

## Example

<!-- code: SwitchSample -->
```kotlin
var on by remember { mutableStateOf(true) }
Switch(on, { on = it }, label = "Quiet hours", hint = "From 22:00 to 7:00")
```
<!-- end -->

## States

![Switches that are on, off with a hint, small, and turned off in both positions](images/switch-states-light.png)

## Do and don't

- Do name the thing that is on: "Notifications".
- Do switch back and say why when the change could not be saved.
- Don't change the label with the state. "On" and "Off" beside a switch say it twice.
- Don't ask for confirmation, unless turning it off loses something.

## Accessibility

- The whole row toggles, and TalkBack reads the label and the state as one switch.
- When a row with a `Toggle` also opens a page, only the switch at its end toggles.

## API

### Switch

An on or off that applies at once; the whole row toggles.

| Name | Type | Default | What it does |
|---|---|---|---|
| `checked` | `Boolean` | required | Whether it is on. |
| `onCheckedChange` | `(Boolean) -> Unit` | required | Gets the new value after a tap. |
| `label` | `String` | required | The name above or beside it, which TalkBack reads. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `size` | `ChoiceSize` | `ChoiceSize.Md` | How large it is drawn; the row stays 48dp high. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |

### Toggle

Makes a `ListRow` or `SettingsRow` a switch: the whole row toggles and TalkBack reads it as one item. When the row has a tap of its own, only the switch toggles.

| Name | Type | Default | What it does |
|---|---|---|---|
| `checked` | `Boolean` | required | Whether the switch is on. |
| `enabled` | `Boolean` | `true` | Whether it can be changed. |
| `onChange` | `(Boolean) -> Unit` | required | Gets the new value after a tap. |
| `checked` | `Boolean,` | `none` | Whether the switch is on. |
| `enabled` | `Boolean = true,` | `none` | Whether it can be changed. |
| `onChange` | `(Boolean) -> Unit` | `none` | Gets the new value after a tap. |
