package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TextTone
import io.github.anshuman13.tilework.Tokens

const val OPENER = "opener"
const val HOLDER = "holder"

/** The samples of one component; [parts] are the other components they show. */
class Page(val name: String, vararg val parts: String, val content: @Composable ColumnScope.() -> Unit) {
    val covers get() = listOf(name) + parts
}

/** The pages in one picture of `pictures/`; [over] is for pages that open something over the page. */
class PictureGroup(val name: String, val pages: List<Page>, val over: Boolean = false)

val PICTURE_GROUPS = listOf(
    PictureGroup("Controls", controlPages),
    PictureGroup("Fields", fieldPages),
    PictureGroup("Navigation", navigationPages),
    PictureGroup("Lists", listPages),
    PictureGroup("Marks", markPages),
    PictureGroup("Notices", noticePages),
    PictureGroup("Data", dataPages),
    PictureGroup("Charts", chartPages),
    PictureGroup("Text and theme", textPages),
    PictureGroup("Over the page", overPages, over = true),
)

private val PAGES = PICTURE_GROUPS.flatMap { it.pages }.associateBy { it.name }

/** One line of the home page, with the title of its page in `docs/components`; it opens [pages] under each other. */
class Component(val title: String, vararg pages: String) {
    val pages = pages.map { PAGES.getValue(it) }

    fun matches(query: String) = (this.pages.flatMap { it.covers } + title).any { it.contains(query.trim(), true) }
}

class ComponentGroup(val name: String, vararg val components: Component)

/** The groups of `docs/components`, in the order of its `index.json`. */
val GROUPS = listOf(
    ComponentGroup(
        "Actions",
        Component("Button", "Button"),
        Component("Icon button", "IconBtn"),
        Component("Floating button", "Fab"),
        Component("Link", "Link"),
    ),
    ComponentGroup(
        "Input",
        Component("Text field", "TextField"),
        Component("Text area", "FieldLabel"),
        Component("Inline field", "InlineField"),
        Component("Number field", "NumberField"),
        Component("Search field", "SearchField"),
        Component("One-time code", "CodeField"),
        Component("Checkbox", "Checkbox"),
        Component("Radio group", "RadioGroup", "ChoiceRow"),
        Component("Switch", "Switch"),
        Component("Segmented control", "SegmentedControl"),
        Component("Chip", "Chip"),
        Component("Select", "Select"),
        Component("Combobox", "Combobox"),
        Component("Slider", "Slider", "RangeSlider"),
        Component("Date field", "DateField", "DateRangeField", "DateDialog", "DateRangeDialog"),
        Component("Time field", "TimeField", "TimeDialog"),
    ),
    ComponentGroup(
        "Navigation",
        Component("Page header", "PageHeader", "CloseHeader"),
        Component("Navigation bar", "NavBar"),
        Component("Navigation rail", "NavRail"),
        Component("Side drawer", "SideDrawer"),
        Component("Tabs", "Tabs"),
        Component("Breadcrumbs", "Breadcrumbs"),
    ),
    ComponentGroup(
        "Content",
        Component("List row", "ListRow", "SettingsRow", "Chevron"),
        Component("Swipe row", "SwipeRow"),
        Component("Pull to refresh", "PullToRefresh"),
        Component("Load more", "ShowAll"),
        Component("Tree", "Tree"),
        Component("Avatar", "Avatar"),
        Component("Stat tile", "StatTile"),
        Component("Key-value list", "KeyValueList"),
        Component("Table", "Table"),
        Component(
            "Charts",
            "LineChart",
            "BarChart",
            "PairBars",
            "CurveChart",
            "ShareBar",
            "Sparkline",
            "Treemap",
            "LevelLine",
            "ChartTooltip",
            "ChartEmpty",
        ),
        Component("Meter", "Meter"),
        Component("Timeline", "TimelineRow", "RailRow"),
        Component("Text", "Text", "Heading", "OneLine", "ContentColor"),
        Component("Markdown", "Markdown"),
        Component("Code block", "CodeBlock"),
        Component("Icon", "TileworkIcon"),
        Component("Carousel", "Carousel"),
    ),
    ComponentGroup(
        "Feedback",
        Component("Toast", "Toast", "ToastCard"),
        Component("Banner", "Banner"),
        Component("Empty state", "EmptyState"),
        Component("Error state", "ErrorState"),
        Component("Spinner", "Spinner", "Loading"),
        Component("Skeleton", "Skeleton"),
        Component("Progress", "Progress", "PercentRing"),
        Component("Steps", "Steps"),
        Component("Badge", "Badge"),
        Component("Tag", "Tag"),
        Component("Status dot", "StatusDot", "StateIcon", "WorkArc"),
    ),
    ComponentGroup(
        "Overlays",
        Component("Dialog", "Dialog"),
        Component("Confirm dialog", "ConfirmDialog"),
        Component("Text dialog", "TextDialog"),
        Component("Sheet", "Sheet"),
        Component("Page sheet", "PageSheet"),
        Component("Form sheet", "FormSheet"),
        Component("Menu", "Menu", "MoreButton"),
        Component("Popover", "Popover"),
        Component("Tooltip", "Tooltip"),
    ),
    ComponentGroup(
        "Layout",
        Component("Theme", "TileworkTheme"),
        Component("App scaffold", "AppScaffold"),
        Component("Section", "SectionHeader"),
        Component("Card", "Panel", "Group"),
        Component("Divider", "Divider"),
        Component("Accordion", "Accordion"),
    ),
)

/** The name of the one sample to draw, for a picture in the docs; null draws the whole page. */
@Suppress("CompositionLocalAllowlist")
val LocalPictured = staticCompositionLocalOf<String?> { null }

@Composable
fun <T> held(value: T): MutableState<T> = remember { mutableStateOf(value) }

@Composable
fun PageBody(pages: List<Page>, modifier: Modifier = Modifier) = Column(
    modifier.fillMaxWidth().padding(vertical = Tokens.sp4),
    verticalArrangement = Arrangement.spacedBy(Tokens.sp12)
) { pages.forEach { it.content(this) } }

/** States of a component under a name, [gap] apart; [wide] is for rows that bring their own side padding. */
@Composable
fun Sample(
    name: String,
    wide: Boolean = false,
    gap: Dp = if (wide) 0.dp else Tokens.sp4,
    content: @Composable ColumnScope.() -> Unit
) {
    val pictured = LocalPictured.current
    if (pictured != null && pictured != name) return
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(Tokens.sp3)) {
        if (pictured == null) {
            Text(name, Modifier.padding(horizontal = Tokens.listPad), TextRole.Caption, TextTone.Muted)
        }
        Column(
            Modifier.fillMaxWidth().padding(horizontal = if (wide) 0.dp else Tokens.listPad),
            verticalArrangement = Arrangement.spacedBy(gap),
            content = content
        )
    }
}

/** Fields under each other, as far apart as in a form, so a hint does not touch the next label. */
@Composable
fun Fields(name: String, content: @Composable ColumnScope.() -> Unit) =
    Sample(name, gap = Tokens.sp8, content = content)

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Side(align: Alignment.Vertical = Alignment.CenterVertically, content: @Composable () -> Unit) = FlowRow(
    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
    verticalArrangement = Arrangement.spacedBy(Tokens.sp4),
    itemVerticalAlignment = align
) { content() }

/**
 * A button that opens something over the page; the pictures tap every one of them. What covers the page ([modal]) is
 * open at once in a picture of the docs, without the button.
 */
@Composable
fun Opener(name: String, modal: Boolean = true, over: @Composable (close: () -> Unit) -> Unit) {
    val pictured = LocalPictured.current
    if (pictured != null && pictured != name) return
    val alone = pictured != null && modal
    val open = held(alone)
    Box(Modifier.padding(horizontal = Tokens.listPad)) {
        if (!alone) Button(name, { open.value = true }, Modifier.testTag(OPENER))
        if (open.value) over { open.value = false }
    }
}
