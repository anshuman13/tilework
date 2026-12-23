---
title: Floating button
group: Actions
summary: The main action of a list, floating over it.
names: [Fab, ExtendedFab]
related: [button, app-scaffold, list-row]
since: 0.1.0
---

## When to use

- For the one action people come to a list for, usually adding something.
- Use `ExtendedFab` when the icon alone does not say what is added.

## When not to use

- For an action on a form or a detail page, use a [`Button`](button.md).
- For a second action, use an [`IconBtn`](icon-button.md) in the [`PageHeader`](page-header.md).

## Example

<!-- code: FabSample -->
```kotlin
Fab("add", label = "New note", onClick = {})
```
<!-- end -->

## Variants

![A round button with a plus](images/fab-icon-alone-light.png)

### With words

![Two long buttons with "New note", one with an icon and one without](images/fab-with-words-light.png)

When the plus alone does not say what is added.

<!-- code: ExtendedFabSample -->
```kotlin
ExtendedFab("New note", onClick = {}, icon = "add")
```
<!-- end -->

## States

- It cannot be turned off. Leave it out when nothing can be added.

## Do and don't

- Do leave `Tokens.fabClear` of space under the list, so the last row can scroll out from under it.
- Do mark it with `aboveSnacks`, so a toast does not cover it.
- Don't show two on one page.
- Don't use it for an action that deletes.

## Accessibility

- `label` is what TalkBack reads for a `Fab`. An `ExtendedFab` is read by its text.
- It is 56dp high, more than the 48dp a finger needs.
- With a large text size the words of an `ExtendedFab` wrap and the button grows.

## API

### Fab

The round button that floats over a list for its main action, such as adding; one on a page.

| Name | Type | Default | What it does |
|---|---|---|---|
| `icon` | `String` | required | The name of the icon. |
| `label` | `String` | required | What it does. TalkBack reads it. |
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### ExtendedFab

A `Fab` with its action in words, for a page where the icon alone is not clear.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The action, such as "New note". |
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `icon` | `String?` | `null` | The name of an icon before the text. |
