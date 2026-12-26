package io.github.anshuman13.tilework

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.platform.ClipboardManager
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.AnnotatedString

/** Provide this once near the top of the app to show a short message, such as "Code copied", in your snackbar. */
public val LocalNotice: ProvidableCompositionLocal<((String) -> Unit)?> = staticCompositionLocalOf { null }

/** Puts text on the clipboard and says so through [LocalNotice], with an optional hint after it. */
public class CopyText internal constructor(
    private val clip: ClipboardManager,
    private val copied: String,
    private val notice: ((String) -> Unit)?
) {
    /** Copies [text]; [what] is its name in the message and [hint] a second part of it. */
    public operator fun invoke(text: String, what: String, hint: String = "") {
        clip.setText(AnnotatedString(text))
        val done = copied.replace("%s", what)
        notice?.invoke(if (hint.isEmpty()) done else "$done. $hint")
    }
}

/** The way to copy text from a button of your own; [quiet] says nothing, for a page that shows it in its own place. */
@Composable
public fun rememberCopyText(quiet: Boolean = false): CopyText {
    val clip = LocalClipboardManager.current
    val copied = LocalStrings.current.copied
    val notice = LocalNotice.current.takeIf { !quiet }
    return remember(clip, copied, notice) { CopyText(clip, copied, notice) }
}

/**
 * The way to read the text on the clipboard; null when there is none. Call it only after a tap, because Android tells
 * people each time.
 */
@Composable
public fun rememberPasteText(): () -> String? {
    val clip = LocalClipboardManager.current
    return remember(clip) { { clip.getText()?.text?.trim()?.ifEmpty { null } } }
}
