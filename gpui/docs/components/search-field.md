---
title: Search field
group: Fields
summary: Finds rows of a page while the user types.
names: [kit::search, menu::filter, keys::find, kit::search_small]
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

### With filters

Put filters in a menu beside the field. Its button stays highlighted while one is on.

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

### Small

Over a dense list, `kit::search_small` is lower. A `menu::choose` that is `tall` fits beside it.

![A low search field, and beside it a button that says This year](images/search-field-small-light.png)

<details>
<summary>Code</summary>

<!-- code: small -->
```rust
let years = vec![
    Entry::toggle("This year", true, |_, _| println!("this")),
    Entry::toggle("Every year", false, |_, _| println!("every")),
];
div()
    .flex()
    .items_center()
    .gap(tokens::SPACE_8)
    .child(kit::search_small(&words, &c))
    .child(menu::choose("years", years).tall())
```
<!-- end -->

</details>

## When to use

- Over a list that can pass about 20 rows

## When not to use

- To choose a value in a form, use a [combobox](combobox.md).
- To narrow a list by a few fixed things, use [chips](chip.md).

## Do and don't

- Do filter while the user types.
- Do say when nothing is found.
- Don't clear the words when the user opens a row and comes back.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>⌘</kbd> <kbd>F</kbd> | Moves to the field, once you bind it with `keys::find`. |
| <kbd>↓</kbd> | Moves to the first row, in a list with `keys::over`. |
| <kbd>Escape</kbd> | Clears the words, with a state that has `clean_on_escape`. |

## Accessibility

Say how many rows are found with `kit::tell`. A screen reader reads it out when it changes.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::search(input, c)` | A page's search field, outlined while it has the keys, with a cross that clears it. Its filter button, if any, goes at the right of it in a flex row. |
| `menu::filter(id, entries)` | The filters of a page, at the right of its search field. It stays highlighted while one is on. |
| `keys::find(input, window, cx)` | Puts the focus in a page's search field, when the page shows it. |
| `kit::search_small(input, c)` | The same, lower and in smaller text, over a dense list such as the one at the side of a window. |
<!-- end -->

</details>
