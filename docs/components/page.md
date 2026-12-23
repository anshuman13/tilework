---
title: Page
group: Layout
summary: Arranges a window: a list at the side, a title that stays, and a column that scrolls.
names: [kit::root, kit::side, kit::held, kit::page, kit::body, kit::column, kit::title_bar, kit::heading]
related: [section, card, breadcrumbs, swipe-back]
since: 0.1.0
---

## When to use

- `kit::root` once in every window. It sets the colours and the font.
- `kit::held` for a page whose title and search stay while the rest scrolls.
- `kit::column` alone for a short page that scrolls as a whole.

## When not to use

- For a short task, use a dialog.

## Example

![A small window with Trips and Bookings at the side, the title Trips with a New trip button, and two sections](images/page-example-light.png)

The column is at most 780 px wide, so lines stay easy to read in a wide window.

<!-- code: example -->
```rust
let side = kit::side(px(150.), &c)
    .p(tokens::SPACE_12)
    .gap(tokens::SPACE_8)
    .child("Trips")
    .child("Bookings");
let head = kit::title_bar("Trips", Some("3 this month".into()), &c)
    .child(kit::primary("new", "New trip", "add", &c).on_click(|_, _, _| println!("new")));
let body = kit::body()
    .child(kit::group(
        kit::section("This week", &c),
        kit::empty("No trips this week", &c),
    ))
    .child(kit::group(kit::section("Later", &c), kit::empty("No trips later", &c)));
let page = kit::held(head, kit::page("trips", body));
let window = kit::root(&c)
    .child(side)
    .child(div().flex_1().min_w_0().h_full().child(page));
```
<!-- end -->

## Variants

`kit::heading` is a smaller title, for a page that has its own list beside it.

![Reminders with a line under it and a Reset button at the right](images/page-heading-light.png)

<!-- code: heading -->
```rust
let head = kit::heading("Reminders", Some("When the app tells you about a trip".into()), &c)
    .child(kit::action("reset", "Reset", "discard", &c));
```
<!-- end -->

## Do and don't

- Do give a page one job and one primary action.
- Do let a page have one part that scrolls.
- Don't put a card around the whole page.

## Accessibility

- Titles have no role yet, so a screen reader cannot jump between them.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::root(c)` | The root of a window, with the colours and the font of everything in it. Its children stand side by side. |
| `kit::side(width, c)` | The list at the left of a window, from top to bottom, in the first place of a `root`. |
| `kit::held(head, body)` | A page whose header stays while the rest scrolls: `head` in the page's column over `body`, a `page` or a long list. |
| `kit::page(id, column)` | The scrolling page and its centred column. |
| `kit::body()` | The column of a page under a held header. |
| `kit::column()` | The centred column of a page that scrolls as a whole, its parts 32px apart. Pass it to `page`. |
| `kit::title_bar(title, sub, c)` | A large title of at most two lines over an optional muted line; actions go on the right with `.child`, or below in a narrow page. |
| `kit::heading(title, sub, c)` | The head of a page that has its own list beside it: what the page is, a line under it when there is something to tell, and its actions on the right with `.child`. |
<!-- end -->
