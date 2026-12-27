---
title: Switch
group: Controls
summary: Turns a setting on or off at once.
names: [Switch, kit::toggle]
also: [toggle]
related: [checkbox, segmented-control, list-row]
since: 0.1.0
---

## Example

![The word Delays, and a switch that is on at the right](images/switch-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Settings {
    alerts: bool,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Switch::new("alerts", "Delays", self.alerts).on_change(cx.listener(|settings, on, _, cx| {
            settings.alerts = *on;
            cx.notify();
        }))
    }
}
```
<!-- end -->

</details>

## Variants

### In a list

In a list of settings, `kit::toggle` is the switch without its text, for a row that has its own.

![A list with Delays switched on and Offers switched off](images/switch-bare-light.png)

<details>
<summary>Code</summary>

<!-- code: bare -->
```rust
let rows = [("Delays", true), ("Offers", false)].map(|(name, on)| {
    kit::still_row(name)
        .child(kit::lines(name, None, &c))
        .child(kit::toggle("switch", name, on, &c).on_click(|_, _, _| println!("changed")))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

</details>

### In a small panel

In a small panel of settings, `quiet` gives the switch small muted text and no room around it.

![Past trips switched on and Empty months switched off, in small grey text](images/switch-quiet-light.png)

<details>
<summary>Code</summary>

<!-- code: quiet -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_8)
    .child(Switch::new("past", "Past trips", true).quiet())
    .child(Switch::new("empty", "Empty months", false).quiet())
```
<!-- end -->

</details>

## States

### Off and disabled

Use `disabled` for a setting that cannot be changed now. It keeps showing whether it is on.

![A switch that is off, and a faded one that is on](images/switch-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_8)
    .child(Switch::new("off", "Off", false))
    .child(Switch::new("fixed", "Disabled", true).disabled(true))
```
<!-- end -->

</details>

## When to use

- For a setting that works as soon as it is changed

## When not to use

- In a form with a Save button, use a [checkbox](checkbox.md).
- For two things with names of their own, use a [segmented control](segmented-control.md).

## Do and don't

- Do put it back if the change cannot be saved.
- Don't change the name with the state.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the switch. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Turns it on or off. |

## Accessibility

A screen reader says the label, the help, and whether it is on.

## API

<details>
<summary>API</summary>

<!-- api -->
### Switch

A switch with its text at the left, for a setting that works at once.

| Name | What it does |
| --- | --- |
| `Switch::new(id, label, on)` | A switch that is on or off. |
| `.help(text)` | A muted line under the text. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
| `.on_change(set)` | What a press does, with the new value. |
| `.quiet()` | Small muted text from edge to edge, for a list of settings in a small panel. |

### Functions

| Name | What it does |
| --- | --- |
| `kit::toggle(id, label, on, c)` | An on/off switch drawn in the accent. `label` is what a screen reader says; the caller handles the click. Tab reaches it, and Enter or Space presses it. |
<!-- end -->

</details>
