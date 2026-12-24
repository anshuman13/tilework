---
title: Page
group: Layout
summary: Arranges a window with a side list, a fixed title and a column that scrolls.
names: [kit::root, kit::side, kit::held, kit::page, kit::Page, kit::body, kit::column, kit::title_bar, kit::heading]
also: [page layout, page header, page template, scaffold, top app bar]
related: [section, card, breadcrumbs, swipe-back]
since: 0.1.0
---

## Example

The column is at most 780 px wide.

![A small window with Trips at the side, the title Trips, and a card that says No trips yet](images/page-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let side = kit::side(px(100.), &c).p(tokens::SPACE_12).child("Trips");
let head = kit::title_bar("Trips", None, &c);
let body = kit::body().child(kit::empty("No trips yet", &c));
let page = kit::held(head, kit::page("trips", body));
let window = kit::root(&c)
    .child(side)
    .child(div().flex_1().min_w_0().h_full().child(page));
```
<!-- end -->

</details>

## Variants

`kit::heading` is a smaller title, beside a list.

![Reminders with a line under it and a Reset button at the right](images/page-heading-light.png)

<details>
<summary>Code</summary>

<!-- code: heading -->
```rust
let head = kit::heading("Reminders", Some("When the app tells you about a trip".into()), &c)
    .child(kit::action("reset", "Reset", "discard", &c));
```
<!-- end -->

</details>

## When to use

- `kit::held`, for a title that stays while the rest scrolls
- `kit::column`, for a page that scrolls as a whole

## When not to use

- A dialog, for a short task

## Do and don't

- Do use `kit::root` once in every window.
- Do let one part scroll.
- Don't put a card around the whole page.

## Accessibility

A screen reader finds the titles of the page and its sections as headings. On a Mac it is not told their level.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::root(c)` | The root of a window, with the colours and the font of everything in it. Its children are side by side. |
| `kit::side(width, c)` | The list at the left of a window, from top to bottom, in the first place of a `root`. |
| `kit::held(head, body)` | A page whose header stays while the rest scrolls: `head` in the page's column over `body`, a `page` or a long list. |
| `kit::page(id, column)` | The scrolling page and its centred column. It scrolls to a control that Tab reaches. |
| `kit::Page` | A page that scrolls, made with `page`. |
| `kit::body()` | The column of a page under a held header. |
| `kit::column()` | The centred column of a page that scrolls as a whole, its parts 32px apart. Pass it to `page`. |
| `kit::title_bar(title, sub, c)` | A large title of at most two lines over an optional muted line; actions go on the right with `.child`, or below in a narrow page. A screen reader finds the title as a heading of level 1. |
| `kit::heading(title, sub, c)` | The head of a page that has its own list beside it: what the page is, a line under it when there is something to tell, and its actions on the right with `.child`, or below in a narrow page. A screen reader finds it as a heading of level 1. |
<!-- end -->

</details>
