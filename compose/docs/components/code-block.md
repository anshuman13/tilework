---
title: Code block
group: Content
summary: Code in a box, with its language and a copy button.
names: [CodeBlock, Mono, CopyText, rememberCopyText, rememberPasteText, LocalNotice, well]
related: [markdown]
since: 0.1.0
---

## When to use

- For code or a command that people read or copy.

## When not to use

- For a word of code in a sentence, use [text](text.md) with a span in the `Mono` style.
- For a whole text with code in it, use [Markdown](markdown.md). It draws its code blocks with this.

## Example

![Two lines of Kotlin with the language above and a copy button](images/code-block-example-light.png)

<!-- code: CodeBlockSample -->
```kotlin
val code = """
    val seeds = listOf("beans", "dill")
    seeds.forEach { plant(it) }
""".trimIndent()
CodeBlock(code, lang = "kotlin")
```
<!-- end -->

## Variants

### Colours

Pass the same text with your own syntax colours as `colored`.

![A line of Kotlin with its words in colour](images/code-block-colours-light.png)

<!-- code: CodeBlockColoredSample -->
```kotlin
val word = SpanStyle(color = palette.accentText)
val text = SpanStyle(color = palette.ok)
val code = buildAnnotatedString {
    withStyle(word) { append("val") }
    append(" seeds = listOf(")
    withStyle(text) { append("\"beans\"") }
    append(")")
}
CodeBlock(code.text, lang = "kotlin", colored = code)
```
<!-- end -->

### Without a language

For a command or plain text. A line that does not fit scrolls sideways. `actions` puts your own icon buttons before the copy button.

![A long command that runs behind the copy button](images/code-block-without-a-language-light.png)

## Do and don't

- Do write the language, so people know where to paste it.
- Do set `LocalNotice` once in your app. Copying then says "Code copied".
- Don't use it for error messages meant for people. Say what went wrong in words.

## Accessibility

- The copy button is read as "Copy code". The words are fields of `Strings`.
- Long lines scroll sideways, or wrap with `codeWrap` in `TextOptions`.

## API

### CodeBlock

Code in a box with its language and a copy button. `colored` is the same text with syntax colours; `actions` come before the copy button.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The code. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `lang` | `String` | `""` | The language, as written above the code. |
| `colored` | `AnnotatedString?` | `null` | The same text with syntax colours. |
| `found` | `Found?` | `null` | What a search found in the code. |
| `actions` | `@Composable RowScope.() -> Unit` | `{}` | Icon buttons before the copy button. |

### Mono

The style of code and other text in fixed columns; its size follows `TextOptions.codeSize`.

```kotlin
val Mono: TextStyle
```

### CopyText

Puts text on the clipboard and says so through `LocalNotice`, with an optional hint after it.

```kotlin
class CopyText
```

### rememberCopyText

The way to copy text from a button of your own; `quiet` says nothing, for a page that shows it in its own place.

```kotlin
fun rememberCopyText(quiet: Boolean = false): CopyText
```

### rememberPasteText

The way to read the text on the clipboard; null when there is none. Call it only after a tap, because Android tells people each time.

```kotlin
fun rememberPasteText(): () -> String?
```

### LocalNotice

Provide this once near the top of the app to show a short message, such as "Code copied", in your snackbar.

```kotlin
val LocalNotice: ProvidableCompositionLocal<((String) -> Unit)?>
```

### well

The fill and outline of a box for raw output or code; pass `palette`.

```kotlin
fun Modifier.well(c: TileworkColors): Modifier
```
