---
title: Accordion
group: Layout
summary: A title that opens and closes the text under it.
names: [Accordion]
related: [section, tree]
since: 0.1.0
---

## When to use

- For questions and answers, or details that most people skip.

## When not to use

- For a group of rows, use a [section header](section.md) with `onToggle`.
- For something everyone needs, show it.
- For entries inside each other, use a [tree](tree.md).

## Example

![Two questions, with the answer of the first one open](images/accordion-example-light.png)

<!-- code: AccordionSample -->
```kotlin
var open by remember { mutableStateOf("share") }
fun toggle(id: String) {
    open = if (open == id) "" else id
}
Column {
    Accordion("Can I share a list?", open == "share", onToggle = { toggle("share") }) {
        Text("Yes, from the menu of the list.")
    }
    Hairline()
    Accordion("Where are my notes kept?", open == "kept", onToggle = { toggle("kept") }) {
        Text("On this phone.")
    }
}
```
<!-- end -->

## States

From top to bottom: open, closed with a hint, and off.

![One question that is open, one closed with a hint, and one that is off](images/accordion-open-closed-off-light.png)

## Do and don't

- Do write a title that tells people whether to open it.
- Do put a `Hairline` between several.
- Don't hide an error or a required field in a closed one.
- Don't close one when another opens. People may want to read both.

## Accessibility

- TalkBack offers to expand or collapse it.
- When animations are off on the phone, it opens at once.
- A long title wraps.

## API

### Accordion

A title that opens and closes the content under it; put several under each other with a `Hairline` between them.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | The question or the name of what is inside. |
| `open` | `Boolean` | required | Whether the content shows. |
| `onToggle` | `() -> Unit` | required | Runs after a tap on the title. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `hint` | `String?` | `null` | A muted line under the title. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | What stands inside it. |
