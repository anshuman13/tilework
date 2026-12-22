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
    public val menu: String = "Menu",
    public val selected: String = "Selected",
    /** `%s` is how many there are. */
    public val showAllCount: String = "Show all %s",
    public val needsYou: String = "Needs you",
    public val needsAttention: String = "Needs attention",
    public val notStarted: String = "Not started",
    public val pending: String = "Pending",
    public val running: String = "Running",
    public val done: String = "Done",
    public val failed: String = "Failed",
    public val unread: String = "Unread",
    public val ok: String = "OK",
    public val choose: String = "Choose",
    public val search: String = "Search",
    public val noMatches: String = "Nothing found",
    /** `%s` is how many are chosen. */
    public val chosenCount: String = "%s chosen",
    public val increase: String = "Increase",
    public val decrease: String = "Decrease",
    public val tryAgain: String = "Try again",
    public val loadMore: String = "Load more",
    /** `%1` is the page that shows and `%2` how many there are. */
    public val pageOf: String = "%1 of %2",
)

internal val LocalStrings = staticCompositionLocalOf { Strings() }
