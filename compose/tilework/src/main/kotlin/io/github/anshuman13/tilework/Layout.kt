package io.github.anshuman13.tilework

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.text.InlineTextContent
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.github.anshuman13.tilework.colors.TileworkColors
import androidx.compose.material3.Text as M3Text

private const val DISABLED_ALPHA = 0.38f

/** What a text is for, which sets its size and colour. */
public enum class TextRole { Body, Meta, Caption, Label, Reading }

/** A colour for a text with a meaning of its own. */
public enum class TextTone { Default, Muted, Danger, Ok }

/** The level of a [Heading]. */
public enum class HeadingRole { LargeTitle, Title, Headline, Section }

/** The style of a text role, for a text you draw yourself. */
public fun textStyle(role: TextRole): TextStyle = when (role) {
    TextRole.Body -> Type.body
    TextRole.Meta -> Type.meta
    TextRole.Caption -> Type.caption
    TextRole.Label -> Type.label
    TextRole.Reading -> Type.reading
}

internal fun headingStyle(role: HeadingRole): TextStyle = when (role) {
    HeadingRole.LargeTitle -> Type.largeTitle
    HeadingRole.Title -> Type.title
    HeadingRole.Headline -> Type.headline
    HeadingRole.Section -> Type.footnote
}

// From this text size on a name and a value need the room more evenly.
private const val LARGE_TEXT = 1.3f
private const val HALF = 0.5f
private const val TWO_THIRDS = 2f / 3

// The most of the room that a value beside a name takes, so the name can be read. Its longest word stays whole.
internal fun Modifier.besideName(): Modifier = layout { value, room ->
    val share = if (fontScale > LARGE_TEXT) HALF else TWO_THIRDS
    val shown = if (room.hasBoundedWidth) {
        val word = value.minIntrinsicWidth(Constraints.Infinity)
        val most = maxOf((room.maxWidth * share).toInt(), word, room.minWidth).coerceAtMost(room.maxWidth)
        value.measure(room.copy(maxWidth = most))
    } else {
        value.measure(room)
    }
    layout(shown.width, shown.height) { shown.place(0, 0) }
}

// A name at the start and its value at the end. When both do not fit on a line, each gets half, or what is left.
@Composable
internal fun NameAndValue(modifier: Modifier = Modifier, content: @Composable () -> Unit) =
    Layout(content, modifier) { (name, value), room ->
        val (start, end) = listOf(name, value).map { it.maxIntrinsicWidth(Constraints.Infinity) }
        val gap = Tokens.sp4.roundToPx()
        val all = if (room.hasBoundedWidth) room.maxWidth else start + gap + end
        val wide = (all - gap).coerceAtLeast(0)
        val shown = value.measure(Constraints(maxWidth = minOf(end, maxOf(wide - start, wide / 2))))
        val named = name.measure(Constraints(maxWidth = wide - shown.width))
        val height = maxOf(shown.height, named.height)
        layout(all, height) {
            named.placeRelative(0, (height - named.height) / 2)
            shown.placeRelative(all - shown.width, (height - shown.height) / 2)
        }
    }

// A number keeps its sign in front and its unit behind it, also between words that read from right to left.
internal fun TextStyle.asValue(): TextStyle = copy(textDirection = TextDirection.ContentOrLtr)

// Meta and caption are muted unless a tone says otherwise.
internal fun textColor(role: TextRole, tone: TextTone, c: TileworkColors): Color = when (tone) {
    TextTone.Muted -> c.fgMuted
    TextTone.Danger -> c.err
    TextTone.Ok -> c.ok
    TextTone.Default -> if (role == TextRole.Meta || role == TextRole.Caption) c.fgMuted else c.fg
}

internal fun headingColor(role: HeadingRole, c: TileworkColors): Color =
    if (role == HeadingRole.Section) c.fgMuted else c.fg

/**
 * Plain text by its role; the style and colour follow from [role] and [tone].
 *
 * @param role What it is for, which sets its size and colour.
 * @param tone A colour with a meaning.
 * @param style A style of your own, in place of the one of [role].
 * @param color A colour of your own, in place of the one of [tone].
 * @param maxLines The most lines before it is cut.
 * @param overflow How a cut text ends.
 * @param softWrap Whether it wraps.
 * @param minLines The least height, in lines of text.
 * @param fontWeight How bold it is.
 * @param fontStyle Upright or italic.
 * @param textAlign Where the text sits in its width.
 * @param textDecoration A line under or through the text.
 * @param onTextLayout Gets the measured text.
 * @sample io.github.anshuman13.tilework.samples.TextSample
 */
@Composable
public fun Text(
    text: String,
    modifier: Modifier = Modifier,
    role: TextRole = TextRole.Body,
    tone: TextTone = TextTone.Default,
    style: TextStyle = textStyle(role),
    color: Color = textColor(role, tone, palette),
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow = TextOverflow.Clip,
    softWrap: Boolean = true,
    minLines: Int = 1,
    fontWeight: FontWeight? = null,
    fontStyle: FontStyle? = null,
    textAlign: TextAlign? = null,
    textDecoration: TextDecoration? = null,
    onTextLayout: ((TextLayoutResult) -> Unit)? = null,
): Unit = M3Text(
    text, modifier, color = color, style = style, maxLines = maxLines, overflow = overflow, softWrap = softWrap,
    minLines = minLines, fontWeight = fontWeight, fontStyle = fontStyle, textAlign = textAlign,
    textDecoration = textDecoration, onTextLayout = onTextLayout,
)

/**
 * Text that takes its style and colour from the component around it, such as a button or a menu.
 *
 * @param color A colour of your own, in place of the one around it.
 * @param fontWeight How bold it is.
 * @param maxLines The most lines before it is cut.
 * @param overflow How a cut text ends.
 * @sample io.github.anshuman13.tilework.samples.SlotTextSample
 */
@Composable
public fun SlotText(
    text: String,
    modifier: Modifier = Modifier,
    color: Color = Color.Unspecified,
    fontWeight: FontWeight? = null,
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow = TextOverflow.Clip
): Unit =
    M3Text(text, modifier, color = color, fontWeight = fontWeight, maxLines = maxLines, overflow = overflow)

/**
 * Text with spans or links, with the look of body text.
 *
 * @param text The words with their spans or links.
 * @param style The style around the spans.
 * @param color The colour around the spans.
 * @param maxLines The most lines before it is cut.
 * @param overflow How a cut text ends.
 * @param softWrap Whether it wraps.
 * @param minLines The least height, in lines of text.
 * @param fontWeight How bold it is.
 * @param fontStyle Upright or italic.
 * @param textAlign Where the text sits in its width.
 * @param inlineContent What stands inside the text, such as an icon, by its id.
 * @param onTextLayout Gets the measured text.
 * @sample io.github.anshuman13.tilework.samples.TextSpansSample
 */
@Composable
public fun Text(
    text: AnnotatedString,
    modifier: Modifier = Modifier,
    style: TextStyle = Type.body,
    color: Color = palette.fg,
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow = TextOverflow.Clip,
    softWrap: Boolean = true,
    minLines: Int = 1,
    fontWeight: FontWeight? = null,
    fontStyle: FontStyle? = null,
    textAlign: TextAlign? = null,
    inlineContent: Map<String, InlineTextContent> = emptyMap(),
    onTextLayout: (TextLayoutResult) -> Unit = {},
): Unit = M3Text(
    text, modifier, color = color, style = style, maxLines = maxLines, overflow = overflow, softWrap = softWrap,
    minLines = minLines, fontWeight = fontWeight, fontStyle = fontStyle, textAlign = textAlign,
    inlineContent = inlineContent, onTextLayout = onTextLayout,
)

/**
 * A title that TalkBack users can jump to.
 *
 * @param text The title.
 * @param role Its level.
 * @sample io.github.anshuman13.tilework.samples.HeadingSample
 */
@Composable
public fun Heading(
    text: String,
    modifier: Modifier = Modifier,
    role: HeadingRole = HeadingRole.Title,
): Unit = M3Text(
    text,
    modifier.semantics { heading() },
    style = headingStyle(role),
    color = headingColor(role, palette),
)

/**
 * A text on its own line that opens something; for a link inside a sentence use an annotated string.
 *
 * @param text Where it leads, such as "Read the guide".
 * @param role The size of the text.
 * @sample io.github.anshuman13.tilework.samples.LinkSample
 */
@Composable
public fun Link(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    role: TextRole = TextRole.Body,
    enabled: Boolean = true
): Unit = M3Text(
    text,
    modifier.defaultMinSize(
        minHeight = Tokens.touch
    ).alpha(if (enabled) 1f else DISABLED_ALPHA).clickable(enabled, onClickLabel = text, onClick = onClick)
        .wrapContentHeight(Alignment.CenterVertically),
    style = textStyle(role),
    color = if (enabled) palette.link else palette.fgMuted,
)

/**
 * [text] with every word of [query] marked, for the rows of a search. Upper and lower case count as the same.
 */
@Composable
public fun highlight(text: String, query: String): AnnotatedString {
    val mark = SpanStyle(background = palette.accentSoft, color = palette.fg)
    return remember(text, query, mark) { marked(text, query, mark) }
}

internal fun marked(text: String, query: String, mark: SpanStyle): AnnotatedString = buildAnnotatedString {
    append(text)
    query.split(Regex("""\s+""")).filter { it.isNotEmpty() }.distinct().forEach { word ->
        var at = text.indexOf(word, ignoreCase = true)
        while (at >= 0) {
            addStyle(mark, at, at + word.length)
            at = text.indexOf(word, at + word.length, ignoreCase = true)
        }
    }
}

/**
 * The space from the side of the page to what stands here: none inside something that has its own, such as a [Sheet],
 * else [Tokens.listPad]. For what your app lays out itself beside a [SectionHeader].
 */
public val edgePad: Dp @Composable get() = if (LocalSheetPadded.current) 0.dp else Tokens.listPad

/**
 * Put this around parts in a box of your own that already has space at its sides, so a [SectionHeader] in it does not
 * add its own.
 *
 * @param content What is in the box.
 * @sample io.github.anshuman13.tilework.samples.WithinPaddingSample
 */
@Composable
public fun WithinPadding(content: @Composable () -> Unit): Unit =
    CompositionLocalProvider(LocalSheetPadded provides true, content = content)

/**
 * The title of a page whose bar has none: it stands under the bar and scrolls away with the rest.
 *
 * @param text The title.
 * @sample io.github.anshuman13.tilework.samples.PageTitleSample
 */
@Composable
public fun PageTitle(text: String, modifier: Modifier = Modifier): Unit = Text(
    text,
    modifier.fillMaxWidth().semantics { heading() }.padding(horizontal = edgePad, vertical = Tokens.sp4),
    style = Type.pageTitle,
    color = palette.fg
)

/**
 * A line of help under what it is about, or what went wrong there.
 *
 * @param text The line; nothing shows while it is empty.
 * @param error Shows it in the colour of a failure and lets TalkBack read it when it comes.
 * @sample io.github.anshuman13.tilework.samples.HintLineSample
 */
@Composable
public fun HintLine(text: String, modifier: Modifier = Modifier, error: Boolean = false) {
    if (text.isEmpty()) return
    val spoken = if (error) Modifier.semantics { liveRegion = LiveRegionMode.Polite } else Modifier
    Text(
        text,
        modifier.fillMaxWidth().then(spoken).padding(horizontal = edgePad, vertical = Tokens.sp4),
        style = Type.subheadline,
        color = if (error) palette.err else palette.fgMuted
    )
}
