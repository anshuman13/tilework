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

- For a kind or a category, use a [tag](tag.md).
- For a state that a colour and a dot can show, use a [status dot](status-dot.md).
- For something that can be tapped, use a [chip](chip.md).

## Example

![Two rows with a count at the end, 3 and 128](images/badge-example-light.png)

<!-- code: BadgeSample -->
```kotlin
Column {
    ListRow("Noor Lind", "On the train", state = { Badge("3", BadgeTone.New) })
    ListRow("Garden club", "Plants for free", state = { Badge("128", BadgeTone.Quiet) })
}
```
<!-- end -->

## Variants

### Tones

Grey is for a count, yellow waits for someone, green is done and red has failed. In the order of the picture: `Default`, `Quiet`, `Waiting`, `Done`, `Failed`, `New` and `Running`.

![Seven badges: two counts and five words](images/badge-tones-light.png)

### On an icon

For a count on the page that an icon opens. Use a [`BadgedIcon`](nav-bar.md).

![Messages with a 3 on the corner of its icon](images/badge-on-an-icon-light.png)

<!-- code: BadgedIconSample -->
```kotlin
NavBar(
    listOf(
        RailItem("Notes", selected = true, onClick = {}) { TileworkIcon("note") },
        RailItem("Messages", selected = false, onClick = {}) {
            BadgedIcon(badge = { Badge("3", BadgeTone.New) }) {
                TileworkIcon("mail", desc = "3 new messages")
            }
        }
    )
)
```
<!-- end -->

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
