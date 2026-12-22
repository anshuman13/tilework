package io.github.anshuman13.tilework

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupProperties

// How much taller a line of code is than its text.
private const val CODE_LEADING = 6

/** The style of code and other text in fixed columns; its size follows [TextOptions.codeSize]. */
public val Mono: TextStyle
    @Composable get() = LocalTextOptions.current.codeSize.let {
        TextStyle(fontFamily = MonoFont, fontSize = it, lineHeight = (it.value + CODE_LEADING).sp)
    }

// True inside a sheet that already pads its content, so a row in it adds no side margin of its own.
internal val LocalSheetPadded = staticCompositionLocalOf { false }

// True at the end of a list row. There a 48dp icon box reaches 8dp into the row's 16dp end margin, so every trailing
// glyph sits on one line.
internal val LocalRowEnd = staticCompositionLocalOf { false }

@Composable
internal fun rowEndShift(): Modifier = if (LocalRowEnd.current) Modifier.offset(x = Tokens.sp4) else Modifier

private fun CharSequence.toAnnotated() = this as? AnnotatedString ?: AnnotatedString(toString())

/**
 * Text that must stay on one line, such as a tab, a chip or a chart label. A cut text opens to wrap on tap and folds on
 * a second tap. In a clickable row ([inRow]) the row keeps its tap and a long press shows the full text in a popup; set
 * [popup] to false where the long press opens a menu. [lines] is how many show before the text is cut.
 */
@Composable
public fun OneLine(
    text: CharSequence,
    modifier: Modifier = Modifier,
    style: TextStyle = Type.body,
    color: Color = av.fg,
    deco: TextDecoration? = null,
    inRow: Boolean = false,
    popup: Boolean = inRow,
    lines: Int = 1,
    align: TextAlign? = null,
) {
    val full = text.toAnnotated()
    var cut by remember(full) { mutableStateOf(false) }
    var open by remember(full) { mutableStateOf(false) }
    var shown by remember(full) { mutableStateOf(false) }
    val label = LocalStrings.current.let { if (open) it.fold else it.showAll }
    val act = when {
        inRow && popup && cut -> Modifier.pointerInput(full) { onLongPressOnly { shown = true } }
        !inRow && (cut || open) -> Modifier.clickable(onClickLabel = label) { open = !open }
        else -> Modifier
    }
    Box(modifier) {
        Text(
            full,
            act,
            style = style,
            color = color,
            maxLines = if (open) Int.MAX_VALUE else lines,
            overflow = TextOverflow.Ellipsis,
            textDecoration = deco,
            onTextLayout = { r -> if (!open) cut = r.hasVisualOverflow || r.isLineEllipsized(r.lineCount - 1) },
            textAlign = align,
        )
        if (shown) FullTextPopup(full, style) { shown = false }
    }
}

@Composable
private fun FullTextPopup(text: AnnotatedString, style: TextStyle, onDismiss: () -> Unit) =
    Popup(onDismissRequest = onDismiss, properties = PopupProperties(focusable = true)) {
        Text(
            text,
            Modifier.widthIn(max = Tokens.sidebarW).background(av.raised, RoundedCornerShape(Tokens.radiusSm))
                .border(Tokens.hairline, av.border, RoundedCornerShape(Tokens.radiusSm)).padding(Tokens.sp8),
            style = style,
            color = av.fg,
        )
    }

// Sees a long-press without taking a short tap from the row underneath; after a long-press it takes the rest of
// the gesture, so the row does not also count it as a tap.
private suspend fun PointerInputScope.onLongPressOnly(onLong: () -> Unit) = awaitEachGesture {
    awaitFirstDown(requireUnconsumed = false)
    val up = withTimeoutOrNull(viewConfiguration.longPressTimeoutMillis) { waitForUpOrCancellation() }
    if (up != null) return@awaitEachGesture
    onLong()
    do {
        val e = awaitPointerEvent()
        e.changes.forEach { it.consume() }
    } while (e.changes.any { it.pressed })
}
