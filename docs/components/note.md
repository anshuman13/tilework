---
title: Note
group: Over the page
summary: Shows the result of an action at the foot of its page.
names: [kit::note, kit::noted]
also: [snackbar, bottom bar, inline message, unsaved changes]
related: [toast, banner]
since: 0.1.0
---

## Example

![Trip archived with Undo and a close button, over the foot of a page](images/note-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let undo = kit::action("undo", "Undo", "discard", &c).on_click(|_, _, _| println!("back again"));
let close = kit::icon_button("close", "Close", "close", &c).tip("Close");
let note = kit::note("Trip archived", c.fg, vec![undo, close], &c);
```
<!-- end -->

</details>

## Variants

`kit::noted` gives the note a strip of its own.

![A page, and under it Not saved: Not connected with a Retry button](images/note-under-light.png)

<details>
<summary>Code</summary>

<!-- code: under -->
```rust
let page = kit::page("trips", kit::body().child(kit::empty("No trips this month", &c)));
let retry = kit::button("retry", "Retry", &c).on_click(|_, _, _| println!("again"));
let note = kit::note("Not saved: Not connected", c.err, vec![retry], &c);
let page = kit::noted(page, Some(note));
```
<!-- end -->

</details>

## When to use

- For news about one page, for as long as your view decides

## When not to use

- A toast, for news from anywhere

## Do and don't

- Do make it the last child of the page, outside what scrolls.
- Do leave an error until it is solved or closed.

## Accessibility

It is read out when it appears, without moving the focus. Tab reaches its buttons.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::note(text, tone, end, c)` | What an action did ("Copied", "Not saved: ..."), over the foot of the page, so nothing under the pointer moves. The last child of the page's root, outside its scroll; `end` holds Undo and the close button, which Tab reaches. A screen reader says it when it comes and when its text changes. |
| `kit::noted(page, note)` | A page and its note, which takes a strip of its own at the foot, so it hides no row and nothing above it moves. |
<!-- end -->

</details>
