---
title: Status bar
group: Layout
summary: Shows short facts about the whole window along its foot.
names: [status_bar, status_item]
related: [window-bar, note, toast]
since: 0.2.0
---

## Example

![Saved 14:02 at the left and 100% at the right](images/status-bar-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let bar = status_bar(&c)
    .child(status_item("saved", "Saved 14:02", "check", &c))
    .child(div().flex_1())
    .child(status_item("zoom", "100%", "", &c));
```
<!-- end -->

</details>

## When to use

- For facts people look up while they work, such as "Saved" or the zoom

## When not to use

- A toast, for something that just happened
- A banner, for a problem to solve

## Do and don't

- Do keep each item to a few words, always in the same place.
- Don't put more than about six in it.

## Accessibility

Changes are not read out, so tell important ones in a toast too. Tab does not stop at an item. Offer its action elsewhere too.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `status_bar(c)` | The line at the foot of a window: what is true of the whole of it now, in a few words. Its children are `status_item`s. |
| `status_item(id, label, icon_name, c)` | A word in the `status_bar`, after a codicon when `icon_name` is not empty. Add an `on_click` when it leads somewhere, and `cursor_pointer` with it. |
<!-- end -->

</details>
