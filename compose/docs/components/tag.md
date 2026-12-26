---
title: Tag
group: Feedback
summary: A word on a coloured fill that says what something is.
names: [Tag, Status, color, container, onContainer]
related: [badge, chip, banner]
since: 0.1.0
---

## When to use

- For the status or the kind of a thing, in one or two words: "Paid", "Draft".

## When not to use

- For a count, use a [badge](badge.md).
- For something that can be tapped, use a [chip](chip.md).
- For a message with a sentence, use a [banner](banner.md).

## Example

![Draft in grey, Paid in green, Due soon in yellow and Failed in red](images/tag-example-light.png)

<!-- code: TagSample -->
```kotlin
Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    Tag("Draft")
    Tag("Paid", Status.Ok)
    Tag("Due soon", Status.Warn)
    Tag("Failed", Status.Err)
}
```
<!-- end -->

## Variants

### Your own mark

For an icon or a text of your own in the same colours, take `Status.color()`, and `Status.container()` with `Status.onContainer()` on it.

## Do and don't

- Do use the same word and status for the same thing everywhere.
- Do leave out the tag for the usual case. When most bills are paid, mark the others.
- Don't use `Err` for something that is only unusual.

## Accessibility

- TalkBack reads the word and not the colour.
- The text does not wrap, so keep it short.

## API

### Tag

A word on a coloured fill that says what something is; it cannot be tapped, use `Chip` for that.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The words it shows. |
| `status` | `Status` | `Status.Neutral` | What it reports, which sets the colours. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### Status

What a `Tag` reports, which sets its colours.

Values: `Neutral`, `Ok`, `Warn`, `Err`, `Run`, `Info`.

### color

The colour of a status for an icon or text on the page.

```kotlin
fun Status.color(): Color
```

The colour of a change, for a number of your own.

```kotlin
fun StatTone.color(): Color
```

### container

The fill of a status; put `onContainer` text on it.

```kotlin
fun Status.container(): Color
```

### onContainer

The text colour on `container`.

```kotlin
fun Status.onContainer(): Color
```
