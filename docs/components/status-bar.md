---
title: Status bar
group: Layout
summary: A line at the foot of a window with what is true of all of it now.
names: [status_bar, status_item]
related: [window-bar, note, toast]
since: 0.2.0
---

## When to use

- For facts people look up now and then while they work, such as whether it is saved, or the zoom.

## When not to use

- For something that just happened. That is a toast.
- For a problem people must solve. That is a banner on the page.

## Example

![Saved 14:02 and 3 to send at the left, 4 days and 100% at the right](images/status-bar-example-light.png)

<!-- code: example -->
```rust
let bar = status_bar(&c)
    .child(status_item("saved", "Saved 14:02", "check", &c))
    .child(
        status_item("send", "3 to send", "sync", &c)
            .cursor_pointer()
            .on_click(|_, _, _| println!("show what waits")),
    )
    .child(div().flex_1())
    .child(status_item("days", "4 days", "", &c))
    .child(status_item("zoom", "100%", "", &c));
```
<!-- end -->

## Do and don't

- Do keep each item to a few words, in the same place all the time.
- Do put what the app does at the left, and what is about the document at the right.
- Don't put more than about six items in it.
- Don't blink or change colour to call for attention.

## Accessibility

- Changes in it are not read out. Tell important ones in a toast too.
- Give an item that leads somewhere `cursor_pointer` and an action elsewhere, because Tab does not stop at it.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `status_bar(c)` | The line at the foot of a window: what is true of the whole of it now, in a few words. Its children are `status_item`s. |
| `status_item(id, label, icon_name, c)` | A word in the `status_bar`, after a codicon when `icon_name` is not empty. Add an `on_click` when it leads somewhere, and `cursor_pointer` with it. |
<!-- end -->
