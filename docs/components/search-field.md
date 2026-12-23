---
title: Search field
group: Fields
summary: Finds rows of a page while the user types.
names: [kit::search, menu::filter, keys::find]
related: [text-field, menu, long-list]
since: 0.1.0
---

## When to use

- Over a list that can pass about 20 rows.

## When not to use

- To choose a value from a list in a form, use a combobox.
- In a short list. The user sees all of it anyway.

## Example

![A search field over a list with Oslo, Bergen and Trondheim](images/search-field-example-light.png)

<!-- code: example -->
```rust
struct Trips {
    words: Entity<InputState>,
}

impl Trips {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let words = cx.new(|cx| InputState::new(window, cx).placeholder("Search trips"));
        cx.subscribe(&words, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        Self { words }
    }
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let words = self.words.read(cx).value().to_lowercase();
        let found: Vec<_> = ["Oslo", "Bergen", "Trondheim"]
            .into_iter()
            .filter(|name| name.to_lowercase().contains(&words))
            .map(|name| kit::row(name, &c).child(kit::lines(name, None, &c)).into_any_element())
            .collect();
        let list = if found.is_empty() {
            kit::empty("No trip has that name", &c)
        } else {
            kit::list(found, kit::ROW_PAD, &c)
        };
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_16)
            .child(kit::search(&self.words, &c))
            .child(list)
    }
}
```
<!-- end -->

## Variants

Filters go in a menu at the right of the field. Its button stays lit while one of them is on.

![A search field with the text Oslo, and a lit filter button beside it](images/search-field-with-filter-light.png)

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

## States

It has the outline of the focus colour while it has the keys.

## Do and don't

- Do say what is searched: "Search trips".
- Do filter while the user types, without a button.
- Do say it when nothing is found: "No trip has that name".
- Do let ⌘F focus it, with `keys::find`.

## Accessibility

- A screen reader calls it Search. The word comes from `Strings::search`.
- With `keys::over` on the page, the down arrow goes from the field to the first row.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::search(input, c)` | A page's search field, outlined while it has the keys. Its filter button, if any, stands at the right of it in a flex row. |
| `menu::filter(id, entries)` | The filters of a page, at the right of its search field. It stays lit while one is on. |
| `keys::find(input, window, cx)` | Puts the focus in a page's search field, when the page shows it. |
<!-- end -->
