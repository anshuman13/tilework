package io.github.anshuman13.tilework

import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextOverflow

// How much around the found line comes into view with it, in pixels.
private const val FOUND_ROOM = 200f

/** What a search found, for [FoundText], [Markdown] and [CodeBlock] to mark. */
@Immutable
public data class Found(
    /** What people searched for. */
    public val query: String,
    /** Marks only the first word of [query], for stepping from hit to hit. Without it the whole line stands out. */
    public val word: Boolean = false
) {
    internal fun within(text: String): IntRange? = if (word) foundWord(text, query) else foundLine(text, query)
}

internal fun foundWord(text: String, query: String): IntRange? {
    val word = query.trim().split(Regex("\\s+")).first()
    val at = if (word.isEmpty()) -1 else text.indexOf(word, ignoreCase = true)
    return if (at < 0) null else at until at + word.length
}

// The line with the word, without the space around it.
internal fun foundLine(text: String, query: String): IntRange? {
    val word = foundWord(text, query) ?: return null
    val start = text.lastIndexOf('\n', word.first) + 1
    val end = text.indexOf('\n', word.last + 1).takeIf { it >= 0 } ?: text.length
    val line = text.substring(start, end)
    val from = start + line.length - line.trimStart().length
    return from until from + line.trim().length
}

// The first paragraph, heading, code or table with the word: only that one marks it.
internal fun foundBlock(blocks: List<MdBlock>, query: String): MdBlock? = blocks.firstNotNullOfOrNull { b ->
    val here = { text: String -> b.takeIf { foundWord(text, query) != null } }
    when (b) {
        is MdBlock.Para -> here(plainText(b.inlines))
        is MdBlock.Heading -> here(plainText(b.inlines))
        is MdBlock.Code -> here(b.text)
        is MdBlock.Table -> here((listOf(b.header) + b.rows).flatten().joinToString("\n") { plainText(it) })
        is MdBlock.Quote -> foundBlock(b.blocks, query)
        is MdBlock.Items -> b.items.firstNotNullOfOrNull { foundBlock(it, query) }
        MdBlock.Rule -> null
    }
}

// What was found in this Markdown, and the block that has it.
internal class FoundHere(val found: Found, val block: MdBlock?)

internal val LocalFoundHere = compositionLocalOf<FoundHere?> { null }

@Composable
internal fun foundIn(block: MdBlock): Found? = LocalFoundHere.current?.takeIf { it.block === block }?.found

/**
 * A text in which what a search found stands out and scrolls into view.
 *
 * @param text The text.
 * @param found What to mark; null or words that are not in the text mark nothing.
 * @param style The text style, with its colour.
 * @param maxLines Cuts the text after this many lines.
 * @param overflow What shows where the text is cut.
 * @param softWrap Whether long lines go on below.
 * @param onTextLayout Gets how the text was laid out.
 * @sample io.github.anshuman13.tilework.samples.FoundTextSample
 */
@Composable
public fun FoundText(
    text: AnnotatedString,
    found: Found?,
    modifier: Modifier = Modifier,
    style: TextStyle = Type.body,
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow = TextOverflow.Clip,
    softWrap: Boolean = true,
    onTextLayout: (TextLayoutResult) -> Unit = {}
) {
    val part = remember(text.text, found) { found?.within(text.text) }
    val mark = palette.accentSoft
    val shown = remember(text, part, mark) {
        if (part == null) {
            text
        } else {
            buildAnnotatedString {
                append(text)
                addStyle(SpanStyle(background = mark), part.first, part.last + 1)
            }
        }
    }
    val into = remember { BringIntoViewRequester() }
    var laid by remember { mutableStateOf<TextLayoutResult?>(null) }
    LaunchedEffect(part, laid?.lineCount) {
        val at = part?.first ?: return@LaunchedEffect
        val box = laid?.takeIf { at < it.layoutInput.text.length }?.getBoundingBox(at) ?: return@LaunchedEffect
        into.bringIntoView(box.inflate(FOUND_ROOM))
    }
    Text(
        shown,
        modifier.bringIntoViewRequester(into),
        style = style,
        color = style.color,
        maxLines = maxLines,
        overflow = overflow,
        softWrap = softWrap,
        onTextLayout = {
            laid = it
            onTextLayout(it)
        }
    )
}
