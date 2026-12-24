---
title: Link
group: Actions
summary: Words on their own line that open something.
names: [Link]
related: [button, text, list-row]
since: 0.1.0
---

## When to use

- To open a page or a web address that is not the main thing here, such as a guide.

## When not to use

- For an action such as saving, use a [button](button.md).
- For an entry in a list, use a [list row](list-row.md).
- For a link inside a sentence, give [text](text.md) an `AnnotatedString` with a link annotation.

## Example

![A sentence about tomatoes with "Read the guide" under it](images/link-example-light.png)

<!-- code: LinkSample -->
```kotlin
Column {
    Text("Tomatoes need six hours of sun.")
    Link("Read the guide", onClick = {})
}
```
<!-- end -->

## Variants

### Small

For a link that matters less, such as under a form. Set `role` to `TextRole.Caption`.

![A small line about messages with "Stop the messages" under it](images/link-small-light.png)

<!-- code: LinkSmallSample -->
```kotlin
Column {
    Text("You get one message a week.", role = TextRole.Caption)
    Link("Stop the messages", onClick = {}, role = TextRole.Caption)
}
```
<!-- end -->

## States

One that is off is faded and takes no taps. When it never works here, leave it out.

![A link that is faded](images/link-off-light.png)

## Do and don't

- Do say where it leads: "Read the guide".
- Don't write "Click here" or "More".
- Don't make a link of a word that only needs weight.

## Accessibility

- It can be tapped on at least 48dp of height, also with a small text.
- TalkBack reads the words, and not that it is a link. They have to say what opens.
- A long text wraps.

## API

### Link

A text on its own line that opens something; for a link inside a sentence use an annotated string.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | Where it leads, such as "Read the guide". |
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `role` | `TextRole` | `TextRole.Body` | The size of the text. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
