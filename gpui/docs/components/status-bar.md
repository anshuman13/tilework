---
title: Status bar
group: Layout
summary: Shows short facts about the whole window along its foot.
names: [status_bar, status_item, StatusItem]
also: [footer, bottom bar]
related: [window-bar, note, toast]
since: 0.2.0
---

## Example

![A list of two days, and at the foot of the window Saved 14:02 at the left and 100% at the right](images/status-bar-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let bar = status_bar(&c)
    .child(status_item("saved", "Saved 14:02", "check", &c))
    .child(div().flex_1())
    .child(status_item("zoom", "100%", "", &c).on_click(|_, _, _| println!("zoom")));
```
<!-- end -->

</details>

## When to use

- For facts people look up while they work, such as "Saved" or the zoom

## When not to use

- For something that just happened, use a [toast](toast.md).
- For a problem to solve, use a [banner](banner.md).

## Do and don't

- Do keep each item to a few words, always in the same place.
- Don't put more than about six in it. In a narrow window the longest is cut first.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to an item with an `on_click`. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Presses it. |

## Accessibility

A change is silent. Add `tell` to an item whose news matters, but not to a clock or a zoom.

## API

<details>
<summary>API</summary>

<!-- api -->
### Functions

| Name | What it does |
| --- | --- |
| `status_bar(c)` | The line at the foot of a window: what is true of the whole of it now, in a few words. Its children are `status_item`s. In a narrow window the longest is cut first. |
| `status_item(id, label, icon_name, c)` | A word in the `status_bar`, after a codicon when `icon_name` is not empty. Add an `on_click` when it leads somewhere: then Tab reaches it, and Enter or Space presses it. It shows in full in a tooltip where it is cut. |

### StatusItem

A word in the `status_bar`, made with `status_item`.

| Name | What it does |
| --- | --- |
| `.on_click(click)` | What a press does. |
| `.tell()` | Has a screen reader say the text when it changes, once it stays the same for a moment. Without it a change is silent, which suits a clock or a zoom. |
<!-- end -->

</details>
