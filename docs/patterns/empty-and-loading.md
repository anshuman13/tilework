---
title: Empty and loading
group: Patterns
summary: What a page shows when it is empty or loading.
also: [blankslate, skeleton, no results, first use]
related: [empty-state, skeleton, spinner, progress]
since: 0.2.0
---

## How it works

![A calendar icon, the words No trips yet, a line about what will be here, and a button Plan a trip](images/empty-and-loading-first-light.png)

<details>
<summary>Code</summary>

<!-- code: first -->
```rust
let text = "Trips you plan show up here, the next one first.";
kit::empty_state("calendar", "No trips yet", text, &c)
    .child(
        div()
            .pt(tokens::SPACE_8)
            .child(Button::new("plan", "Plan a trip").primary().icon("add")),
    )
```
<!-- end -->

</details>

- **Name what is missing,** and give the one action that starts it.
- **Leave out the search** while there is nothing to find.
- **Wait for the answer** before saying that there is nothing.

### Loading

The bars show after 300 ms, so a quick page does not flash.

![Under the heading This week, three rows of grey bars](images/empty-and-loading-loading-light.png)

<details>
<summary>Code</summary>

<!-- code: loading -->
```rust
// The headers are known, so they show from the start.
kit::group(kit::section("This week", &c), kit::loading("trips-loading", 3))
```
<!-- end -->

</details>

## When to use

- `kit::loading`, when a page is read for the first time
- A `Spinner` with a word, when an action takes a moment
- `Progress` and a way to stop, after 10 seconds

## Do and don't

- Do keep the old rows while they are read again.
- Do leave out a group with nothing in it.
- Don't draw more bars than there will be rows.

## Accessibility

- Put a word beside a `Spinner`.
- Don't move the focus when the rows come.
