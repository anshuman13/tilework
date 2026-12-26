package io.github.anshuman13.tilework

import android.util.LruCache
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.LinkInteractionListener
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withLink
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext

private const val PARSED_CACHE_SIZE = 64

private const val STREAM_MS = 100L
private val parsed = LruCache<String, List<MdBlock>>(PARSED_CACHE_SIZE)

// What the app does with links and code blocks, handed down to nested blocks.
@Immutable
private class MdHooks(
    val onLink: ((String) -> Unit)?,
    val codeIsLink: (String) -> Boolean,
    val codeBlock: (@Composable (text: String, lang: String, closed: Boolean, found: Found?) -> Unit)?
)

private val LocalMdHooks = staticCompositionLocalOf { MdHooks(null, { false }, null) }

@Composable
private fun inlineText(inlines: List<Inline>): AnnotatedString {
    val c = palette
    val hooks = LocalMdHooks.current
    return remember(inlines, c, hooks) {
        val code = SpanStyle(fontFamily = MonoFont, fontSize = Tokens.fsSubheadline, background = c.hover)
        annotate(inlines, code, TextLinkStyles(SpanStyle(color = c.link)), hooks.onLink, hooks.codeIsLink)
    }
}

internal fun annotate(
    inlines: List<Inline>,
    code: SpanStyle,
    link: TextLinkStyles,
    onLink: ((String) -> Unit)?,
    codeIsLink: (String) -> Boolean
): AnnotatedString = buildAnnotatedString {
    fun handled(target: String) = onLink?.let { LinkAnnotation.Clickable(target, link) { _ -> it(target) } }

    // Without a handler a web link opens in the browser and any other target is plain text.
    fun linkTo(url: String): LinkAnnotation? = if (opensInBrowser(url)) {
        LinkAnnotation.Url(url, link, onLink?.let { LinkInteractionListener { _ -> it(url) } })
    } else {
        handled(decodedTarget(url))
    }

    fun walk(list: List<Inline>) {
        for (i in list) when (i) {
            is Inline.Text -> append(i.text)
            is Inline.Code -> (if (codeIsLink(i.text)) handled(i.text) else null)?.let {
                withLink(it) { withStyle(code) { append(i.text) } }
            } ?: withStyle(code) { append(i.text) }
            is Inline.Strong -> withStyle(SpanStyle(fontWeight = FontWeight.Bold)) { walk(i.children) }
            is Inline.Emph -> withStyle(SpanStyle(fontStyle = FontStyle.Italic)) { walk(i.children) }
            is Inline.Strike -> withStyle(
                SpanStyle(textDecoration = TextDecoration.LineThrough)
            ) { walk(i.children) }
            is Inline.Link -> linkTo(i.url)?.let { withLink(it) { walk(i.children) } } ?: walk(i.children)
            Inline.Break -> append('\n')
        }
    }
    walk(inlines)
}

/**
 * Shows Markdown text: headings, lists, quotes, tables, code and links.
 *
 * [streaming] is for a text that still grows; it is parsed at most ten times a second. [reading] uses the reading style
 * for long texts.
 *
 * [onLink] gets every tapped link, also one to a file path. Without it, web links open in the browser and other links
 * are plain text. [codeIsLink] picks inline code that is a link too.
 *
 * [codeBlock] draws a code block in place of [CodeBlock]; `closed` is false while the end of the block has not arrived.
 *
 * [found] marks what a search found in it and scrolls there. A [codeBlock] of yours gets it when it is in there.
 *
 * @param text The Markdown.
 * @param streaming Whether the text still grows. New words fade in.
 * @param fresh Fades in the first words of a growing text too, for one that comes while people look on.
 * @param reading Uses the larger style for long texts.
 * @param muted Shows it in the muted colour, for a text that matters less.
 * @param onLink Gets every tapped link; without it, web links open in the browser.
 * @param codeIsLink Picks the inline code that is a link too.
 * @param codeBlock Draws a code block in place of [CodeBlock].
 * @param found What a search found in it.
 * @param atOnce Reads the text before it is first drawn, so it has its height at once, as a long list needs. Only for
 * short texts.
 * @sample io.github.anshuman13.tilework.samples.MarkdownSample
 */
@Composable
public fun Markdown(
    text: String,
    modifier: Modifier = Modifier,
    streaming: Boolean = false,
    reading: Boolean = false,
    muted: Boolean = false,
    onLink: ((String) -> Unit)? = null,
    codeIsLink: (String) -> Boolean = { false },
    codeBlock: (@Composable (text: String, lang: String, closed: Boolean, found: Found?) -> Unit)? = null,
    fresh: Boolean = false,
    found: Found? = null,
    atOnce: Boolean = false
) {
    val latest by rememberUpdatedState(text to streaming)
    // Parsed off the main thread; a finished text is parsed once.
    val first = remember { parsed.get(text) ?: if (atOnce) parseMarkdown(text).also { parsed.put(text, it) } else null }
    val blocks by produceState(first) {
        var last = 0L
        snapshotFlow { latest }.collect { (_, live) ->
            if (live) delay(last + STREAM_MS - System.currentTimeMillis())
            val (t, still) = latest
            last = System.currentTimeMillis()
            value = parsed.get(t)
                ?: withContext(Dispatchers.Default) { parseMarkdown(t) }.also { if (!still) parsed.put(t, it) }
        }
    }
    val hooks = remember(onLink, codeIsLink, codeBlock) { MdHooks(onLink, codeIsLink, codeBlock) }
    val fade = streaming && !motionOff()
    blocks?.let {
        val here = remember(it, found) { found?.let { f -> FoundHere(f, foundBlock(it, f.query)) } }
        CompositionLocalProvider(
            LocalMdHooks provides hooks,
            LocalFoundHere provides here,
            LocalStreamFade provides fade,
            LocalFreshBlock provides fresh
        ) { MdBlocks(it, modifier, reading, muted) }
    }
}

@Composable
private fun MdBlocks(
    blocks: List<MdBlock>,
    modifier: Modifier = Modifier,
    reading: Boolean = false,
    muted: Boolean = false,
    inItem: Boolean = false
) {
    val freshAll = LocalFreshBlock.current
    val seen = remember { blocks.size }
    Column(modifier) {
        blocks.forEachIndexed { i, b ->
            // A heading keeps a wider gap above it and a narrow one below.
            val top = when { i == 0 -> 0.dp
                b is MdBlock.Heading -> Tokens.mdHeadGap
                blocks[i - 1] is MdBlock.Heading -> Tokens.sp4
                inItem && b is MdBlock.Items -> Tokens.mdItemGap
                else -> Tokens.mdGap }
            Box(Modifier.padding(top = top)) {
                CompositionLocalProvider(LocalFreshBlock provides (freshAll || i >= seen)) {
                    MdBlockView(b, reading, muted)
                }
            }
        }
    }
}

@Composable
private fun MdBlockView(b: MdBlock, reading: Boolean, muted: Boolean) {
    val color = when {
        muted -> palette.fgMuted
        else -> palette.fg
    }
    val body = (if (reading) Type.reading else Type.body).copy(color = color)
    when (b) {
        is MdBlock.Para -> FoundText(fadedText(inlineText(b.inlines), color), foundIn(b), style = body)
        is MdBlock.Heading -> FoundText(
            fadedText(inlineText(b.inlines), color),
            foundIn(b),
            Modifier.semantics { heading() },
            style = if (reading) {
                body.copy(
                    fontWeight = FontWeight.Bold,
                    fontSize = if (b.level <= 1) body.fontSize * 1.25f else body.fontSize
                )
            } else {
                (
                    if (b.level <= 1) {
                        Type.headline.copy(
                            fontSize = Tokens.fsXl
                        )
                    } else {
                        Type.headline
                    }
                    ).copy(color = body.color)
            },
        )
        is MdBlock.Code ->
            LocalMdHooks.current.codeBlock?.invoke(b.text, b.lang, b.closed, foundIn(b))
                ?: CodeBlock(b.text, lang = b.lang, found = foundIn(b))
        is MdBlock.Quote -> Row(Modifier.height(IntrinsicSize.Min)) {
            Box(Modifier.width(Tokens.bar).fillMaxHeight().background(palette.borderStrong))
            MdBlocks(b.blocks, Modifier.padding(start = Tokens.sp6), reading, muted = true)
        }
        is MdBlock.Items -> MdItems(b, body, reading, muted)
        MdBlock.Rule -> HorizontalDivider(color = palette.border, thickness = Tokens.hairline)
        is MdBlock.Table -> TableView(b)
    }
}

@Composable
private fun MdItems(b: MdBlock.Items, body: TextStyle, reading: Boolean, muted: Boolean) {
    fun mark(n: Int) = if (b.ordered) "${b.start + n}." else "•"
    // The last number is the widest, and all texts start after it.
    val measurer = rememberTextMeasurer()
    val widest = measurer.measure(mark(b.items.lastIndex), body).size.width
    val wide = with(LocalDensity.current) { maxOf(Tokens.leadWidth, widest.toDp() + Tokens.sp2 + Tokens.sp1) }
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.mdItemGap)) {
        b.items.forEachIndexed { n, item ->
            Row {
                Text(mark(n), Modifier.width(wide).padding(start = Tokens.sp2), style = body, color = palette.fgMuted)
                MdBlocks(item, Modifier.weight(1f), reading, muted, inItem = true)
            }
        }
    }
}

/**
 * Code in a box with its language and a copy button. [colored] is the same text with syntax colours; [actions] come
 * before the copy button.
 *
 * @param text The code.
 * @param lang The language, as written above the code.
 * @param colored The same text with syntax colours.
 * @param found What a search found in the code.
 * @param actions Icon buttons before the copy button.
 * @sample io.github.anshuman13.tilework.samples.CodeBlockSample
 */
@Composable
public fun CodeBlock(
    text: String,
    modifier: Modifier = Modifier,
    lang: String = "",
    colored: AnnotatedString? = null,
    found: Found? = null,
    actions: @Composable RowScope.() -> Unit = {}
) {
    val copyText = rememberCopyText()
    val words = LocalStrings.current
    val wrap = LocalTextOptions.current.codeWrap
    val shape = RoundedCornerShape(Tokens.radiusLg)
    val scroll = rememberScrollState()
    Column(modifier.fillMaxWidth().clip(shape).border(BorderStroke(Tokens.hairline, palette.border), shape)) {
        val code = @Composable { place: Modifier, top: Dp ->
            // Code reads from the left in every language.
            CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
                FoundText(
                    colored ?: AnnotatedString(text),
                    found,
                    style = Mono.copy(color = palette.fg),
                    softWrap = wrap,
                    modifier = place.then(if (wrap) Modifier else Modifier.edgeFade(scroll).horizontalScroll(scroll))
                        .padding(start = Tokens.sp6, top = top, end = Tokens.sp6, bottom = Tokens.sp6),
                )
            }
        }
        // Without a language the buttons stand beside the code, so there is no empty line above it.
        Row(
            Modifier.fillMaxWidth().padding(end = Tokens.sp2),
            verticalAlignment = if (lang.isEmpty()) Alignment.Top else Alignment.CenterVertically
        ) {
            if (lang.isEmpty()) {
                code(Modifier.weight(1f), Tokens.sp6 + Tokens.sp1)
            } else {
                Text(
                    lang,
                    Modifier.weight(1f).padding(start = Tokens.sp6),
                    style = Type.caption,
                    color = palette.fgMuted
                )
            }
            actions()
            IconBtn("copy", words.copyCode, { copyText(text, words.code) }, iconSize = Tokens.icon)
        }
        if (lang.isNotEmpty()) code(Modifier.fillMaxWidth(), 0.dp)
    }
}

/** Fades the last line of something that is cut at its bottom, so it reads as continuing. */
public fun Modifier.bottomFade(): Modifier =
    graphicsLayer(compositingStrategy = CompositingStrategy.Offscreen).drawWithContent {
        drawContent()
        val h = Tokens.sp12.toPx()
        val y = size.height - h
        drawRect(
            Brush.verticalGradient(listOf(Color.Black, Color.Transparent), startY = y, endY = size.height),
            topLeft = Offset(0f, y),
            size = Size(size.width, h),
            blendMode = BlendMode.DstIn
        )
    }

/** Fades the side a sideways scroller can still move toward; put it before `horizontalScroll` with the same [state]. */
public fun Modifier.edgeFade(state: ScrollState): Modifier =
    graphicsLayer(compositingStrategy = CompositingStrategy.Offscreen).drawWithContent {
        drawContent()
        val w = Tokens.sp12.toPx()
        // The value counts from the side where reading starts.
        val ltr = layoutDirection == LayoutDirection.Ltr
        val before = state.value > 0
        val after = state.value < state.maxValue
        if (if (ltr) before else after) {
            drawRect(
                Brush.horizontalGradient(listOf(Color.Transparent, Color.Black), endX = w),
                size = Size(w, size.height),
                blendMode = BlendMode.DstIn
            )
        }
        if (if (ltr) after else before) {
            val x = size.width - w
            drawRect(
                Brush.horizontalGradient(listOf(Color.Black, Color.Transparent), startX = x, endX = size.width),
                topLeft = Offset(x, 0f),
                size = Size(w, size.height),
                blendMode = BlendMode.DstIn
            )
        }
    }

@Composable
private fun TableView(t: MdBlock.Table) {
    val found = foundIn(t)
    val cols = maxOf(t.header.size, t.rows.maxOfOrNull { it.size } ?: 0)
    Column(Modifier.horizontalScroll(rememberScrollState())) {
        val rows = (if (t.header.isEmpty()) emptyList() else listOf(t.header)) + t.rows
        rows.forEachIndexed { r, row ->
            Row {
                for (c in 0 until cols) {
                    val head = r == 0 && t.header.isNotEmpty()
                    val style = Type.subheadline.copy(color = palette.fg)
                    FoundText(
                        inlineText(row.getOrElse(c) { emptyList() }),
                        found,
                        style = if (head) style.copy(fontWeight = FontWeight.SemiBold) else style,
                        modifier = Modifier.width(
                            Tokens.tableCell
                        ).padding(top = Tokens.sp4, bottom = Tokens.sp4, end = Tokens.sp6),
                    )
                }
            }
            if (r < rows.lastIndex) {
                HorizontalDivider(
                    Modifier.width(Tokens.tableCell * cols),
                    color = palette.border,
                    thickness = Tokens.hairline
                )
            }
        }
    }
}
