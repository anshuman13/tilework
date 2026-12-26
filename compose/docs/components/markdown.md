---
title: Markdown
group: Content
summary: Shows Markdown text as a page to read.
names: [Markdown, readingDensity, edgeFade, bottomFade]
related: [text, code-block, link]
since: 0.1.0
---

## When to use

- For text that people or a service wrote in Markdown: notes, answers, release notes.

## When not to use

- For words you write in the app, use [text](text.md) and a [heading](text.md).
- For code alone, use a [code block](code-block.md).

## Example

![A packing list with a heading, a bold word and a link](images/markdown-example-light.png)

<!-- code: MarkdownSample -->
```kotlin
val note = """
    ## Packing

    - **Rain jacket**
    - Charger

    See the [weather](https://example.com) before you go.
""".trimIndent()
Markdown(note)
```
<!-- end -->

## Variants

### All it can draw

Headings, lists, quotes, tables and code. A picture shows as a link, because loading it would tell its server that the text is read.

![Headings, lists, a quote, a table and code](images/markdown-every-part-light.png)

### For reading

The style for an article. Set `reading`.

![A sentence in the style for long texts](images/markdown-reading-style-light.png)

### Options

- `muted` is for a text that matters less than the rest of the page.
- `streaming` is for a text that still grows. It is then read at most ten times a second.
- `onLink` gets every tapped link, and `codeIsLink` picks inline code that is a link.
- `codeBlock` draws code your own way.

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

### edgeFade

Fades the side a sideways scroller can still move toward; put it before `horizontalScroll` with the same `state`.

```kotlin
fun Modifier.edgeFade(state: ScrollState): Modifier
```

### bottomFade

Fades the last line of something that is cut at its bottom, so it reads as continuing.

```kotlin
fun Modifier.bottomFade(): Modifier
```
