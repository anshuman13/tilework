package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.ActionBar
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.DoneRing
import io.github.anshuman13.tilework.FilterItem
import io.github.anshuman13.tilework.FilterSheet
import io.github.anshuman13.tilework.FloatingBar
import io.github.anshuman13.tilework.FloatingHeader
import io.github.anshuman13.tilework.HeaderFade
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.PickItem
import io.github.anshuman13.tilework.Picker
import io.github.anshuman13.tilework.PropChip
import io.github.anshuman13.tilework.PropPanel
import io.github.anshuman13.tilework.RailItem
import io.github.anshuman13.tilework.RoundAction
import io.github.anshuman13.tilework.RoundBtn
import io.github.anshuman13.tilework.RoundCard
import io.github.anshuman13.tilework.RoundChip
import io.github.anshuman13.tilework.RoundRow
import io.github.anshuman13.tilework.TabItem
import io.github.anshuman13.tilework.Tabs
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TickMark
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Type
import io.github.anshuman13.tilework.palette

@Composable
internal fun ActionBarSample() {
    var chosen by remember { mutableStateOf(setOf("Harbour", "Opera")) }
    Column {
        listOf("Harbour", "Opera", "Museum").forEach { name ->
            ListRow(name, leading = { TickMark(name in chosen) }, onClick = {
                chosen = if (name in chosen) chosen - name else chosen + name
            })
        }
        ActionBar(chosen.size, onNone = { chosen = emptySet() }) {
            IconBtn("folder", label = "Move", onClick = {})
            Button("Archive", onClick = {}, variant = ButtonVariant.Filled)
        }
    }
}

@PreviewLightDark
@Composable
private fun ActionBarPreview() = Framed { ActionBarSample() }

@Composable
internal fun FloatingBarSample() {
    var page by remember { mutableStateOf("Notes") }
    fun item(name: String, icon: String) = RailItem(name, page == name, { page = name }) { TileworkIcon(icon) }
    FloatingBar(
        listOf(item("Notes", "note"), item("Week", "calendar"), item("Tasks", "checklist")),
        more = listOf(item("Trips", "globe"), item("Settings", "gear")),
        action = RailItem("Search", selected = false, onClick = {}) { TileworkIcon("search") }
    )
}

@PreviewLightDark
@Composable
private fun FloatingBarPreview() = Framed { FloatingBarSample() }

@Composable
internal fun PropChipSample() {
    ListRow("Night train to the coast", "Leaves at 23:05", below = {
        PropChip("Booked", icon = "mark-done", tint = palette.ok)
        PropChip("2 of 4", done = 0.5f)
        PropChip("Lofoten", icon = "hexagon")
    })
}

@PreviewLightDark
@Composable
private fun PropChipPreview() = Framed { PropChipSample() }

@Composable
internal fun PropPanelSample() {
    PropPanel(onAdd = {}) {
        PropChip("Booked", icon = "mark-done", tint = palette.ok, onClick = {})
        PropChip("Lofoten", icon = "hexagon", onClick = {})
        PropChip("Day", icon = "calendar", set = false, onClick = {})
    }
}

@PreviewLightDark
@Composable
private fun PropPanelPreview() = Framed { PropPanelSample() }

@Composable
internal fun PickerSample() {
    var state by remember { mutableStateOf("booked") }
    var open by remember { mutableStateOf(false) }
    val states = listOf(
        PickItem("planned", "Planned", "mark-empty"),
        PickItem("started", "Started", "mark-half", palette.warn),
        PickItem("booked", "Booked", "mark-done", palette.ok)
    )
    PropChip(states.first { it.id == state }.label, onClick = { open = true })
    if (open) {
        Picker("State", states, setOf(state), onPick = {
            state = it
            open = false
        }, onDismiss = { open = false })
    }
}

@PreviewLightDark
@Composable
private fun PickerPreview() = Framed { PickerSample() }

@Composable
internal fun FilterSheetSample() {
    var open by remember { mutableStateOf(false) }
    Button("Filter", onClick = { open = true })
    if (open) {
        val filters = listOf(
            FilterItem("State", "mark-half", value = "Planned, Started") {},
            FilterItem("Trip", "hexagon") {},
            FilterItem("Day", "calendar") {}
        )
        FilterSheet(filters, onDismiss = { open = false }, onClear = {})
    }
}

@PreviewLightDark
@Composable
private fun FilterSheetPreview() = Framed { FilterSheetSample() }

@Composable
internal fun TabsFilterSample() {
    var view by remember { mutableStateOf("open") }
    val views = listOf(TabItem("open", "Open", count = 4), TabItem("done", "Done"), TabItem("all", "All"))
    Tabs(views, view, { view = it }, pills = true, filtered = true, onFilter = {})
}

@PreviewLightDark
@Composable
private fun TabsFilterPreview() = Framed { TabsFilterSample() }

@Composable
internal fun FloatingHeaderSample() {
    FloatingHeader(onBack = {}, shown = { 1f }, title = { Text("Garden plan", style = Type.headline) }) {
        RoundAction("add", "New bed", {})
        RoundAction("dots", "More", {})
    }
}

@PreviewLightDark
@Composable
private fun FloatingHeaderPreview() = Framed { FloatingHeaderSample() }

@Composable
internal fun HeaderFadeSample() {
    Box {
        ListRow("Seeds to order", "Before the summer")
        HeaderFade({ 1f })
    }
}

@PreviewLightDark
@Composable
private fun HeaderFadePreview() = Framed { HeaderFadeSample() }

@Composable
internal fun RoundBtnSample() {
    RoundBtn("back", "Back", {})
}

@PreviewLightDark
@Composable
private fun RoundBtnPreview() = Framed { RoundBtnSample() }

@Composable
internal fun DoneRingSample() {
    DoneRing(0.5f)
}

@PreviewLightDark
@Composable
private fun DoneRingPreview() = Framed { DoneRingSample() }

@Composable
internal fun RoundCardSample() {
    var weekends by remember { mutableStateOf(true) }
    RoundCard {
        RoundRow("Grouping", value = "Day", line = false, onClick = {})
        RoundRow("Show weekends", on = weekends, onToggle = { weekends = it })
    }
}

@PreviewLightDark
@Composable
private fun RoundCardPreview() = Framed { RoundCardSample() }

@Composable
internal fun RoundChipSample() {
    var time by remember { mutableStateOf(true) }
    RoundChip("Time", time, { time = it })
}

@PreviewLightDark
@Composable
private fun RoundChipPreview() = Framed { RoundChipSample() }
