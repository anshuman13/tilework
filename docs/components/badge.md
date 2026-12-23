---
title: Badge
group: Feedback
summary: A small pill with a count or a word.
names: [Badge, BadgeTone]
related: [tag, status-dot, nav-bar]
since: 0.1.0
---

## When to use

- For a count, such as unread messages.
- For the state of a row in one word, when the state matters.

## When not to use

- For a kind or a category, use a [`Tag`](tag.md).
- For a state that a colour and a dot can show, use a [`StatusDot`](status-dot.md).
- For something that can be tapped, use a [`Chip`](chip.md).

## Example

<!-- code: BadgeSample -->
```kotlin
Badge("3", BadgeTone.New)
```
<!-- end -->

## Variants

![The seven tones](images/badge-tones-light.png)

### Counts

![A count, a quiet count and a count on the corner of a bell](images/badge-counts-light.png)

In a row, or on the corner of an icon.

`Quiet` is for a count that asks for nothing. To put one on an icon use a [`BadgedIcon`](nav-bar.md).

## Do and don't

- Do show one badge in a row at most.
- Do write a large count short: "99+".
- Don't show a badge that says 0.

## Accessibility

- TalkBack reads only the text. Say in the row what is counted.
- The tone is not read, so the word has to carry the meaning.
- The text stays on one line, so keep it to a count or one word.

## API

### Badge

A small pill with a count or a status word.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | A count or one short word. |
| `tone` | `BadgeTone` | `BadgeTone.Default` | What it says, which sets the colours. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### BadgeTone

What a badge says; `Quiet` for a count that needs no attention.

Values: `Default`, `Quiet`, `Waiting`, `Done`, `Failed`, `New`, `Running`.
