---
title: Pagination
group: Navigation
summary: Goes through the pages of a long list.
names: [Pagination]
related: [load-more, table, long-list]
since: 0.1.0
---

## When to use

- For search results or an archive in which people go back to a page they remember.

## When not to use

- For a list people read from the top, use load more.
- For rows that are already in memory, use a long list. It draws only what is in view.

## Example

![Page numbers 1, 5, 6, 7 and 20 with dots between them. 6 is chosen](images/pagination-example-light.png)

Pages count from 0 in the code and from 1 on the screen.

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

## States

![The first of 20 pages with a faded arrow at the left, a row of three pages, and a faded row](images/pagination-states-light.png)

The row keeps its width while the user goes through the pages, so the arrow stays under the pointer. Disable it while a page loads.

## Do and don't

- Do go back to the first page when the filter or the order changes.
- Do scroll to the top of the list after a change of page.

## Accessibility

- Tab goes from number to number.
- A screen reader says the numbers and names the arrows. The words come from `Strings`.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Pagination` | The pages of a long list: the first, the last, and those around the one that shows. |
| `Pagination::new(id, at, pages)` | `at` is the page that shows, from 0, of so many `pages`. |
| `.disabled(disabled)` | No page can be chosen now, such as while one loads. |
| `.on_pick(pick)` | What a choice does, with the page from 0. |
<!-- end -->
