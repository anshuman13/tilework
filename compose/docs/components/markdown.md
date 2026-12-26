---
title: Markdown
group: Content
summary: Shows Markdown text as a page to read.
names: [Markdown, Found, FoundText, readingDensity, edgeFade, bottomFade]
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

### What a search found

Marks the first word of the search and scrolls to it. Pass it as `found`. With `word` it marks the word alone, else the line. `FoundText` does the same for a text without Markdown.

![The first of two lines on a mark, with "tomatoes" in it](images/markdown-what-a-search-found-light.png)

<!-- code: FoundTextSample -->
```kotlin
FoundText(AnnotatedString("Water the tomatoes on Friday\nBuy new pots"), Found("tomatoes"))
```
<!-- end -->

### Options

- `muted` is for a text that matters less than the rest of the page.
- `streaming` is for a text that still grows. It is then read at most ten times a second, and new words fade in. Set `fresh` to fade in the first words too.
- `atOnce` gives a short text its height before it is first drawn, so a long list does not jump.
- `onLink` gets every tapped link, and `codeIsLink` picks inline code that is a link.
- `codeBlock` draws code your own way. It gets `found` when the search found something in that code.

## Do and don't

- Do use `reading` for an article, and not for a line in a list.
- Do put `readingDensity` around it when people can set the size of long texts.
- Don't show Markdown from others with an `onLink` that opens everything without a look at where it goes.

## Accessibility

- Headings can be jumped to with TalkBack.
- Wide tables and long lines of code scroll sideways by themselves, so the page does not.

## API

### Markdown

Shows Markdown text: headings, lists, quotes, tables, code and links. `streaming` is for a text that still grows; it is parsed at most ten times a second. `reading` uses the reading style for long texts. `onLink` gets every tapped link, also one to a file path. Without it, web links open in the browser and other links are plain text. `codeIsLink` picks inline code that is a link too. `codeBlock` draws a code block in place of `CodeBlock`; `closed` is false while the end of the block has not arrived. `found` marks what a search found in it and scrolls there. A `codeBlock` of yours gets it when it is in there.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The Markdown. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `streaming` | `Boolean` | `false` | Whether the text still grows. New words fade in. |
| `reading` | `Boolean` | `false` | Uses the larger style for long texts. |
| `muted` | `Boolean` | `false` | Shows it in the muted colour, for a text that matters less. |
| `onLink` | `((String) -> Unit)?` | `null` | Gets every tapped link; without it, web links open in the browser. |
| `codeIsLink` | `(String) -> Boolean` | `{ false }` | Picks the inline code that is a link too. |
| `codeBlock` | `(@Composable (text: String, lang: String, closed: Boolean, found: Found?) -> Unit)?` | `null` | Draws a code block in place of `CodeBlock`. |
| `fresh` | `Boolean` | `false` | Fades in the first words of a growing text too, for one that comes while people look on. |
| `found` | `Found?` | `null` | What a search found in it. |
| `atOnce` | `Boolean` | `false` | Reads the text before it is first drawn, so it has its height at once, as a long list needs. Only for short texts. |

### Found

What a search found, for `FoundText`, `Markdown` and `CodeBlock` to mark.

| Name | Type | Default | What it does |
|---|---|---|---|
| `query` | `String` | required | What people searched for. |
| `word` | `Boolean` | `false` | Marks only the first word of `query`, for stepping from hit to hit. Without it the whole line stands out. |

### FoundText

A text in which what a search found stands out and scrolls into view.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `AnnotatedString` | required | The text. |
| `found` | `Found?` | required | What to mark; null or words that are not in the text mark nothing. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `style` | `TextStyle` | `Type.body` | The text style, with its colour. |
| `maxLines` | `Int` | `Int.MAX_VALUE` | Cuts the text after this many lines. |
| `overflow` | `TextOverflow` | `TextOverflow.Clip` | What shows where the text is cut. |
| `softWrap` | `Boolean` | `true` | Whether long lines go on below. |
| `onTextLayout` | `(TextLayoutResult) -> Unit` | `{}` | Gets how the text was laid out. |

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
