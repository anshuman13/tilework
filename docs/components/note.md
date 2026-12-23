---
title: Note
group: Over the page
summary: Says at the foot of one page what an action on it did.
names: [kit::note, kit::noted]
related: [toast, banner]
since: 0.1.0
---

## When to use

- For news about one page, when your view decides how long it stays.

## When not to use

- For news from anywhere in the app, use a toast. It goes away by itself and several can stand over each other.

## Example

![Trip archived with Undo and a close button, over the foot of a page](images/note-example-light.png)

It stands over the page, so nothing under the pointer moves. Make it the last child of the page, outside what scrolls.

<!-- code: example -->
```rust
let undo = kit::action("undo", "Undo", "discard", &c).on_click(|_, _, _| println!("back again"));
let close = kit::icon_button("close", "Close", "close", &c).tip("Close");
let note = kit::note("Trip archived", c.fg, vec![undo, close], &c);
```
<!-- end -->

## Variants

`kit::noted` gives the note a strip of its own under the page, so that it covers no row.

![A page, and under it Not saved: Not connected with a Retry button](images/note-under-light.png)

<!-- code: under -->
```rust
let page = kit::page("trips", kit::body().child(kit::empty("No trips this month", &c)));
let retry = kit::button("retry", "Retry", &c).on_click(|_, _, _| println!("again"));
let note = kit::note("Not saved: Not connected", c.err, vec![retry], &c);
let page = kit::noted(page, Some(note));
```
<!-- end -->

## Do and don't

- Do take it away when the user goes on, or after a few seconds.
- Do leave an error until it is solved or closed.

## Accessibility

- It has no role, so a screen reader does not read it when it appears. Use a toast for news that must not be missed.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::note(text, tone, end, c)` | What an action did ("Copied", "Not saved: ..."), over the foot of the page, so nothing under the pointer moves. The last child of the page's root, outside its scroll; `end` holds Undo and the close button. |
| `kit::noted(page, note)` | A page and its note, which takes a strip of its own at the foot, so it hides no row and nothing above it moves. |
<!-- end -->
