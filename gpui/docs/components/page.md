---
title: Page
group: Layout
summary: Arranges a window with a side list, a fixed title and a column that scrolls.
names: [kit::root, kit::side, kit::held, kit::page, kit::Page, kit::body, kit::column, kit::title_bar, kit::heading, kit::page_bar, kit::item_title]
also: [page layout, page header, page template, scaffold, top app bar]
related: [section, card, breadcrumbs, swipe-back]
since: 0.1.0
---

## Example

With `kit::held` the title stays while the list under it scrolls. The column is at most 780 px wide.

![A small window with Trips, Map and Bills at the side, the title Trips with a New trip button, and a list of three trips](images/page-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let side = Sidebar::new("pages", "Pages").width(px(110.)).group(
    "",
    [
        SideItem::new("trips", "Trips").icon("calendar").on(true),
        SideItem::new("map", "Map").icon("globe"),
        SideItem::new("bills", "Bills").icon("credit-card"),
    ],
);
let head = kit::title_bar("Trips", Some("3 this year".into()), &c).child(Button::new("plan", "New trip").primary());
let page = kit::held(head, kit::page("list", kit::body().child(trips(&c))));
let window = kit::root(&c)
    .child(side)
    .child(div().flex_1().min_w_0().h_full().child(page));
```
<!-- end -->

</details>

## Variants

### Scrolls as a whole

For a page people read from top to bottom, put the title in a `kit::column`, and it scrolls away with the rest.

![The title Oslo, a sentence about the train, and a list under the label Next trips](images/page-column-light.png)

<details>
<summary>Code</summary>

<!-- code: column -->
```rust
let about = "The night train leaves at 23:03 and is in Oslo for breakfast.";
let page = kit::page(
    "oslo",
    kit::column()
        .child(kit::title_bar("Oslo", Some("Four days".into()), &c))
        .child(about)
        .child(kit::group(kit::section("Next trips", &c), trips(&c))),
);
```
<!-- end -->

</details>

### Smaller title

Beside a list that says already where you are, `kit::heading` is a smaller title.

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

### One thing

A page about one thing has `kit::page_bar` over it, and `kit::item_title` in its column.

![A bar with Trips, Oslo and a Share button, and under it the title Four days in Oslo](images/page-item-light.png)

<details>
<summary>Code</summary>

<!-- code: item -->
```rust
let way = Breadcrumbs::new("way")
    .step("Trips", |_, _| println!("back"))
    .here("Oslo");
let bar = kit::page_bar(&c).child(way).child(Button::new("share", "Share"));
let column = kit::column()
    .max_w(tokens::W_READING)
    .child(kit::item_title("Four days in Oslo", &c))
    .child("The night train leaves at 23:03 and is in Oslo for breakfast.");
let page = div().child(bar).child(kit::page("oslo", column));
```
<!-- end -->

</details>

## When to use

- `kit::held`, for a title that stays while the rest scrolls
- `kit::column`, for a page that scrolls as a whole

## When not to use

- For a short task, use a [dialog](dialog.md).
- For two parts side by side, use a [split](split.md).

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
### Functions

| Name | What it does |
| --- | --- |
| `kit::root(c)` | The root of a window, with the colours and the font of everything in it. Its children are side by side. |
| `kit::side(width, c)` | The list at the left of a window, from top to bottom, in the first place of a `root`. |
| `kit::held(head, body)` | A page whose header stays while the rest scrolls: `head` in the page's column over `body`, a `page` or a long list. |
| `kit::page(id, column)` | The scrolling page and its centred column. It scrolls to a control that Tab reaches. |
| `kit::body()` | The column of a page under a held header. |
| `kit::column()` | The centred column of a page that scrolls as a whole, its parts 32px apart. Pass it to `page`. |
| `kit::title_bar(title, sub, c)` | A large title of at most two lines over an optional muted line; actions go on the right with `.child`, or below in a narrow page. A screen reader finds the title as a heading of level 1. |
| `kit::heading(title, sub, c)` | The head of a page that has its own list beside it: what the page is, a line under it when there is something to tell, and its actions on the right with `.child`, or below in a narrow page. A screen reader finds it as a heading of level 1. |
| `kit::page_bar(c)` | The bar over a page about one thing: `Breadcrumbs` at the left, its actions at the right. The title is an `item_title` in the column under it. |
| `kit::item_title(title, c)` | The title of one thing that fills its page, on at most two lines. A screen reader finds it as a heading of level 1. |

### kit::Page

A page that scrolls, made with `page`.
<!-- end -->

</details>
