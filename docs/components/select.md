---
title: Select
group: Fields
summary: Takes one value from a list that opens under the field.
names: [Field::select, select_state]
also: [dropdown list, picker, super select, native select]
related: [combobox, radio-group, menu]
since: 0.1.0
---

## Example

![A field called City with Bergen chosen. Under it the list is open with Oslo, Bergen and Trondheim](images/select-example-light.png)

<details>
<summary>Code</summary>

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

</details>

## States

![A field without a choice, one with an error, and a faded one](images/select-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(Field::select("From", &none).placeholder("Choose a city"))
    .child(Field::select("To", &wrong).error(Some("Choose where to go")))
    .child(Field::select("Home", &fixed).disabled(true))
```
<!-- end -->

</details>

## When to use

- To choose one of about 5 to 20 values in a form

## When not to use

- A radio group, for fewer
- A combobox, for more or for several
- A menu, for an action

## Do and don't

- Do sort the list in a way people know.
- Do choose a value when one is right for most.

## Keyboard

Enter or a letter opens it. The arrow keys, Home, End and letters move, Enter chooses and Escape closes. In a list with a search field, letters go there.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::select(label, state)` | One of a list that opens under the field. A state that is `searchable` has a search field in the list. Without it, letters find an entry whose value is a plain text. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field, which a screen reader says after the label. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. A screen reader says it as it comes, and with the field when the user comes back to it. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. The value keeps 96px: a longer plain text is cut and shows in full in a tooltip. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". A screen reader says plain text after the label. A long one is cut as in `prefix`. |
| `select_state(items, at, window, cx)` | The state of a `Field::select` over plain texts, with the one at `at` chosen. |
<!-- end -->

</details>
