---
title: Search field
group: Input
summary: The search box above a list.
names: [SearchField, highlight]
related: [text-field, chip, combobox]
since: 0.1.0
---

## When to use

- At the top of a list that is too long to look through.

## When not to use

- To pick one of a list in a form, use a [combobox](combobox.md). It has a search field inside.
- To narrow a list by a few fixed things, use [chips](chip.md).

## Example

![A search field with "kale" and a cross to clear it](images/search-field-example-light.png)

<!-- code: SearchFieldSample -->
```kotlin
var query by remember { mutableStateOf("kale") }
SearchField(query, { query = it }, placeholder = "Search notes")
```
<!-- end -->

## Variants

### Found words

Mark the words that were searched for, so people see why a row is there. `highlight` marks them, in a row or a text.

![A search for "plan" with that part marked in two rows](images/search-field-found-words-light.png)

<!-- code: HighlightSample -->
```kotlin
var query by remember { mutableStateOf("plan") }
Column {
    SearchField(query, onValueChange = { query = it }, placeholder = "Search notes")
    listOf("Garden plan", "Planting in March").forEach { ListRow(highlight(it, query)) }
}
```
<!-- end -->

### Raised and filtered

For a long list. `raised` lifts the box off the page, and `onFilter` adds a button that is dark while `filtered`.

![A raised box with a filter button beside it](images/search-field-raised-and-filtered-light.png)

<!-- code: SearchFilterSample -->
```kotlin
var text by remember { mutableStateOf("") }
var filtered by remember { mutableStateOf(true) }
SearchField(
    text,
    { text = it },
    placeholder = "Search notes",
    raised = true,
    filtered = filtered,
    onFilter = { filtered = !filtered }
)
```
<!-- end -->

## States

The empty field shows its placeholder. The cross that clears it comes with the first letter.

![An empty search field, and one with a word and a cross](images/search-field-empty-and-filled-light.png)

## Do and don't

- Do say in the placeholder what is searched: "Search notes".
- Do show results while someone types, when the list is on the phone.
- Do let the field scroll away with the list.
- Do show an `EmptyState` when nothing is found.
- Don't clear the search when someone opens a result and comes back.

## Accessibility

- The cross is read as "Clear". It shows only when there is text.
- The field has no label. TalkBack reads the placeholder as its name, also when there is text.
- TalkBack does not say which words `highlight` marks.

## API

### SearchField

The search box above a list, with a clear button once there is text.

| Name | Type | Default | What it does |
|---|---|---|---|
| `value` | `String` | required | The text in the box. |
| `onValueChange` | `(String) -> Unit` | required | Gets the text after every change. |
| `placeholder` | `String` | required | What is searched, such as "Search notes". |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `focus` | `Boolean` | `false` | Puts the cursor in it when it opens empty, for a page that is there to search. |
| `raised` | `Boolean` | `false` | Lifts it off the page with a light fill and an edge, for a long list. |
| `filtered` | `Boolean` | `false` | Shows the filter button as on. |
| `icon` | `String` | `"search"` | The name of the icon before the text, when it searches something else than the list under it. |
| `onFilter` | `(() -> Unit)?` | `null` | Adds a filter button beside it, and runs after a tap on that. |

### highlight

`text` with every word of `query` marked, for the rows of a search. Upper and lower case count as the same.

```kotlin
fun highlight(text: String, query: String): AnnotatedString
```
