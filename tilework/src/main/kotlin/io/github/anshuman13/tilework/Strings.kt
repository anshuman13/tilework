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
    public val loading: String = "Loading",
    public val showAll: String = "Show all",
    public val fold: String = "Fold",
    public val code: String = "Code",
    public val copyCode: String = "Copy code",
    /** `%s` is the name of what was copied. */
    public val copied: String = "%s copied",
    public val nothingToShow: String = "Nothing to show",
    public val noValuesInRange: String = "No values in this range",
    public val noValuesYet: String = "No values yet",
    public val heatLegend: String = "Day change colours: -2% to +2%",
    public val listening: String = "Listening",
)

internal val LocalStrings = staticCompositionLocalOf { Strings() }
