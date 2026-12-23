---
title: Text
group: Content
summary: Words on a page, with their size and colour set by what they are for.
names: [Text, Heading, SlotText, OneLine, ContentColor, TextRole, TextTone, HeadingRole, textStyle, currentContentColor]
related: [markdown, link, section]
since: 0.1.0
---

## When to use

- `Text` for words on a page. Pick a `role`, and the size and colour follow.
- `Heading` for the title of a page or a part of it.
- `OneLine` for a name that must not wrap, such as a file.
- `SlotText` inside something that sets the colour, such as a bar.

## When not to use

- For text with headings, lists or code, use [`Markdown`](markdown.md).
- For words that open something, use a [`Link`](link.md).
- For the name of a group of rows, use a [`SectionHeader`](section.md).

## Example

<!-- code: TextSample -->
```kotlin
Column {
    Text("Water the lemon tree")
    Text("Every third day while it is warm", role = TextRole.Meta)
}
```
<!-- end -->

## Variants

![The five roles, from body to reading](images/text-roles-light.png)

### Tones

![The four tones: default, muted, red and green](images/text-tones-light.png)

Muted for less, red for failed, green for done.

### Headings

![The four levels of a heading](images/text-levels-light.png)

Four levels, by weight and size.

<!-- code: HeadingSample -->
```kotlin
Heading("Garden plan")
```
<!-- end -->

### Parts of a sentence

![A sentence with bold and coloured words](images/text-with-spans-light.png)

Bold or coloured words.

<!-- code: TextSpansSample -->
```kotlin
Text(
    buildAnnotatedString {
        append("Leaves at ")
        withStyle(SpanStyle(fontWeight = FontWeight.SemiBold)) { append("9:12") }
    }
)
```
<!-- end -->

### One line

![A long name cut off at the end of its line](images/text-tap-to-unfold-light.png)

Cut at the end. A tap shows the rest.

<!-- code: OneLineSample -->
```kotlin
OneLine("A long name that is cut at the end of the line and opens when you tap it")
```
<!-- end -->

### Icons and text in one colour

`ContentColor` sets the colour that icons and `SlotText` inside it take.

![An icon and a word in the accent colour](images/text-icons-and-text-take-the-colour-light.png)

<!-- code: ContentColorSample -->
```kotlin
ContentColor(palette.accent) {
    Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        TileworkIcon("heart")
        SlotText("Saved")
    }
}
```
<!-- end -->

## Do and don't

- Do use sentence case.
- Do make a title stand out with weight and space before you use a bigger size.
- Don't set `color` to `fgFaint`. It is for icons, and too weak to read.
- Don't use a tone for looks. Red means that something failed.

## Accessibility

- People who use TalkBack can jump from `Heading` to `Heading`.
- Text grows with the text size of the phone. Leave it room to wrap.
- TalkBack reads all of a `OneLine`, also when it is cut.

## API

### Text

Plain text by its role; the style and colour follow from `role` and `tone`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The words it shows. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `role` | `TextRole` | `TextRole.Body` | What it is for, which sets its size and colour. |
| `tone` | `TextTone` | `TextTone.Default` | A colour with a meaning. |
| `style` | `TextStyle` | `textStyle(role)` | A style of your own, in place of the one of `role`. |
| `color` | `Color` | `textColor(role, tone, palette)` | A colour of your own, in place of the one of `tone`. |
| `maxLines` | `Int` | `Int.MAX_VALUE` | The most lines before it is cut. |
| `overflow` | `TextOverflow` | `TextOverflow.Clip` | How a cut text ends. |
| `softWrap` | `Boolean` | `true` | Whether it wraps. |
| `minLines` | `Int` | `1` | The least height, in lines of text. |
| `fontWeight` | `FontWeight?` | `null` | How bold it is. |
| `fontStyle` | `FontStyle?` | `null` | Upright or italic. |
| `textAlign` | `TextAlign?` | `null` | Where the text sits in its width. |
| `textDecoration` | `TextDecoration?` | `null` | A line under or through the text. |
| `onTextLayout` | `((TextLayoutResult) -> Unit)?` | `null` | Gets the measured text. |

Text with spans or links, with the look of body text.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `AnnotatedString` | required | The words with their spans or links. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `style` | `TextStyle` | `Type.body` | The style around the spans. |
| `color` | `Color` | `palette.fg` | The colour around the spans. |
| `maxLines` | `Int` | `Int.MAX_VALUE` | The most lines before it is cut. |
| `overflow` | `TextOverflow` | `TextOverflow.Clip` | How a cut text ends. |
| `softWrap` | `Boolean` | `true` | Whether it wraps. |
| `minLines` | `Int` | `1` | The least height, in lines of text. |
| `fontWeight` | `FontWeight?` | `null` | How bold it is. |
| `fontStyle` | `FontStyle?` | `null` | Upright or italic. |
| `textAlign` | `TextAlign?` | `null` | Where the text sits in its width. |
| `inlineContent` | `Map<String, InlineTextContent>` | `emptyMap()` | What stands inside the text, such as an icon, by its id. |
| `onTextLayout` | `(TextLayoutResult) -> Unit` | `{}` | Gets the measured text. |

### Heading

A title that TalkBack users can jump to.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The title. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `role` | `HeadingRole` | `HeadingRole.Title` | Its level. |

### SlotText

Text that takes its style and colour from the component around it, such as a button or a menu.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The words it shows. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `color` | `Color` | `Color.Unspecified` | A colour of your own, in place of the one around it. |
| `fontWeight` | `FontWeight?` | `null` | How bold it is. |
| `maxLines` | `Int` | `Int.MAX_VALUE` | The most lines before it is cut. |
| `overflow` | `TextOverflow` | `TextOverflow.Clip` | How a cut text ends. |

### OneLine

Text that must stay on one line, such as a tab, a chip or a chart label. A cut text opens to wrap on tap and folds on a second tap. In a clickable row (`inRow`) the row keeps its tap and a long press shows the full text in a popup; set `popup` to false where the long press opens a menu. `lines` is how many show before the text is cut.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `CharSequence` | required | The words it shows. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `style` | `TextStyle` | `Type.body` | The style of the text. |
| `color` | `Color` | `palette.fg` | The colour of the text. |
| `deco` | `TextDecoration?` | `null` | A line under or through the text. |
| `inRow` | `Boolean` | `false` | Leaves the tap to the row around it. |
| `popup` | `Boolean` | `inRow` | Shows the full text after a long press. |
| `lines` | `Int` | `1` | The most lines before it is cut. |
| `align` | `TextAlign?` | `null` | Where the text sits in its width. |

### ContentColor

Sets the colour that icons and `SlotText` inside take.

| Name | Type | Default | What it does |
|---|---|---|---|
| `color` | `Color` | required | The colour for everything inside. |
| `content` | `@Composable () -> Unit` | required | What stands inside it. |

### TextRole

What a text is for, which sets its size and colour.

Values: `Body`, `Meta`, `Caption`, `Label`, `Reading`.

### TextTone

A colour for a text with a meaning of its own.

Values: `Default`, `Muted`, `Danger`, `Ok`.

### HeadingRole

The level of a `Heading`.

Values: `LargeTitle`, `Title`, `Headline`, `Section`.

### textStyle

The style of a text role, for a text you draw yourself.

```kotlin
fun textStyle(role: TextRole): TextStyle
```

### currentContentColor

The colour that icons and `SlotText` take here, for what you draw beside them.

```kotlin
val currentContentColor: Color @Composable get()
```
