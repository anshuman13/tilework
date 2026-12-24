---
title: Pagination
group: Navigation
summary: Goes through the pages of a long list.
names: [Pagination]
also: [pager, page numbers]
related: [load-more, table, long-list]
since: 0.1.0
---

## Example

![Page numbers 1, 5, 6, 7 and 20 with dots between them. 6 is chosen](images/pagination-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Archive {
    page: usize,
}

impl Render for Archive {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Pagination::new("pages", self.page, 20).on_pick(cx.listener(|archive, page, _, cx| {
            archive.page = *page;
            cx.notify();
        }))
    }
}
```
<!-- end -->

</details>

## States

### First page and loading

At the first page the arrow back is off. Use `disabled` for the whole row while a page loads.

![The first of five pages with a faded arrow at the left, and a faded row](images/pagination-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(Pagination::new("first", 0, 5))
    .child(Pagination::new("loading", 1, 5).disabled(true))
```
<!-- end -->

</details>

## When to use

- For results where people go back to a page they remember

## When not to use

- For a list read from the top, use [load more](load-more.md).
- For rows that are all in memory, use a [long list](long-list.md).

## Do and don't

- Do count pages from 0 in the code. The screen starts at 1.
- Do go to the first page when the filter or order changes.
- Don't show it for one page.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the next number or arrow. |
| <kbd>Enter</kbd> | Opens the page and keeps the focus where it is. |

## Accessibility

When an arrow is used up at the last page it keeps the focus, so Tab goes on from there.

## API

<details>
<summary>API</summary>

<!-- api -->
### Pagination

The pages of a long list: the first, the last, and those around the one that shows. Without room for all, there are fewer numbers, down to the page that shows.

| Name | What it does |
| --- | --- |
| `Pagination::new(id, at, pages)` | `at` is the page that shows, from 0, of so many `pages`. |
| `.disabled(disabled)` | No page can be chosen now, such as while one loads. |
| `.on_pick(pick)` | What a choice does, with the page from 0. |
<!-- end -->

</details>
