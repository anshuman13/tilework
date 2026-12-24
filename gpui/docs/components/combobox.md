---
title: Combobox
group: Fields
summary: Finds one or several values in a long list by typing.
names: [Field::combobox]
also: [combo box, autocomplete, multi-select, select panel, selectable, typeahead]
related: [select, search-field, tag]
since: 0.1.0
---

## Example

![A field called Stops with a list under it. The list has a search field and three cities](images/combobox-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
type Names = SearchableVec<SharedString>;

struct Trip {
    stops: Entity<ComboboxState<Names>>,
}

impl Trip {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let cities = ["Oslo", "Bergen", "Trondheim"];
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

</details>

## States

![A field with the error Add at least one stop, and a faded one](images/combobox-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(Field::combobox("Stops", &wrong).error(Some("Add at least one stop")))
    .child(Field::combobox("Stops", &fixed).disabled(true))
```
<!-- end -->

</details>

## When to use

- For a list of more than about 20 values
- To choose several values in a form

## When not to use

- A select, for a short list and one value
- A search field, to search the rows of a page

## Do and don't

- Do say in the placeholder what can be added.

## Keyboard

Letters, Home and End go to the search field. The arrow keys move in the list, Enter chooses and Escape closes it. A screen reader says how many results there are.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::combobox(label, state)` | One or several of a long list, found by typing. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field, which a screen reader says after the label. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. A screen reader says it as it comes, and with the field when the user comes back to it. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. The value keeps 96px: a longer plain text is cut and shows in full in a tooltip. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". A screen reader says plain text after the label. A long one is cut as in `prefix`. |
<!-- end -->

</details>
