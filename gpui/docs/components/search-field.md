---
title: Search field
group: Fields
summary: Finds rows of a page while the user types.
names: [kit::search, menu::filter, keys::find]
also: [search bar, search box, search input, filter]
related: [text-field, menu, long-list]
since: 0.1.0
---

## Example

![An empty search field with the grey text Search trips](images/search-field-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Trips {
    words: Entity<InputState>,
}

impl Trips {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            words: cx.new(|cx| InputState::new(window, cx).placeholder("Search trips")),
        }
    }
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        kit::search(&self.words, &Theme::of(cx).c)
    }
}
```
<!-- end -->

</details>

## Variants

Filters go in a menu, and its button stays highlighted while one is on.

![A search field with the text Oslo and a cross, and a highlighted filter button beside it](images/search-field-with-filter-light.png)

<details>
<summary>Code</summary>

<!-- code: with-filter -->
```rust
let filters = vec![
    Entry::toggle("Only mine", true, |_, _| println!("changed")),
    Entry::toggle("With a hotel", false, |_, _| println!("changed")),
];
div()
    .flex()
    .items_center()
    .gap(tokens::SPACE_8)
    .child(kit::search(&words, &c))
    .child(menu::filter("filter", filters))
```
<!-- end -->

</details>

## When to use

- Over a list that can pass about 20 rows

## When not to use

- A combobox, to choose a value in a form

## Do and don't

- Do filter while the user types.
- Do say when nothing is found.

## Keyboard

Let ⌘F focus it with `keys::find`. With `keys::over`, the down arrow goes to the first row.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::search(input, c)` | A page's search field, outlined while it has the keys, with a cross that clears it. Its filter button, if any, goes at the right of it in a flex row. |
| `menu::filter(id, entries)` | The filters of a page, at the right of its search field. It stays highlighted while one is on. |
| `keys::find(input, window, cx)` | Puts the focus in a page's search field, when the page shows it. |
<!-- end -->

</details>
