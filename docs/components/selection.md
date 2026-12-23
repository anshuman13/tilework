---
title: Selection
group: Layout
summary: Keeps track of which rows are picked, with the usual clicks and keys.
names: [Selection]
related: [list-row, checkbox, table]
since: 0.2.0
---

## Example

![Four photos. Three are picked, and the pointer is on the last](images/selection-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
#[derive(Default)]
struct Photos {
    picked: Selection,
}

impl Render for Photos {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let rows = PHOTOS.iter().enumerate().map(|(at, name)| {
            let on = self.picked.has(at);
            let (first, last) = (at == 0, at + 1 == PHOTOS.len());
            let row = kit::still_row(("photo", at))
                .aria_selected(on)
                .cursor_pointer()
                .map(|d| {
                    if on {
                        d.bg(c.list_selected)
                    } else {
                        d.hover(|d| d.bg(c.list_hover))
                    }
                })
                .child(kit::lines(*name, None, &c))
                .on_click(cx.listener(move |photos, e: &ClickEvent, _, cx| {
                    photos.picked.click(at, e.modifiers());
                    cx.notify();
                }));
            kit::round_ends(row, first, last).into_any_element()
        });
        let count = format!("{} picked", self.picked.len());
        kit::group(kit::section(count, &c), kit::list(rows.collect(), px(0.), &c))
    }
}
```
<!-- end -->

</details>

## When to use

- When people do one thing with many rows

## When not to use

- A checkbox that calls `toggle`, when a click opens the row

## Do and don't

- Do say how many are picked.
- Do call `clear` when the list is sorted or filtered.

## Keyboard

Bind ⌘A to `all` and Escape to `clear`.

## Accessibility

Give each row `aria_selected`.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Selection` | The rows of a list that are picked, by their place. A click picks one row, ⌘ or Ctrl adds or drops one, and Shift picks all from the last one clicked. Call `clear` when the list gets other rows. |
| `.click(at, keys)` | A click on the row at `at` with these keys held, which `ClickEvent::modifiers` tells. |
| `.toggle(at)` | Adds the row, or drops it when it is picked: what its checkbox does. |
| `.all(n)` | Picks all of `n` rows. |
| `.clear()` | Picks none. |
| `.has(at)` | Whether the row is picked. |
| `.len()` | How many are picked. |
| `.is_empty()` | Whether none is picked. |
| `.iter()` | The places of the picked rows, from the top. |
<!-- end -->

</details>
