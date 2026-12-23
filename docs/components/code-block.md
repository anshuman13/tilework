---
title: Code block
group: Marks and content
summary: Code in a box, with its language and a copy button.
names: [CodeBlock, Mono, CopyText, rememberCopyText, rememberPasteText, LocalNotice, well]
related: [markdown]
since: 0.1.0
---

## When to use

- For code or a command that people read or copy.

## When not to use

- For a word of code in a sentence, use [`Text`](text.md) with a span in the `Mono` style.
- For a whole text with code in it, use [`Markdown`](markdown.md). It draws its code blocks with this.

## Example

<!-- code: CodeBlockSample -->
```kotlin
CodeBlock("val seeds = listOf(\"beans\", \"dill\")", lang = "kotlin")
```
<!-- end -->

## Variants

![A block of Kotlin with its name above it, and a block without a name](images/code-block-with-a-language-without-light.png)

`colored` takes the same text with syntax colours. `actions` puts your own icon buttons before the copy button.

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

The way to copy text from a button of your own.

```kotlin
fun rememberCopyText(): CopyText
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
