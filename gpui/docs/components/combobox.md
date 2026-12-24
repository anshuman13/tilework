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

A state with `multiple` takes several values.

![A field called Stops with Oslo and Trondheim. Under it is a list with a search field and four cities, of which those two have a tick](images/combobox-example-light.png)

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
        let cities = ["Oslo", "Bergen", "Trondheim", "Tromsø"];
        let cities = SearchableVec::new(cities.map(SharedString::from).to_vec());
        Self {
            stops: cx.new(|cx| {
                // Oslo and Trondheim are chosen already.
                let chosen = vec![IndexPath::new(0), IndexPath::new(2)];
                ComboboxState::new(cities, chosen, window, cx)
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

## Variants

### One value

Leave out `multiple` when only one can be right. The field then shows that value.

![A field called Starts in with Bergen](images/combobox-one-light.png)

<details>
<summary>Code</summary>

<!-- code: one -->
```rust
let city = window.use_keyed_state("city", cx, |window, cx| {
    let cities = SearchableVec::new(["Oslo", "Bergen", "Tromsø"].map(SharedString::from).to_vec());
    ComboboxState::new(cities, vec![IndexPath::new(1)], window, cx).searchable(true)
});
Field::combobox("Starts in", &city)
```
<!-- end -->

</details>

## States

### Wrong and disabled

Say what is missing with `error`, and turn the field off with `disabled`.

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

- For a list of more than about 15 values
- To choose several values in a form

## When not to use

- For a short list and one value, use a [select](select.md).
- To search the rows of a page, use a [search field](search-field.md).

## Do and don't

- Do say in the placeholder what can be added.
- Don't expect people to type a value that is not in the list.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Enter</kbd> | Opens the list, and chooses or drops the value. |
| <kbd>↑</kbd>, <kbd>↓</kbd> | Moves in the list. |
| <kbd>A</kbd> to <kbd>Z</kbd>, <kbd>Home</kbd>, <kbd>End</kbd> | Goes to the search field. |
| <kbd>Escape</kbd> | Closes the list. |

## Accessibility

A screen reader says how many results there are as the user types.

## API

<details>
<summary>API</summary>

<!-- api -->
### Field

A form control with its label, help and error. Make the state with gpui-kit (`InputState`, `SelectState`, ...), keep it in your view, and listen to its events there.

| Name | What it does |
| --- | --- |
| `Field::combobox(label, state)` | One or several of a long list, found by typing. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field, which a screen reader says after the label. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. A screen reader says it as it comes, and with the field when the user comes back to it. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
<!-- end -->

</details>
