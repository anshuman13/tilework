---
title: Combobox
group: Fields
summary: Finds one or several values in a long list by typing.
names: [Field::combobox]
related: [select, search-field, tag]
since: 0.1.0
---

## When to use

- When the list has more than about 20 values.
- To choose several values in a form.

## When not to use

- For a short list and one value, use a select.
- To search the rows of a page, use a search field.

## Example

![A field called Stops with a list under it. The list has a search field and four cities](images/combobox-example-light.png)

`multiple` lets the user choose more than one.

<!-- code: example -->
```rust
type Names = SearchableVec<SharedString>;

struct Trip {
    stops: Entity<ComboboxState<Names>>,
}

impl Trip {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let cities = ["Oslo", "Bergen", "Trondheim", "Tromsø"];
        let cities = SearchableVec::new(cities.map(SharedString::from).to_vec());
        Self {
            stops: cx.new(|cx| {
                ComboboxState::new(cities, vec![], window, cx)
                    .multiple(true)
                    .searchable(true)
            }),
        }
    }
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::combobox("Stops", &self.stops).placeholder("Add cities")
    }
}
```
<!-- end -->

## States

![A field with the error Add at least one stop, and a faded one](images/combobox-states-light.png)

## Do and don't

- Do say in the placeholder what can be added: "Add cities".
- Do find a value by any part of its name.

## Accessibility

- The arrow keys move in the list, Enter chooses and Escape closes it.
- The field has no name for a screen reader yet.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::combobox(label, state)` | One or several of a long list, found by typing. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". |
<!-- end -->
