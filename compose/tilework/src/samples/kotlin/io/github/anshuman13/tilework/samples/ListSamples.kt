package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonSize
import io.github.anshuman13.tilework.Card
import io.github.anshuman13.tilework.Chevron
import io.github.anshuman13.tilework.ChoiceRow
import io.github.anshuman13.tilework.Divider
import io.github.anshuman13.tilework.DragSwipeRow
import io.github.anshuman13.tilework.Group
import io.github.anshuman13.tilework.Hairline
import io.github.anshuman13.tilework.Heading
import io.github.anshuman13.tilework.HeadingRole
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.LoadMore
import io.github.anshuman13.tilework.MenuItem
import io.github.anshuman13.tilework.MoreRow
import io.github.anshuman13.tilework.Panel
import io.github.anshuman13.tilework.PullToRefresh
import io.github.anshuman13.tilework.RowLabel
import io.github.anshuman13.tilework.SectionHeader
import io.github.anshuman13.tilework.SettingsRow
import io.github.anshuman13.tilework.ShowAll
import io.github.anshuman13.tilework.SwipeAction
import io.github.anshuman13.tilework.SwipeLabel
import io.github.anshuman13.tilework.SwipeRow
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Toggle
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.VerticalDivider
import io.github.anshuman13.tilework.lazyGroup
import io.github.anshuman13.tilework.palette
import io.github.anshuman13.tilework.rowFill
import kotlinx.coroutines.delay

@Composable
internal fun ListRowSample() {
    ListRow(
        title = "Water the lemon tree",
        meta = "Every third day",
        leading = { TileworkIcon("calendar") },
        state = { RowLabel("Today") },
        menu = { dismiss -> MenuItem("Delete", "trash", onClick = dismiss, danger = true) },
        onClick = {}
    )
}

@PreviewLightDark
@Composable
private fun ListRowPreview() = Framed { ListRowSample() }

@Composable
internal fun SettingsRowSample() {
    var quiet by remember { mutableStateOf(true) }
    Group {
        SettingsRow("Language", value = "English", onClick = {})
        Hairline()
        SettingsRow(
            "Quiet hours",
            hint = "From 22:00 to 7:00",
            toggle = Toggle(quiet) { quiet = it }
        )
    }
}

@PreviewLightDark
@Composable
private fun SettingsRowPreview() = Framed { SettingsRowSample() }

@Composable
internal fun ChoiceRowSample() {
    var chosen by remember { mutableStateOf("Name") }
    Group {
        ChoiceRow("Name", checked = chosen == "Name", onClick = { chosen = "Name" })
        Hairline()
        ChoiceRow("Date", checked = chosen == "Date", onClick = { chosen = "Date" })
        Hairline()
        ChoiceRow("Size", checked = chosen == "Size", onClick = { chosen = "Size" })
    }
}

@PreviewLightDark
@Composable
private fun ChoiceRowPreview() = Framed { ChoiceRowSample() }

@Composable
internal fun ChevronSample() {
    Column {
        ListRow("Shopping", trailing = { Chevron(count = "4") }, onClick = {})
        ListRow("Garden plan", trailing = { Chevron() }, onClick = {})
    }
}

@PreviewLightDark
@Composable
private fun ChevronPreview() = Framed { ChevronSample() }

@Composable
internal fun GroupSample() {
    Column {
        SectionHeader("Garden", count = "2")
        Group {
            ListRow("Seeds to order", onClick = {})
            Hairline()
            ListRow("Bird box", onClick = {})
        }
    }
}

@PreviewLightDark
@Composable
private fun GroupPreview() = Framed { GroupSample() }

@Composable
internal fun SectionHeaderSample() {
    Column {
        SectionHeader("This week", count = "2")
        ListRow("Order the seeds", "Before Friday", onClick = {})
        ListRow("Paint the fence", "Two boards left", onClick = {})
    }
}

@PreviewLightDark
@Composable
private fun SectionHeaderPreview() = Framed { SectionHeaderSample() }

@Composable
internal fun LazyGroupSample() {
    val days = listOf("Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday")
    LazyColumn(Modifier.height(Tokens.scrollMid)) {
        item { SectionHeader("Open hours") }
        lazyGroup(days, key = { it }) { day -> ListRow(day, onClick = {}) }
    }
}

@PreviewLightDark
@Composable
private fun LazyGroupPreview() = Framed { LazyGroupSample() }

@Composable
internal fun ShowAllSample() {
    val notes = listOf("Garden plan", "Shopping", "Trip to the coast", "Bird box", "Bills")
    var all by remember { mutableStateOf(false) }
    Column {
        (if (all) notes else notes.take(2)).forEach { ListRow(it) }
        if (!all) ShowAll(notes.size, onClick = { all = true })
    }
}

@PreviewLightDark
@Composable
private fun ShowAllPreview() = Framed { ShowAllSample() }

@Composable
internal fun LoadMoreSample() {
    val notes = listOf("Garden plan", "Shopping", "Trip to the coast", "Bird box", "Bills")
    var count by remember { mutableIntStateOf(3) }
    Column {
        notes.take(count).forEach { ListRow(it) }
        if (count < notes.size) LoadMore(onClick = { count += 3 })
    }
}

@PreviewLightDark
@Composable
private fun LoadMorePreview() = Framed { LoadMoreSample() }

@Composable
internal fun SwipeRowSample() {
    val red = palette.errContainer
    val ink = palette.onErrContainer
    SwipeRow(
        onStart = null,
        onEnd = SwipeAction("Delete") {},
        background = { SwipeLabel(red, icon = "trash", text = "Delete", tint = ink) }
    ) {
        ListRow("Shopping for the weekend", "4 items", modifier = Modifier.background(rowFill()))
    }
}

@PreviewLightDark
@Composable
private fun SwipeRowPreview() = Framed { SwipeRowSample() }

@Composable
internal fun DragSwipeRowSample() {
    var state by remember { mutableStateOf("Not read") }
    val far = with(LocalDensity.current) { -Tokens.swipeAt.toPx() * 2 }
    val archive = { state = "Archived" }
    val delete = { state = "Deleted" }
    DragSwipeRow(
        onRelease = { offset -> if (offset < far) delete() else if (offset < 0) archive() },
        actions = listOf(SwipeAction("Archive", archive), SwipeAction("Delete", delete)),
        background = { _, offset ->
            val text = if (offset < far) "Delete" else "Archive"
            val icon = if (offset < far) "trash" else "archive"
            SwipeLabel(palette.sunken, icon = icon, text = text, tint = palette.fg)
        }
    ) {
        ListRow("News from the garden club", state, modifier = Modifier.background(rowFill()))
    }
}

@PreviewLightDark
@Composable
private fun DragSwipeRowPreview() = Framed { DragSwipeRowSample() }

@Composable
internal fun PullToRefreshSample() {
    val messages = listOf("Noor" to "The train is on time", "Sam" to "Bring the tent")
    var refreshing by remember { mutableStateOf(true) }
    LaunchedEffect(refreshing) {
        delay(2_000) // Read the messages again here.
        refreshing = false
    }
    PullToRefresh(refreshing, onRefresh = { refreshing = true }) {
        LazyColumn(Modifier.height(Tokens.scrollShort)) {
            items(messages) { (name, text) -> ListRow(name, text) }
        }
    }
}

@PreviewLightDark
@Composable
private fun PullToRefreshPreview() = Framed { PullToRefreshSample() }

@Composable
internal fun PanelSample() {
    Panel(Modifier.fillMaxWidth()) {
        Heading("This week", role = HeadingRole.Headline)
        Text("Three notes, all in the garden.")
        Button("Read them", onClick = {}, size = ButtonSize.Sm)
    }
}

@PreviewLightDark
@Composable
private fun PanelPreview() = Framed { PanelSample() }

@Composable
internal fun CardSample() {
    val prices = listOf("Monthly" to "49 kr each month", "Yearly" to "490 kr each year")
    var chosen by remember { mutableStateOf("Yearly") }
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        prices.forEach { (name, price) ->
            Card({ chosen = name }, Modifier.fillMaxWidth(), selected = name == chosen) {
                Heading(name, role = HeadingRole.Headline)
                Text(price, role = TextRole.Meta)
            }
        }
    }
}

@PreviewLightDark
@Composable
private fun CardPreview() = Framed { CardSample() }

@Composable
internal fun DividerSample() {
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp6)) {
        Text("Leaves Oslo at 9:12 and is at the coast at 12:40.")
        Divider()
        Text("Seats 41 and 42, by the window.")
    }
}

@PreviewLightDark
@Composable
private fun DividerPreview() = Framed { DividerSample() }

@Composable
internal fun VerticalDividerSample() {
    Row(
        Modifier.height(IntrinsicSize.Min),
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp6)
    ) {
        Text("12 notes")
        VerticalDivider()
        Text("3 shared")
    }
}

@PreviewLightDark
@Composable
private fun VerticalDividerPreview() = Framed { VerticalDividerSample() }

@Composable
internal fun MoreRowSample() {
    var open by remember { mutableStateOf(false) }
    val steps = listOf("Dig the bed", "Plant the beans", "Water them", "Wait")
    Column {
        steps.take(if (open) steps.size else 2).forEach { ListRow(it) }
        if (!open) MoreRow("Show 2 more steps", onClick = { open = true })
    }
}

@PreviewLightDark
@Composable
private fun MoreRowPreview() = Framed { MoreRowSample() }

@Composable
internal fun SectionActionSample() {
    Column {
        SectionHeader(
            "Shared with",
            icon = "person",
            action = { IconBtn("add", label = "Add a person", onClick = {}) }
        )
        ListRow("Noor Lind", "Can edit")
        ListRow("Sam Berg", "Can read")
    }
}

@PreviewLightDark
@Composable
private fun SectionActionPreview() = Framed { SectionActionSample() }

@Composable
internal fun SectionFoldSample() {
    var open by remember { mutableStateOf(true) }
    Column {
        SectionHeader("Finished", count = "2", open = open, onToggle = { open = !open })
        if (open) {
            ListRow("Dig the bed", strike = true)
            ListRow("Paint for the hall", strike = true)
        }
        SectionHeader("Archived", count = "8", open = false, onToggle = {})
    }
}

@PreviewLightDark
@Composable
private fun SectionFoldPreview() = Framed { SectionFoldSample() }

@Composable
internal fun SectionCapsSample() {
    Column {
        SectionHeader("Later", caps = true)
        ListRow("Build a bird box", onClick = {})
        ListRow("Plant a pear tree", onClick = {})
    }
}

@PreviewLightDark
@Composable
private fun SectionCapsPreview() = Framed { SectionCapsSample() }

@Composable
internal fun HairlineSample() {
    Column {
        ListRow("Garden plan", leading = { TileworkIcon("note") }, onClick = {})
        Hairline(lead = true)
        ListRow("Shopping", leading = { TileworkIcon("checklist") }, onClick = {})
    }
}

@PreviewLightDark
@Composable
private fun HairlinePreview() = Framed { HairlineSample() }
