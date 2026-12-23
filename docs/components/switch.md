---
title: Switch
group: Controls
summary: Turns a setting on or off at once.
names: [Switch, kit::toggle]
related: [checkbox, segmented-control, list-row]
since: 0.1.0
---

## When to use

- For a setting that works as soon as it is changed.

## When not to use

- In a form with a Save button, use a checkbox.
- To choose between two things that both have a name, such as Day and Week, use a segmented control.

## Example

![Delays with a muted line under it, and a switch that is on at the right](images/switch-example-light.png)

<!-- code: example -->
```rust
struct Settings {
    alerts: bool,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Switch::new("alerts", "Delays", self.alerts)
            .help("Tells you when a train is late")
            .on_change(cx.listener(|settings, on, _, cx| {
                settings.alerts = *on;
                cx.notify();
            }))
    }
}
```
<!-- end -->

## Variants

`kit::toggle` is the switch without its text, for a row that already shows the name.

![A list with Delays switched on and Offers switched off](images/switch-bare-light.png)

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

## States

![Switches that are on, off, and on but disabled](images/switch-states-light.png)

If a change cannot be saved, put the switch back and say so in a toast.

## Do and don't

- Do name the thing it turns on: "Delays".
- Don't change the name with the state. "Delays on" beside a switch that is off is confusing.

## Accessibility

- Tab reaches `Switch`, and Enter or Space changes it. A click anywhere on the row does too.
- Tab does not reach `kit::toggle`. Take `Switch` where you can.
- A screen reader says the name, the state and the help.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Switch` | A switch with its text at the left, for a setting that works at once. |
| `Switch::new(id, label, on)` | A switch that is on or off. |
| `.help(text)` | A muted line under the text. |
| `.disabled(disabled)` | Cannot be changed now. |
| `.on_change(set)` | What a press does, with the new value. |
| `kit::toggle(id, label, on, c)` | An on/off switch drawn in the accent. `label` is what a screen reader says; the caller handles the click. |
<!-- end -->
