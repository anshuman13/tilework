package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.BoardLayout
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.DetailLayout
import io.github.anshuman13.tilework.FloatingBar
import io.github.anshuman13.tilework.Group
import io.github.anshuman13.tilework.Hairline
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.ListLayout
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.PropChip
import io.github.anshuman13.tilework.RailItem
import io.github.anshuman13.tilework.RowLabel
import io.github.anshuman13.tilework.SectionHeader
import io.github.anshuman13.tilework.SettingsLayout
import io.github.anshuman13.tilework.SettingsRow
import io.github.anshuman13.tilework.TabItem
import io.github.anshuman13.tilework.Tabs
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TickMark
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Toggle
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.palette

@Composable
internal fun ListLayoutSample() {
    var view by remember { mutableStateOf("all") }
    val pages = listOf("Tasks" to "checklist", "Week" to "calendar", "Trips" to "globe")
    val waits = listOf("Pay for the cabin" to "Lofoten")
    val started = listOf("Find a ferry" to "Lofoten", "Rent bicycles" to "Oslo", "Ask Ida about the tent" to "Oslo")
    val later = listOf("Buy a map" to "Lofoten", "Pack the stove" to "Oslo")
    ListLayout(
        "Tasks",
        actions = {
            IconBtn("search", label = "Search", onClick = {})
            IconBtn("add", label = "New task", onClick = {})
        },
        tools = {
            Tabs(listOf(TabItem("all", "All"), TabItem("mine", "Mine")), view, { view = it }, pills = true)
        },
        bottomBar = {
            FloatingBar(pages.map { (name, icon) -> RailItem(name, name == "Tasks", {}) { TileworkIcon(icon) } })
        }
    ) {
        item { SectionHeader("Waits for you", count = "1") }
        items(waits.size) { i ->
            val (name, trip) = waits[i]
            ListRow(name, trip, leading = { TileworkIcon("mark-question", tint = palette.warn) }, state = {
                RowLabel("Today")
            }, onClick = {})
        }
        item { SectionHeader("Started", count = "3") }
        items(started.size) { i ->
            val (name, trip) = started[i]
            ListRow(name, trip, leading = { TileworkIcon("mark-half") }, onClick = {})
        }
        item { SectionHeader("Later", count = "2") }
        items(later.size) { i ->
            val (name, trip) = later[i]
            ListRow(name, trip, leading = { TileworkIcon("mark-empty") }, onClick = {})
        }
    }
}

@PreviewLightDark
@Composable
private fun ListLayoutPreview() = Framed { ListLayoutSample() }

@Composable
internal fun BoardLayoutSample() {
    var state by remember { mutableStateOf("started") }
    val tasks = mapOf(
        "planned" to listOf("Buy a map" to "Lofoten", "Pack the stove" to "Oslo"),
        "started" to listOf("Find a ferry" to "Lofoten", "Rent bicycles" to "Oslo", "Ask Ida about the tent" to "Oslo"),
        "done" to listOf("Book the night train" to "Oslo")
    )
    val names = mapOf("planned" to "Planned", "started" to "Started", "done" to "Done")
    val mark = mapOf("planned" to "mark-empty", "started" to "mark-half", "done" to "mark-done").getValue(state)
    val color = if (state == "done") palette.ok else palette.fgMuted
    BoardLayout(
        "Summer trips",
        states = names.map { (id, name) -> TabItem(id, name, tasks.getValue(id).size) },
        selected = state,
        onSelect = { state = it },
        onBack = {},
        actions = { IconBtn("add", label = "New task", onClick = {}) }
    ) {
        items(tasks.getValue(state).size) { i ->
            val (name, trip) = tasks.getValue(state)[i]
            ListRow(name, trip, leading = { TileworkIcon(mark, tint = color) }, onClick = {})
        }
    }
}

@PreviewLightDark
@Composable
private fun BoardLayoutPreview() = Framed { BoardLayoutSample() }

@Composable
internal fun DetailLayoutSample() {
    var steps by remember { mutableStateOf(setOf("Compare the two ferries")) }
    DetailLayout(
        "Find a ferry",
        onBack = {},
        facts = {
            PropChip("Started", icon = "mark-half", onClick = {})
            PropChip("Lofoten", icon = "hexagon", onClick = {})
            PropChip("Before 3 May", icon = "calendar", onClick = {})
        },
        actions = { IconBtn("ellipsis", label = "More", onClick = {}) },
        button = { Button("Mark as done", onClick = {}, variant = ButtonVariant.Filled) }
    ) {
        Text(
            "The evening ferry leaves at 21:30. The one in the morning takes longer and has room for bicycles.",
            Modifier.padding(horizontal = Tokens.listPad, vertical = Tokens.sp6)
        )
        SectionHeader("Steps")
        listOf("Compare the two ferries", "Ask about bicycles", "Book the seats").forEach { step ->
            val done = step in steps
            ListRow(step, muted = done, leading = { TickMark(done) }, onClick = {
                steps = if (done) steps - step else steps + step
            })
        }
    }
}

@PreviewLightDark
@Composable
private fun DetailLayoutPreview() = Framed { DetailLayoutSample() }

@Composable
internal fun SettingsLayoutSample() {
    var mail by remember { mutableStateOf(true) }
    var late by remember { mutableStateOf(false) }
    SettingsLayout("Settings", onBack = {}) {
        SectionHeader("Messages")
        Group {
            SettingsRow("Mail before a trip", toggle = Toggle(mail) { mail = it })
            Hairline()
            SettingsRow("Tell me about delays", toggle = Toggle(late) { late = it })
        }
        SectionHeader("Units")
        Group {
            SettingsRow("Money", value = "Kroner", onClick = {})
            Hairline()
            SettingsRow("Distance", value = "Kilometres", onClick = {})
        }
    }
}

@PreviewLightDark
@Composable
private fun SettingsLayoutPreview() = Framed { SettingsLayoutSample() }
