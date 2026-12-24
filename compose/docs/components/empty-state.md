---
title: Empty state
group: Feedback
summary: What a list or page shows when it has nothing.
names: [EmptyState]
related: [error-state, skeleton]
since: 0.1.0
---

## When to use

- For a list without rows, a search without results or a page nobody has used yet.

## When not to use

- When loading failed, use an [error state](error-state.md).
- While it still loads, use a [spinner with its text](spinner.md) or a [skeleton](skeleton.md).
- For an empty part of a page that has other things, leave the part out.

## Example

![A note icon, "No notes yet", a hint and the button New note](images/empty-state-example-light.png)

<!-- code: EmptyStateSample -->
```kotlin
EmptyState("No notes yet", hint = "Write one and it shows up here.", icon = "note") {
    Button("New note", onClick = {})
}
```
<!-- end -->

## Variants

### On a page

For a page that is empty as a whole. Set `small` to false, and it starts a third down the screen, in the same place on every page.

![An icon, a title, a hint and a filled button on a page](images/empty-state-on-a-page-light.png)

### In a list

One line is enough in a part of a page.

!["No notes yet" as one line](images/empty-state-in-a-list-light.png)

## Do and don't

- Do say what will show here and how to get it.
- Do give it one action at most.
- Don't blame people: "No notes yet", not "You have no notes".
- Don't use jokes. They wear off.

## Accessibility

- The icon is not read, so the title has to say it.
- When it does not fit on a low screen it moves up, so the button stays in view.

## API

### EmptyState

What a list or page shows when it has nothing; `small` = false fills a whole page.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | What is missing, such as "No notes yet". |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `hint` | `String?` | `null` | What will show here, or what to do. |
| `icon` | `String?` | `null` | The name of an icon above the title. |
| `small` | `Boolean` | `true` | Fits it in a list; false fills a page. |
| `action` | `(@Composable () -> Unit)?` | `null` | One button. |
