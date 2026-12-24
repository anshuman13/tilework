---
title: Switch
group: Input
summary: An on or off that applies at once.
names: [Switch, Toggle]
related: [checkbox, list-row, segmented-control]
since: 0.1.0
---

## When to use

- For a setting that works as soon as it is changed.
- In a list of settings, give a `SettingsRow` or `ListRow` a `Toggle`. The whole row is then the switch.

## When not to use

- In a form that is saved with a button, use a [checkbox](checkbox.md).
- For a choice between two things that are not on and off, use a [segmented control](segmented-control.md).

## Example

![Quiet hours turned on, with its hours below](images/switch-example-light.png)

<!-- code: SwitchSample -->
```kotlin
var on by remember { mutableStateOf(true) }
Switch(on, { on = it }, label = "Quiet hours", hint = "From 22:00 to 7:00")
```
<!-- end -->

## Variants

### In settings

In a list of settings the whole row is the switch. Give a `SettingsRow` or a `ListRow` a `Toggle`.

![Language with its value, and quiet hours with a switch](images/switch-in-settings-light.png)

<!-- code: SettingsRowSample -->
```kotlin
var quiet by remember { mutableStateOf(true) }
Group {
    SettingsRow("Language", value = "English", onClick = {})
    Hairline()
    SettingsRow(
        "Quiet hours",
        hint = "From 22:00 to 7:00",
        toggle = Toggle(quiet) { quiet = it }
    )
}
```
<!-- end -->

### Small

For a setting that matters less than the ones around it. Set `size` to `ChoiceSize.Sm`; the row keeps its height.

![A small switch called Sounds](images/switch-small-light.png)

<!-- code: SmallSwitchSample -->
```kotlin
var sounds by remember { mutableStateOf(true) }
Switch(sounds, { sounds = it }, label = "Sounds", size = ChoiceSize.Sm)
```
<!-- end -->

## States

From top to bottom: on, not on with a hint, and two that cannot be changed. Say in the `hint` why one cannot be changed.

![Switches that are on, not on with a hint, and faded in both positions](images/switch-states-light.png)

## Do and don't

- Do name the thing that is on: "Notifications".
- Do switch back and say why when the change could not be saved.
- Don't change the label with the state. "On" and "Off" beside a switch say it twice.
- Don't ask for confirmation, unless turning it off loses something.

## Accessibility

- The whole row toggles, and TalkBack reads the label and the state as one switch.
- When a row with a `Toggle` also opens a page, only the switch at its end toggles.
- A long label wraps, and the switch stays beside its first line.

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
