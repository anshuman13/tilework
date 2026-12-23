package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import io.github.anshuman13.tilework.Avatar
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.Card
import io.github.anshuman13.tilework.Chevron
import io.github.anshuman13.tilework.Chip
import io.github.anshuman13.tilework.Divider
import io.github.anshuman13.tilework.DragSwipeRow
import io.github.anshuman13.tilework.Group
import io.github.anshuman13.tilework.Hairline
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.LoadMore
import io.github.anshuman13.tilework.LocalFlatGroups
import io.github.anshuman13.tilework.MenuItem
import io.github.anshuman13.tilework.MoreRow
import io.github.anshuman13.tilework.Panel
import io.github.anshuman13.tilework.ROW_TITLE_LINES
import io.github.anshuman13.tilework.RowLabel
import io.github.anshuman13.tilework.SectionHeader
import io.github.anshuman13.tilework.SettingsRow
import io.github.anshuman13.tilework.ShowAll
import io.github.anshuman13.tilework.SwipeAction
import io.github.anshuman13.tilework.SwipeLabel
import io.github.anshuman13.tilework.SwipeRow
import io.github.anshuman13.tilework.SwipeSide
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Toggle
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.VerticalDivider
import io.github.anshuman13.tilework.lazyGroup
import io.github.anshuman13.tilework.palette
import io.github.anshuman13.tilework.rowFill

val listPages = listOf(
    Page("ListRow", "RowLabel") {
        Sample("Text and slots", wide = true) {
            ListRow("Garden plan", onClick = {})
            ListRow(
                "Garden plan",
                "Changed today",
                leading = { TileworkIcon("note") },
                trailing = { Chevron() },
                onClick = {}
            )
            ListRow("Shopping", "4 items", state = { RowLabel("Shared") }, onClick = {})
            ListRow("Trip to the coast", "Two nights", leading = { Avatar("Noor Lind") }, menu = { close ->
                MenuItem("Rename", "edit", close)
            }, onClick = {})
        }
        Sample("Looks", wide = true) {
            ListRow("Chosen", "Shows in the page beside it", selected = true, onClick = {})
            ListRow("Bought the seeds", strike = true, muted = true, onClick = {})
            ListRow("Dense row", dense = true, onClick = {})
            ListRow("Compact row", "With a second line", compact = true, onClick = {})
        }
        Sample("Long texts", wide = true) {
            val long = "Everything we want to plant along the south wall before the summer starts"
            ListRow(long, "The second line wraps too when it says more than fits in one line", onClick = {})
            ListRow(long, clamp = ROW_TITLE_LINES, trailing = { Chevron() }, onClick = {})
            ListRow("photos/summer/coast/the-long-walk-to-the-lighthouse.jpg", oneLine = true, onClick = {})
        }
        Sample("As a switch, and with chips below", wide = true) {
            var on by held(true)
            ListRow("Show finished", toggle = Toggle(on) { on = it })
            ListRow("Paint the fence", below = { Chip("Saturday", {}, icon = "calendar") }, onClick = {})
        }
    },
    Page("SettingsRow") {
        Sample("Value, switch, control", wide = true) {
            var on by held(true)
            SettingsRow("Language", value = "English", onClick = {})
            SettingsRow("Backup", hint = "Every night on Wi-Fi", toggle = Toggle(on) { on = it })
            SettingsRow("Off", toggle = Toggle(false, enabled = false) {})
            SettingsRow("Storage", hint = "212 MB in use") { Button("Clear", {}) }
        }
    },
    Page("SectionHeader") {
        Sample("Plain, with a count, with an action", wide = true) {
            SectionHeader("Today")
            SectionHeader("This week", count = "8")
            SectionHeader("Shared", icon = "person", action = { IconBtn("add", "Add", {}) })
        }
        Sample("Folding, capitals", wide = true) {
            var open by held(true)
            SectionHeader("Finished", count = "3", open = open, onToggle = { open = !open })
            SectionHeader("Archived", open = false, onToggle = {})
            SectionHeader("Capitals", caps = true)
        }
    },
    Page("Group", "Hairline") {
        Sample("A few rows", wide = true) {
            Group {
                ListRow("Garden plan", leading = { TileworkIcon("note") }, onClick = {})
                Hairline(lead = true)
                ListRow("Shopping", leading = { TileworkIcon("checklist") }, onClick = {})
            }
        }
        Sample("A lazy list", wide = true) {
            LazyColumn(Modifier.heightIn(max = Tokens.menuMin)) {
                lazyGroup(listOf("Monday", "Tuesday", "Wednesday"), { it }) { ListRow(it, onClick = {}) }
            }
        }
        Sample("Flat", wide = true) {
            CompositionLocalProvider(LocalFlatGroups provides true) {
                Group {
                    ListRow("Garden plan", onClick = {})
                    Hairline()
                    ListRow("Shopping", onClick = {})
                }
            }
        }
    },
    Page("ShowAll", "MoreRow", "LoadMore") {
        Sample("A shortened list", wide = true) {
            ShowAll(24, {})
            MoreRow("Show 5 more", {})
        }
        Sample("The end of a list", wide = true) {
            LoadMore({})
            LoadMore({}, loading = true)
            LoadMore({}, error = "No connection")
        }
    },
    Page("SwipeRow", "DragSwipeRow", "SwipeLabel") {
        Sample("Swipe to either side", wide = true) {
            var last by held("Swipe me")
            SwipeRow(
                SwipeAction("Finish") { last = "Finished" },
                SwipeAction("Delete") { last = "Deleted" },
                background = { side -> SwipeBack(side == SwipeSide.Start) }
            ) { ListRow(last, modifier = Modifier.background(rowFill()), onClick = {}) }
        }
        Sample("Acts on release", wide = true) {
            var last by held("Drag me")
            DragSwipeRow(
                { last = if (it > 0f) "Finished" else "Deleted" },
                listOf(SwipeAction("Finish") { last = "Finished" }, SwipeAction("Delete") { last = "Deleted" }),
                background = { side, _ -> SwipeBack(side == SwipeSide.Start) }
            ) { ListRow(last, modifier = Modifier.background(rowFill()), onClick = {}) }
        }
        Sample("What shows behind", wide = true) {
            Box(Modifier.fillMaxWidth().height(Tokens.touch)) { SwipeBack(true) }
            Box(Modifier.fillMaxWidth().height(Tokens.touch)) { SwipeBack(false) }
        }
    },
    Page("Panel", "Card") {
        Sample("Panel") { Panel(Modifier.fillMaxWidth()) { Text("Text and controls that belong together") } }
        Sample("Card: plain, chosen, off") {
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
                Card({}, Modifier.fillMaxWidth()) { CardText("Monthly", "49 kr") }
                Card({}, Modifier.fillMaxWidth(), selected = true) { CardText("Yearly", "490 kr") }
                Card({}, Modifier.fillMaxWidth(), enabled = false) { CardText("For ever", "Sold out") }
            }
        }
    },
    Page("Divider", "VerticalDivider") {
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
)

@Composable
private fun SwipeBack(start: Boolean) = if (start) {
    SwipeLabel(palette.okContainer, icon = "check", text = "Finish", tint = palette.onOkContainer, start = true)
} else {
    SwipeLabel(palette.errContainer, icon = "trash", text = "Delete", tint = palette.onErrContainer)
}

@Composable
private fun CardText(name: String, detail: String) {
    Text(name)
    Text(detail, role = TextRole.Meta)
}
