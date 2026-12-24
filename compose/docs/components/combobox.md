---
title: Combobox
group: Input
summary: One or several picks out of a long list, with a search field.
names: [Combobox, MultiCombobox]
related: [select, checkbox, search-field]
since: 0.1.0
---

## When to use

- For a pick out of a list that is too long for a menu, such as countries or people.
- Use `MultiCombobox` when more than one may be picked.

## When not to use

- For fewer than about fifteen choices, use a [select](select.md).
- To search the page itself, use a [search field](search-field.md).

## Example

![A field called City with Lisbon in it](images/combobox-example-light.png)

<!-- code: ComboboxSample -->
```kotlin
val cities = listOf("Bergen", "Lisbon", "Oslo", "Porto", "Turku").map { Choice(it, it) }
var chosen by remember { mutableStateOf<String?>("Lisbon") }
Combobox(cities, chosen, { chosen = it }, label = "City")
```
<!-- end -->

## Variants

### Open list

The list opens in a sheet with a search field above it. With one pick, a tap on a row closes it.

![A sheet with a search field and a list of colours](images/combobox-open-list-light.png)

### Several picks

The field says how many are chosen. With `MultiCombobox` every tap applies at once, and Done closes the sheet.

![A field called Tags that says "2 chosen"](images/combobox-several-picks-light.png)

<!-- code: MultiComboboxSample -->
```kotlin
val tags = listOf("Bread", "Fish", "Fruit", "Soup").map { Choice(it, it) }
var chosen by remember { mutableStateOf(setOf("Bread", "Soup")) }
MultiCombobox(tags, chosen, { chosen = it }, label = "Tags")
```
<!-- end -->

## States

From top to bottom: filled, with an error, and off.

![Comboboxes with a value, with an error, and turned off](images/combobox-one-pick-light.png)

## Do and don't

- Do give a `Choice` a `hint` when two have the same name. The search finds it too.
- Do put the most used choices first.
- Don't expect people to type a value that is not in the list. It only takes what is there.

## Accessibility

- The list opens in a `Sheet`, with rows of at least 48dp.
- When nothing matches it says "Nothing found". The words are fields of `Strings`.
- TalkBack reads the label, what is chosen and that it opens a list.
- A long value or choice wraps.

## API

### Combobox

One pick out of a long list, in a sheet with a search field.

| Name | Type | Default | What it does |
|---|---|---|---|
| `items` | `List<Choice>` | required | The choices, in the order they show. |
| `selected` | `String?` | required | The `id` of the chosen one; null for none. |
| `onSelect` | `(String) -> Unit` | required | Gets the `id` of the choice that was tapped. |
| `label` | `String` | required | The name above or beside it, which TalkBack reads. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `placeholder` | `String` | `LocalStrings.current.choose` | Muted text while it is empty. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `error` | `String?` | `null` | What is wrong, in red below it in place of the hint. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |

### MultiCombobox

Several picks out of a long list, in a sheet with a search field; each tap applies at once.

| Name | Type | Default | What it does |
|---|---|---|---|
| `items` | `List<Choice>` | required | The choices, in the order they show. |
| `selected` | `Set<String>` | required | The `id` of every chosen one. |
| `onSelect` | `(Set<String>) -> Unit` | required | Gets the new set after each tap. |
| `label` | `String` | required | The name above or beside it, which TalkBack reads. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `placeholder` | `String` | `LocalStrings.current.choose` | Muted text while it is empty. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `error` | `String?` | `null` | What is wrong, in red below it in place of the hint. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
