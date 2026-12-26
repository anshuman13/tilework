---
title: Note
group: Over the page
summary: Shows the result of an action at the foot of its page.
names: [kit::note, kit::noted, kit::notice, kit::hint_line, kit::error_line]
also: [snackbar, bottom bar, inline message, unsaved changes]
related: [toast, banner]
since: 0.1.0
---

## Example

![A list of trips, and over its foot a note that says Trip archived with Undo and a close button](images/note-example-light.png)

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

### Under the page

When the note must not cover the last row, `kit::noted` gives it a strip of its own.

![A list of trips, and under it Not saved: Not connected with a Retry button](images/note-under-light.png)

<details>
<summary>Code</summary>

<!-- code: under -->
```rust
let page = kit::page("trips", kit::body().child(trips(&c)));
let retry = kit::button("retry", "Retry", &c).on_click(|_, _, _| println!("again"));
let note = kit::note("Not saved: Not connected", c.err, vec![retry], &c);
let page = kit::noted(page, Some(note));
```
<!-- end -->

</details>

### In the page

`kit::notice` is a quiet box over some rows, and `kit::hint_line` and `kit::error_line` are single lines.

![A grey box that says 3 trips are hidden with a Show button, a muted line and a red line](images/note-lines-light.png)

<details>
<summary>Code</summary>

<!-- code: lines -->
```rust
let notice = kit::notice(&c)
    .child("3 trips are hidden")
    .child(div().flex_1())
    .child(Button::new("show", "Show"));
div()
    .flex()
    .flex_col()
    .child(notice)
    .child(kit::hint_line("Only you see these trips", &c))
    .child(kit::error_line("Bergen ends before it starts", &c))
```
<!-- end -->

</details>

## When to use

- For news about one page, for as long as your view decides

## When not to use

- For news from anywhere, or that goes by itself, use a [toast](toast.md).
- For a state of the whole page, use a [banner](banner.md).

## Do and don't

- Do make it the last child of the page, outside what scrolls.
- Do leave an error until it is solved or closed.
- Don't show two at a time.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to its buttons. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Presses one. |

## Accessibility

It is read out when it appears, without moving the focus.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::note(text, tone, end, c)` | What an action did ("Copied", "Not saved: ..."), over the foot of the page, so nothing under the pointer moves. The last child of the page's root, outside its scroll; `end` holds Undo and the close button, which Tab reaches. A screen reader says it when it comes and when its text changes. |
| `kit::noted(page, note)` | A page and its note, which takes a strip of its own at the foot, so it hides no row and nothing above it moves. |
| `kit::notice(c)` | A quiet filled box in the page: a line about the rows under it, with its button after it. For something the user has to act on, use a `Banner`. |
| `kit::hint_line(text, c)` | A muted line in a card or under a header that explains it. |
| `kit::error_line(text, c)` | The same line in red, for what went wrong with what is over it. It is read out when it comes. |
<!-- end -->

</details>
