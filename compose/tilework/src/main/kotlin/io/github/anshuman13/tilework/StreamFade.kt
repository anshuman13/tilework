package io.github.anshuman13.tilework

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString

private const val NANOS_PER_MS = 1_000_000

internal data class Tail(val start: Int, val at: Long)
internal data class FadeRange(val start: Int, val end: Int, val alpha: Float)

internal fun nextTails(tails: List<Tail>, prevLen: Int?, len: Int, now: Long): List<Tail> {
    if (prevLen == null) return emptyList()
    val live = tails.filter { now - it.at < Tokens.motionDuration && it.start < len }
    return if (len > prevLen) live + Tail(prevLen, now) else live
}

internal fun fadeRanges(tails: List<Tail>, len: Int, now: Long): List<FadeRange> =
    tails.mapIndexedNotNull { i, t ->
        val end = minOf(tails.getOrNull(i + 1)?.start ?: len, len)
        val p = ((now - t.at).toFloat() / Tokens.motionDuration).coerceIn(0f, 1f)
        if (end > t.start && p < 1f) FadeRange(t.start, end, Tokens.motionEaseIn.transform(p)) else null
    }

// True inside a text that grows, when motion is on; set by Markdown.
internal val LocalStreamFade = staticCompositionLocalOf { false }

// True for a block that came after its text was on screen: its first words fade too. Set by Markdown.
internal val LocalFreshBlock = staticCompositionLocalOf { false }

private class FadeState {
    var tails = emptyList<Tail>()
    var len: Int? = null
}

private fun nowMs() = System.nanoTime() / NANOS_PER_MS

// Fades in the text added since the last render; returns `text` as it is outside a text that grows.
@Composable
internal fun fadedText(text: AnnotatedString, color: Color): AnnotatedString =
    if (LocalStreamFade.current) fading(text, color) else text

@Composable
private fun fading(text: AnnotatedString, color: Color): AnnotatedString {
    val fresh = LocalFreshBlock.current
    val state = remember { FadeState().also { if (fresh) it.len = 0 } }
    val len = text.length
    val tails = remember(len) {
        state.tails = nextTails(state.tails, state.len, len, nowMs())
        state.len = len
        state.tails
    }
    var now by remember { mutableLongStateOf(nowMs()) }
    LaunchedEffect(tails) {
        while (tails.any { nowMs() - it.at < Tokens.motionDuration }) withFrameNanos { now = nowMs() }
        now = nowMs()
    }
    val ranges = fadeRanges(tails, len, now)
    if (ranges.isEmpty()) return text
    return buildAnnotatedString {
        append(text)
        for (r in ranges) addStyle(SpanStyle(color = color.copy(alpha = color.alpha * r.alpha)), r.start, r.end)
    }
}
