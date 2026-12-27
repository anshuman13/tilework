package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import io.github.anshuman13.tilework.Accordion
import io.github.anshuman13.tilework.AppScaffold
import io.github.anshuman13.tilework.BoardLayout
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonSize
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.Card
import io.github.anshuman13.tilework.CardGrid
import io.github.anshuman13.tilework.CoverCard
import io.github.anshuman13.tilework.DetailLayout
import io.github.anshuman13.tilework.Divider
import io.github.anshuman13.tilework.Group
import io.github.anshuman13.tilework.Hairline
import io.github.anshuman13.tilework.HintLine
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.ListLayout
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.LocalFlatGroups
import io.github.anshuman13.tilework.MenuItem
import io.github.anshuman13.tilework.NavBar
import io.github.anshuman13.tilework.PageHeader
import io.github.anshuman13.tilework.Panel
import io.github.anshuman13.tilework.PropChip
import io.github.anshuman13.tilework.SectionHeader
import io.github.anshuman13.tilework.SettingsLayout
import io.github.anshuman13.tilework.SettingsRow
import io.github.anshuman13.tilework.SnackFloor
import io.github.anshuman13.tilework.SnackState
import io.github.anshuman13.tilework.TabItem
import io.github.anshuman13.tilework.Tabs
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.ThemeMode
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.TileworkTheme
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.VerticalDivider
import io.github.anshuman13.tilework.WithinPadding
import io.github.anshuman13.tilework.color
import io.github.anshuman13.tilework.colors.Themes
import io.github.anshuman13.tilework.colors.TileworkColors
import io.github.anshuman13.tilework.lazyGroup
import io.github.anshuman13.tilework.palette

val layoutPages = listOf(
    Page("Theme", "TileworkTheme") {
        Sample("Its colours") {
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
                COLOUR_ROLES.forEach { (name, color) ->
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Box(
                            Modifier.size(Tokens.size2xl).background(color(palette))
                                .border(Tokens.hairline, palette.borderStrong)
                        )
                        Text(name)
                    }
                }
            }
        }
        Sample("Ready themes") {
            Column {
                Themes.all.forEach { theme ->
                    Row {
                        listOf(ThemeMode.Light, ThemeMode.Dark).forEach { mode ->
                            TileworkTheme(theme, mode) { ThemeRow(theme.name, Modifier.weight(1f)) }
                        }
                    }
                }
            }
        }
        Sample("Both palettes in one page") {
            listOf(ThemeMode.Light, ThemeMode.Dark).forEach { mode ->
                TileworkTheme(mode = mode) {
                    Row(
                        Modifier.fillMaxWidth().background(palette.bg).padding(Tokens.sp6),
                        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text("Garden plan", Modifier.weight(1f))
                        Button("Save", {}, variant = ButtonVariant.Filled)
                    }
                }
            }
        }
    },
    Page("Page layout", "ListLayout", "BoardLayout", "DetailLayout", "SettingsLayout") {
        Sample("List", wide = true) {
            val items = mainPages()
            var view by held("all")
            Box(Modifier.height(TALL_FRAME)) {
                ListLayout(
                    "Notes",
                    actions = { IconBtn("search", "Search", {}) },
                    tools = {
                        Tabs(listOf(TabItem("all", "All"), TabItem("mine", "Mine")), view, { view = it }, pills = true)
                    },
                    bottomBar = { NavBar(items) }
                ) {
                    item { SectionHeader("Today") }
                    item { ListRow("Garden plan", "Changed at 9:12", onClick = {}) }
                    item { SectionHeader("This week") }
                    item { ListRow("Shopping", onClick = {}) }
                }
            }
        }
        Sample("Board", wide = true) {
            var state by held("Planned")
            val beds = mapOf("Planned" to listOf("Beans", "Peas"), "Sown" to listOf("Carrots"), "Up" to emptyList())
            Box(Modifier.height(TALL_FRAME)) {
                BoardLayout("Beds", beds.map { (name, rows) -> TabItem(name, name, rows.size) }, state, {
                    state = it
                }) {
                    items(beds.getValue(state).size) { ListRow(beds.getValue(state)[it], onClick = {}) }
                }
            }
        }
        Sample("Detail", wide = true) {
            Box(Modifier.height(TALL_FRAME)) {
                DetailLayout("Garden plan", {}, facts = {
                    PropChip("Shared", icon = "person", onClick = {})
                    PropChip("Due in May", icon = "calendar", onClick = {})
                }, button = { Button("Share", {}, variant = ButtonVariant.Filled) }) {
                    HintLine("Beans along the south wall, and carrots behind them.")
                }
            }
        }
        Sample("Settings", wide = true) {
            Box(Modifier.height(TALL_FRAME)) {
                SettingsLayout("Settings", onBack = {}) {
                    SectionHeader("Notes")
                    Group { SettingsRow("Sort by", value = "Name", onClick = {}) }
                }
            }
        }
    },
    Page("App scaffold", "AppScaffold") {
        Sample("With a bar at the bottom", wide = true) {
            Box(Modifier.height(FRAME)) {
                val items = mainPages()
                AppScaffold(
                    remember { SnackState() },
                    remember { SnackFloor() },
                    bottomBar = { NavBar(items) }
                ) { inset ->
                    Column(Modifier.padding(inset)) {
                        PageHeader("Notes")
                        ListRow("Garden plan", "Changed today", onClick = {})
                        ListRow("Shopping", onClick = {})
                    }
                }
            }
        }
    },
    Page("Section", "SectionHeader", "HintLine", "WithinPadding") {
        Samples("Plain, with a count, with an action", wide = true) {
            Part("Plain") { SectionHeader("Today") }
            Part("With a count") { SectionHeader("This week", count = "8") }
            Part("With an icon and an action") {
                SectionHeader("Shared", icon = "person", action = { IconBtn("add", "Add", {}) })
            }
        }
        Samples("Folding, capitals", wide = true) {
            var open by held(true)
            Part("Open") { SectionHeader("Finished", count = "3", open = open, onToggle = { open = !open }) }
            Part("Folded") { SectionHeader("Archived", open = false, onToggle = {}) }
            Part("Capitals") { SectionHeader("Later", caps = true) }
        }
        Samples("A line of help", wide = true) {
            Part("Help") { HintLine("Changes show on your other phone in a minute.") }
            Part("What went wrong") { HintLine("Could not save the name", error = true) }
        }
        Sample("In a box") {
            Panel(Modifier.fillMaxWidth()) {
                WithinPadding { SectionHeader("This week") }
                Text("Water the tomatoes")
            }
        }
    },
    Page("Card", "Card", "Panel", "Group", "Hairline", "CoverCard", "CardGrid") {
        Samples("Card: plain, chosen, off") {
            Part("Plain") { Card({}, Modifier.fillMaxWidth()) { CardText("Monthly", "49 kr") } }
            Part("Chosen") { Card({}, Modifier.fillMaxWidth(), selected = true) { CardText("Yearly", "490 kr") } }
            Part("Off") { Card({}, Modifier.fillMaxWidth(), enabled = false) { CardText("For ever", "Sold out") } }
        }
        Sample("Panel", "Panel, not tappable") {
            Panel(Modifier.fillMaxWidth()) { Text("Three notes, all in the garden.") }
        }
        Sample("A few rows", wide = true) {
            Group {
                ListRow("Garden plan", leading = { TileworkIcon("note") }, onClick = {})
                Hairline(lead = true)
                ListRow("Shopping", leading = { TileworkIcon("checklist") }, onClick = {})
            }
        }
        Sample("Pictures in a grid") {
            CardGrid(listOf("Bird box" to "hexagon-half", "Greenhouse" to "hexagon-done")) { (name, icon) ->
                CoverCard(name, {}, meta = "Changed today", menu = { close -> MenuItem("Rename", "edit", close) }) {
                    TileworkIcon(icon, modifier = Modifier.align(Alignment.Center), size = Tokens.iconXl)
                }
            }
        }
        DocsOnly {
            Sample("A lazy list", wide = true) {
                LazyColumn(Modifier.heightIn(max = Tokens.menuMin)) {
                    lazyGroup(listOf("Monday", "Tuesday", "Wednesday"), { it }) { ListRow(it, onClick = {}) }
                }
            }
        }
        Sample("Flat", "Rows flat on the page", wide = true) {
            CompositionLocalProvider(LocalFlatGroups provides true) {
                Group {
                    ListRow("Garden plan", onClick = {})
                    Hairline()
                    ListRow("Shopping", onClick = {})
                }
            }
        }
    },
    Page("Divider", "Divider", "VerticalDivider") {
        Sample("Across") { Divider() }
        Sample("Between two things") {
            Row(
                Modifier.height(IntrinsicSize.Min),
                horizontalArrangement = Arrangement.spacedBy(Tokens.sp6)
            ) {
                Text("12 notes")
                VerticalDivider()
                Text("3 shared")
            }
        }
    },
    Page("Accordion", "Accordion") {
        Sample("Open, closed, off", wide = true) {
            var open by held(true)
            Accordion("How do I share a note?", open, { open = !open }) { Text("Open the note and choose Share.") }
            Hairline()
            Accordion("Where are my notes kept?", false, {}, hint = "About storage") { }
            Hairline()
            Accordion("Can I print?", false, {}, enabled = false) { }
        }
    },
)

private val TALL_FRAME = 480.dp

private val COLOUR_ROLES = listOf<Pair<String, (TileworkColors) -> Color>>(
    "bg" to { it.bg },
    "groupCard" to { it.groupCard },
    "raised" to { it.raised },
    "sunken" to { it.sunken },
    "fg" to { it.fg },
    "fgMuted" to { it.fgMuted },
    "accent" to { it.accent },
    "accentSoft" to { it.accentSoft },
    "ok" to { it.ok },
    "warn" to { it.warn },
    "err" to { it.err },
)

@Composable
private fun CardText(name: String, detail: String) {
    Text(name)
    Text(detail, role = TextRole.Meta)
}

/** A page in small: a chosen row, a quiet fill and the main button. */
@Composable
private fun ThemeRow(name: String, modifier: Modifier = Modifier) = Column(
    modifier.background(palette.bg).padding(Tokens.sp4),
    verticalArrangement = Arrangement.spacedBy(Tokens.sp4)
) {
    Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        listOf(palette.selected, palette.backgroundQuiet).forEach { fill ->
            Box(Modifier.weight(1f).height(Tokens.sp12).background(fill, RoundedCornerShape(Tokens.radiusSm)))
        }
    }
    Button(name, {}, variant = ButtonVariant.Filled, size = ButtonSize.Sm)
}
