---
title: Selection
group: Layout
summary: Keeps track of which rows are picked, with the usual clicks and keys.
names: [Selection]
also: [multi-select, bulk select, shift click]
related: [list-row, checkbox, table]
since: 0.2.0
---

## Example

![Four photos under the words 3 picked and a Share action. The first three are filled](images/selection-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Photos {
    picked: Selection,
    focus: FocusHandle,
}

impl Photos {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            picked: Selection::default(),
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }
}

impl Render for Photos {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let keys = self.focus.is_focused(window) && window.last_input_was_keyboard();
        let rows = PHOTOS.iter().enumerate().map(|(at, name)| {
            let on = self.picked.has(at);
            let (first, last) = (at == 0, at + 1 == PHOTOS.len());
            let here = at == self.picked.at();
            let row = kit::still_row(("photo", at))
                .role(Role::ListBoxOption)
                .aria_label(*name)
                .aria_selected(on)
                .when(here, |d| d.aria_active_descendant())
                .cursor_pointer()
                .when(here && keys, |d| kit::at(d, None, &c).bg(c.list_hover))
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
        let list = kit::list(rows.collect(), px(0.), &c)
            .id("photos")
            .role(Role::ListBox)
            .aria_label("Photos")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|photos, e: &KeyDownEvent, _, cx| {
                if photos.picked.key_down(e, PHOTOS.len()) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }));
        let head = kit::section(count, &c).when(!self.picked.is_empty(), |head| {
            head.child(kit::action("share", "Share", "send", &c).on_click(|_, _, _| println!("shared")))
        });
        kit::group(head, list)
    }
}
```
<!-- end -->

</details>

## When to use

- When people do one thing with many rows

## When not to use

- When a click opens the row, use a [checkbox](checkbox.md) that calls `toggle`.
- To pick values in a form, use a [combobox](combobox.md).

## Do and don't

- Do say how many are picked, and show what can be done with them.
- Do call `moved` when the list is sorted or filtered, or gets new rows.
- Do call `clear` when the list shows other things, such as another album.
- Don't drop the picked rows when the user scrolls.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>↑</kbd>, <kbd>↓</kbd>, <kbd>Home</kbd>, <kbd>End</kbd> | Moves over the rows. With Shift it picks on from the last one. |
| <kbd>Space</kbd> | Picks or drops the row. |
| <kbd>⌘</kbd> <kbd>A</kbd> | Picks all. |
| <kbd>Escape</kbd> | Picks none. |

## Accessibility

Give each row `aria_selected`, and the one the keys are on `aria_active_descendant`.

## API

<details>
<summary>API</summary>

<!-- api -->
### Selection

The rows of a list that are picked, by their place. A click picks one row, ⌘ or Ctrl adds or drops one, and Shift picks all from the last one clicked. The keys have a row of their own: `key_down` moves it and picks it. A place is one in the whole list, also when a page of it shows. Call `moved` when the rows get other places, `fit` when rows go from the end, and `clear` when the list shows other things.

| Name | What it does |
| --- | --- |
| `.click(at, keys)` | A click on the row at `at` with these keys held, which `ClickEvent::modifiers` tells. |
| `.toggle(at)` | Adds the row, or drops it when it is picked: what its checkbox does. |
| `.press(key, n)` | A key in a list of `n` rows, and whether it did something here. ↑, ↓, Home and End move to another row, Space picks that row or drops it, and Shift with one that moves picks all from the last one picked. ⌘A or Ctrl A picks all. Escape picks none, and is left for the dialog around the list when none is picked. |
| `.key_down(event, n)` | `press` for the event of `on_key_down`. A held Space or Escape does nothing more, and a held arrow moves on. |
| `.moved(went)` | Goes along with the rows when the list is sorted or filtered, or rows come or go. `went` has the new place of each old row, in the old order, or `None` for one that is gone. A row that is gone is no longer picked, and if the keys were on it, they go to the nearest one that is left. |
| `.fit(n)` | Drops what is past the end of a list that now has `n` rows, and moves the keys to its last row if theirs is gone. |
| `.at()` | The row the keys are on: the first one until a key, a click or `moved` goes to another. |
| `.all(n)` | Picks all of `n` rows. |
| `.clear()` | Picks none. The keys stay on their row. |
| `.has(at)` | Whether the row is picked. |
| `.len()` | How many are picked. |
| `.is_empty()` | Whether none is picked. |
| `.iter()` | The places of the picked rows, from the top. |
<!-- end -->

</details>
