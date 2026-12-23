---
title: Empty and loading
group: Patterns
summary: What a page shows before it has anything, and while it gets it.
related: [empty-state, skeleton, spinner, progress]
since: 0.2.0
---

## When to use

- On every page that shows what it reads: a list, a table, a chart. Draw these states along with the full one.

## How it works

### Nothing yet

![A calendar icon, the words No trips yet, a line about what will stand here, and a button Plan a trip](images/empty-and-loading-first-light.png)

<!-- code: first -->
```rust
let text = "Trips you plan stand here, the next one first.";
kit::empty_state("calendar", "No trips yet", text, &c)
    .child(
        div()
            .pt(tokens::SPACE_8)
            .child(Button::new("plan", "Plan a trip").primary().icon("add")),
    )
```
<!-- end -->

Say what will stand here and give the one action that starts it. Leave out the search, filters and sort order, which can do
nothing yet. If the page's title bar has the same button, leave one of them out.

### Nothing found

![A card says that no trip in May is called Rome, over a button Clear the filters](images/empty-and-loading-none-found-light.png)

<!-- code: none-found -->
```rust
let clear = Button::new("clear", "Clear the filters").quiet();
div()
    .flex()
    .flex_col()
    .items_center()
    .gap(tokens::SPACE_8)
    .child(kit::empty("No trip in May is called \"Rome\"", &c).w_full())
    .child(clear)
```
<!-- end -->

Keep the search and filters where they are, repeat what was looked for, and offer to clear it.

### Nothing in one group

Leave the group out, or write one line with `kit::empty` when people look for it: "No trips this week".

### Loading for the first time

![Under the heading This week, three rows of grey bars](images/empty-and-loading-loading-light.png)

<!-- code: loading -->
```rust
// The headers are known, so they stand there from the start.
kit::group(kit::section("This week", &c), kit::loading("trips-loading", 3))
```
<!-- end -->

`kit::loading` shows nothing for the first 300 ms, because a flash of grey makes a quick page feel slow. Draw as many bars as
there are likely to be rows, so the page does not jump.

### Reading it again

![The heading This week with a small ring and Updating, over the row Oslo](images/empty-and-loading-again-light.png)

<!-- code: again -->
```rust
// The rows are there already, so they stay while they are read again.
let head = kit::section("This week", &c)
    .child(Spinner::new().size(tokens::ICON))
    .child("Updating…");
let row = kit::row("oslo", &c).child(kit::lines("Oslo", Some("Friday to Sunday".into()), &c));
kit::group(head, kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c))
```
<!-- end -->

Keep the old rows. Never swap them for grey bars.

### How long it takes

| Time | What to show |
| --- | --- |
| under 300 ms | nothing |
| up to 10 seconds | bars for a page, a `Spinner` with a word for an action |
| longer | `Progress`, how far it is, and a way to stop it |
| minutes | let the user go on with something else, and say when it is done |

## Do and don't

- Do say when something is empty because the user may not see it. See Error messages.
- Do treat what stands under a tab as a page of its own.
- Don't write "No data". Name the thing: "No bookings yet".
- Don't show an empty state before the answer is there. "No trips yet" that turns into a list looks broken.
- Don't use more than one large empty state on a page.

## Accessibility

- A `Spinner` needs a word beside it, which a screen reader can say.
- Don't move the focus when the rows come.
