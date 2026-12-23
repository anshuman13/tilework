---
title: Selection
group: Layout
summary: Which rows of a list are picked, with the click and the keys people know.
names: [Selection]
related: [list-row, checkbox, table]
since: 0.2.0
---

## When to use

- When people do one thing with many rows, such as moving photos.

## When not to use

- When a click opens the row. Give each row a checkbox instead, and call `toggle`.
- For one row at a time. The place of that row is enough.

## Example

![Five photos, of which three are picked](images/selection-example-light.png)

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
                        d.hover(|d| d.bg(c.card_hover))
                    }
                })
                .child(kit::lines(*name, None, &c))
                .on_click(cx.listener(move |photos, e: &ClickEvent, _, cx| {
                    photos.picked.click(at, e.modifiers());
                    cx.notify();
                }));
            kit::round_ends(row, first, last).into_any_element()
        });
        let count = match self.picked.len() {
            0 => "None picked".to_owned(),
            n => format!("{n} picked"),
        };
        kit::group(kit::section(count, &c), kit::list(rows.collect(), px(0.), &c))
    }
}
```
<!-- end -->

## Do and don't

- Do say how many are picked, near the button that works on them.
- Do call `clear` when the list is sorted or filtered. The places mean other rows then.
- Don't hide that rows can be picked. Show checkboxes in lists for people who are new to the app.

## Accessibility

- Give each row `aria_selected`.
- Bind ⌘A to `all` and Escape to `clear`.

## API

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
