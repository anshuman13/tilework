---
title: Select
group: Fields
summary: Takes one value from a list that opens under the field.
names: [Field::select, select_state]
related: [combobox, radio-group, menu]
since: 0.1.0
---

## When to use

- To choose one of about 5 to 20 values in a form.

## When not to use

- For fewer, use a radio group.
- For more, or for several, use a combobox.
- For an action, use a menu.

## Example

![A field called City with Bergen chosen. Under it the list is open with Oslo, Bergen and Trondheim](images/select-example-light.png)

`select_state` is for a list of texts. For your own type, use gpui-kit's `SelectState`.

<!-- code: example -->
```rust
type Names = SearchableVec<SharedString>;

struct Trip {
    city: Entity<SelectState<Names>>,
}

impl Trip {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            city: select_state(["Oslo", "Bergen", "Trondheim"], Some(1), window, cx),
        }
    }
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::select("City", &self.city)
    }
}
```
<!-- end -->

## States

![A field without a choice, one with an error, and a faded one](images/select-states-light.png)

Without a choice the field says "Choose", or your `placeholder`.

## Do and don't

- Do sort the list in a way people know.
- Do choose a value when one is right for most.

## Accessibility

- Enter opens it, the arrow keys move and Escape closes.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::select(label, state)` | One of a list that opens under the field. A state that is `searchable` has a search field in the list. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". |
| `select_state(items, at, window, cx)` | The state of a `Field::select` over plain texts, with the one at `at` chosen. |
<!-- end -->
