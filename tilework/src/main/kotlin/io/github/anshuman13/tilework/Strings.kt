package io.github.anshuman13.tilework

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf

/** The words the components show or read out by themselves; pass your own to [TileworkTheme] for another language. */
@Immutable
public data class Strings(
    public val cancel: String = "Cancel",
    public val close: String = "Close",
    public val back: String = "Back",
    public val more: String = "More",
    public val clear: String = "Clear",
    public val dismiss: String = "Dismiss",
    public val dragHandle: String = "Drag handle",
    public val discardTitle: String = "Discard changes?",
    public val discardDetail: String = "What you changed here is not saved.",
    public val discard: String = "Discard",
)

internal val LocalStrings = staticCompositionLocalOf { Strings() }
