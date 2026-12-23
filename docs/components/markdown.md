---
title: Markdown
group: Content
summary: Shows Markdown text as a page to read.
names: [Markdown, readingDensity]
related: [text, code-block, link]
since: 0.1.0
---

## When to use

- For text that people or a service wrote in Markdown: notes, answers, release notes.

## When not to use

- For words you write in the app, use [`Text`](text.md) and [`Heading`](text.md).
- For code alone, use a [`CodeBlock`](code-block.md).

## Example

<!-- code: MarkdownSample -->
```kotlin
Markdown("## Packing\n\n- **Rain jacket**\n- Charger\n\nSee the [weather](https://example.com).")
```
<!-- end -->

## Variants

![Headings, lists, a quote, a table and code](images/markdown-every-part-light.png)

### For reading

![A sentence in the larger style for long texts](images/markdown-reading-style-light.png)

Larger text for an article.

Set `muted` for a text that matters less than the rest of the page.

A picture shows as a link, because loading it would tell its server that the text is read.

Set `streaming` while the text still grows. It is then read at most ten times a second.

`onLink` gets every tapped link, `codeIsLink` picks inline code that is a link, and `codeBlock` draws code your own way.

## Do and don't

- Do use `reading` for an article, and not for a line in a list.
- Do put `readingDensity` around it when people can set the size of long texts.
- Don't show Markdown from others with an `onLink` that opens everything without a look at where it goes.

## Accessibility

- Headings can be jumped to with TalkBack.
- Wide tables and long lines of code scroll sideways by themselves, so the page does not.

## API

### Markdown

Shows Markdown text: headings, lists, quotes, tables, code and links. `streaming` is for a text that still grows; it is parsed at most ten times a second. `reading` uses the reading style for long texts. `onLink` gets every tapped link, also one to a file path. Without it, web links open in the browser and other links are plain text. `codeIsLink` picks inline code that is a link too. `codeBlock` draws a code block in place of `CodeBlock`; `closed` is false while the end of the block has not arrived.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The Markdown. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `streaming` | `Boolean` | `false` | Whether the text still grows. |
| `reading` | `Boolean` | `false` | Uses the larger style for long texts. |
| `muted` | `Boolean` | `false` | Shows it in the muted colour, for a text that matters less. |
| `onLink` | `((String) -> Unit)?` | `null` | Gets every tapped link; without it, web links open in the browser. |
| `codeIsLink` | `(String) -> Boolean` | `{ false }` | Picks the inline code that is a link too. |
| `codeBlock` | `(@Composable (text: String, lang: String, closed: Boolean) -> Unit)?` | `null` | Draws a code block in place of `CodeBlock`. |

### readingDensity

Provide this as `LocalDensity` around a long text, so it follows `TextOptions.readingScale` on top of Android's own font size; icons and spacing stay as they are.

```kotlin
fun readingDensity(): Density
```
