---
title: Action bar
group: Controls
summary: Shows what can be done with the rows that are picked.
names: [ActionBar]
also: [bulk actions, contextual toolbar, selection bar]
related: [selection, toolbar, list-row]
since: 0.4.0
---

## Example

![Three photos, of which two are ticked. A bar at the foot says 2 picked, with Move, Archive and a cross](images/action-bar-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Photos {
    picked: Selection,
}

impl Render for Photos {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let rows = ["Harbour", "Opera", "Museum"].into_iter().enumerate().map(|(i, name)| {
            let pick = cx.listener(move |photos: &mut Self, _: &bool, _, cx| {
                photos.picked.toggle(i);
                cx.notify();
            });
            let row = kit::still_row(name).child(Checkbox::new((name, i), name, self.picked.has(i)).on_change(pick));
            row.into_any_element()
        });
        let none = cx.listener(|photos, _, _, cx| {
            photos.picked.clear();
            cx.notify();
        });
        let bar = ActionBar::new("picked", self.picked.len(), none)
            .child(Button::new("move", "Move").icon("folder").round())
            .child(Button::new("archive", "Archive").primary().round());
        div()
            .relative()
            .h(px(220.))
            .child(kit::list(rows.collect(), kit::ROW_PAD, &c))
            .child(bar)
    }
}
```
<!-- end -->

</details>

## When to use

- Over a list in which several rows can be picked

## When not to use

- For one row, use the [menu](menu.md) of the row.
- For tools that always show, use a [toolbar](toolbar.md).

## Do and don't

- Do keep it to three actions, and put the rest in a menu.
- Do leave room under the list, so that its last row shows.
- Don't fill more than one button.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves into the bar, and then out of it. |
| <kbd>←</kbd>, <kbd>→</kbd> | Moves between the actions. |

## Accessibility

A screen reader says how many rows are picked each time that changes.

## API

<details>
<summary>API</summary>

<!-- api -->
### ActionBar

What can be done with the rows that are picked, in a bar that floats over the foot of the page. It says how many they are and shows only while there are any. Its ends are round, so give it `round` buttons. Put it last in a `relative` area around the list. A `Selection` holds the picked rows.

| Name | What it does |
| --- | --- |
| `ActionBar::new(id, n, none)` | A bar for `n` picked rows. `none` runs when its close button is pressed: pick none then. |
<!-- end -->

</details>
