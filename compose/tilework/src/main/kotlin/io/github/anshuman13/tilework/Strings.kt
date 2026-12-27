package io.github.anshuman13.tilework

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf

/** The words the components show or read out by themselves; pass your own to [TileworkTheme] for another language. */
@Immutable
public data class Strings(
    /** The button that leaves a dialog without a change. */
    public val cancel: String = "Cancel",
    /** Read out for the button that closes a sheet. */
    public val close: String = "Close",
    /** Read out for the back arrow. */
    public val back: String = "Back",
    /** Read out for [MoreButton]. */
    public val more: String = "More",
    /** Empties a field; read out in [SearchField], shown in the dialog of a [DateField]. */
    public val clear: String = "Clear",
    /** Read out for the button that takes a message away. */
    public val dismiss: String = "Dismiss",
    /** Read out for the handle of a sheet. */
    public val dragHandle: String = "Drag handle",
    /** The question when a changed form is closed. */
    public val discardTitle: String = "Discard changes?",
    /** The line under [discardTitle]. */
    public val discardDetail: String = "What you changed here is not saved.",
    /** The button that closes the form without saving. */
    public val discard: String = "Discard",
    /** Stands in place of something that is loading. */
    public val loading: String = "Loading",
    /** Read out for a cut text that opens on tap. */
    public val showAll: String = "Show all",
    /** Read out for an open text that folds on tap. */
    public val fold: String = "Fold",
    /** The name of copied code in the message [copied]. */
    public val code: String = "Code",
    /** Read out for the copy button of a code block. */
    public val copyCode: String = "Copy code",
    /** `%s` is the name of what was copied. */
    public val copied: String = "%s copied",
    /** Stands in place of an empty chart. */
    public val nothingToShow: String = "Nothing to show",
    /** Stands in place of a chart without values in its range. */
    public val noValuesInRange: String = "No values in this range",
    /** Stands in place of a chart that has no values yet. */
    public val noValuesYet: String = "No values yet",
    /** Read out for [HeatLegend]. */
    public val heatLegend: String = "Day change colours: -2% to +2%",
    /** Read out for [LevelLine]. */
    public val listening: String = "Listening",
    /** Read out for the button that opens the side list. */
    public val menu: String = "Menu",
    /** Read out for the check mark of a chosen row. */
    public val selected: String = "Selected",
    /** `%s` is how many there are. */
    public val showAllCount: String = "Show all %s",
    /** `%s` is how many more there are. */
    public val showMoreCount: String = "Show %s more",
    /** Read out for the filter button of a [SearchField]. */
    public val filter: String = "Filter",
    /** The title of a [FilterSheet]. */
    public val filters: String = "Filters",
    /** The button that takes all filters away. */
    public val clearAll: String = "Clear all",
    /** Read out for the button of a [PropPanel]. */
    public val addProperty: String = "Add a property",
    /** Read out for the button of an [ActionBar] that ends the choosing. */
    public val chooseNone: String = "Choose none",
    /** Read out for the button of a [FloatingBar] that shows the other pages. */
    public val morePages: String = "More pages",
    /** The word for [RowState.Needs]. */
    public val needsYou: String = "Needs you",
    /** Read out for a dot that warns. */
    public val needsAttention: String = "Needs attention",
    /** Read out for a dot of something that has not started. */
    public val notStarted: String = "Not started",
    /** Read out for a dot of something that waits. */
    public val pending: String = "Pending",
    /** The word for work that goes on. */
    public val running: String = "Running",
    /** The word for work that is finished. */
    public val done: String = "Done",
    /** Read out for the step of [Steps] that people are at. */
    public val current: String = "Current",
    /** Read out for the number of a step; `%1` is the step and `%2` how many there are. */
    public val stepOf: String = "Step %1 of %2",
    /** The word for work that failed. */
    public val failed: String = "Failed",
    /** Read out for a dot on something new. */
    public val unread: String = "Unread",
    /** The button that takes over what was picked. */
    public val ok: String = "OK",
    /** Stands in a field where nothing is picked yet. */
    public val choose: String = "Choose",
    /** Stands in the search field of a long list. */
    public val search: String = "Search",
    /** Stands in a list when a search finds nothing. */
    public val noMatches: String = "Nothing found",
    /** `%s` is how many are chosen. */
    public val chosenCount: String = "%s chosen",
    /** Read out for the button that raises a number. */
    public val increase: String = "Increase",
    /** Read out for the button that lowers a number. */
    public val decrease: String = "Decrease",
    /** The button after something failed to load. */
    public val tryAgain: String = "Try again",
    /** The button at the end of a list with more rows. */
    public val loadMore: String = "Load more",
    /** Shows the message of the system in an [ErrorState]. */
    public val showDetails: String = "Show details",
    /** Hides that message again. */
    public val hideDetails: String = "Hide details",
    /** `%1` is the page that shows and `%2` how many there are. */
    public val pageOf: String = "%1 of %2",
)

internal val LocalStrings = staticCompositionLocalOf { Strings() }
