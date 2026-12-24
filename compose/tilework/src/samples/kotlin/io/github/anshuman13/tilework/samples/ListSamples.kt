package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.lazy.LazyColumn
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
import io.github.anshuman13.tilework.Card
import io.github.anshuman13.tilework.Chevron
import io.github.anshuman13.tilework.ChoiceRow
import io.github.anshuman13.tilework.Divider
import io.github.anshuman13.tilework.DragSwipeRow
import io.github.anshuman13.tilework.Group
import io.github.anshuman13.tilework.Hairline
import io.github.anshuman13.tilework.Heading
import io.github.anshuman13.tilework.HeadingRole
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
        SettingsRow("Quiet hours", hint = "From 22:00 to 7:00", toggle = Toggle(quiet) { quiet = it })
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
    }
}

@PreviewLightDark
@Composable
private fun ChoiceRowPreview() = Framed { ChoiceRowSample() }

@Composable
internal fun ChevronSample() {
    ListRow("Shopping", trailing = { Chevron(count = "4") }, onClick = {})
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
    var open by remember { mutableStateOf(true) }
    Column {
        SectionHeader("Done", count = "1", open = open, onToggle = { open = !open })
        if (open) Group { ListRow("Paint for the hall", strike = true) }
    }
}

@PreviewLightDark
@Composable
private fun SectionHeaderPreview() = Framed { SectionHeaderSample() }

@Composable
internal fun LazyGroupSample() {
    val notes = List(20) { "Note ${it + 1}" }
    LazyColumn(Modifier.height(Tokens.scrollTall)) {
        item { SectionHeader("Notes", count = "${notes.size}") }
        lazyGroup(notes, key = { it }) { note -> ListRow(note, onClick = {}) }
    }
}

@PreviewLightDark
@Composable
private fun LazyGroupPreview() = Framed { LazyGroupSample() }

@Composable
internal fun ShowAllSample() {
    val notes = List(12) { "Note ${it + 1}" }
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
    var count by remember { mutableIntStateOf(2) }
    Column {
        repeat(count) { ListRow("Note ${it + 1}") }
        LoadMore(onClick = { count += 2 })
    }
}

@PreviewLightDark
@Composable
private fun LoadMorePreview() = Framed { LoadMoreSample() }

@Composable
internal fun SwipeRowSample() {
    SwipeRow(
        onStart = null,
        onEnd = SwipeAction("Delete") {},
        background = {
            SwipeLabel(palette.errContainer, icon = "trash", text = "Delete", tint = palette.onErrContainer)
        }
    ) {
        ListRow("Swipe to delete", modifier = Modifier.background(rowFill()))
    }
}

@PreviewLightDark
@Composable
private fun SwipeRowPreview() = Framed { SwipeRowSample() }

@Composable
internal fun DragSwipeRowSample() {
    var word by remember { mutableStateOf("Drag to the left") }
    val far = with(LocalDensity.current) { -Tokens.swipeAt.toPx() * 2 }
    DragSwipeRow(
        onRelease = { offset -> if (offset < far) word = "Deleted" else if (offset < 0) word = "Archived" },
        actions = listOf(SwipeAction("Archive") { word = "Archived" }, SwipeAction("Delete") { word = "Deleted" }),
        background = { _, offset ->
            val text = if (offset < far) "Delete" else "Archive"
            SwipeLabel(palette.sunken, icon = "archive", text = text, tint = palette.fg)
        }
    ) {
        ListRow(word, modifier = Modifier.background(rowFill()))
    }
}

@PreviewLightDark
@Composable
private fun DragSwipeRowPreview() = Framed { DragSwipeRowSample() }

@Composable
internal fun PullToRefreshSample() {
    var refreshing by remember { mutableStateOf(false) }
    LaunchedEffect(refreshing) {
        delay(1_000) // Read the notes again here.
        refreshing = false
    }
    PullToRefresh(refreshing, onRefresh = { refreshing = true }) {
        LazyColumn(Modifier.height(Tokens.scrollShort)) {
            items(20) { ListRow("Note ${it + 1}") }
        }
    }
}

@PreviewLightDark
@Composable
private fun PullToRefreshPreview() = Framed { PullToRefreshSample() }

@Composable
internal fun PanelSample() {
    Panel {
        Heading("This week", role = HeadingRole.Headline)
        Text("Three notes, all in the garden.")
    }
}

@PreviewLightDark
@Composable
private fun PanelPreview() = Framed { PanelSample() }

@Composable
internal fun CardSample() {
    var chosen by remember { mutableStateOf(true) }
    Card(onClick = { chosen = !chosen }, selected = chosen) {
        Heading("Weekend trip", role = HeadingRole.Headline)
        Text("Two nights by the sea", role = TextRole.Meta)
    }
}

@PreviewLightDark
@Composable
private fun CardPreview() = Framed { CardSample() }

@Composable
internal fun DividerSample() {
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        Text("Above")
        Divider()
        Text("Below")
    }
}

@PreviewLightDark
@Composable
private fun DividerPreview() = Framed { DividerSample() }

@Composable
internal fun VerticalDividerSample() {
    Row(Modifier.height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        Text("Left")
        VerticalDivider()
        Text("Right")
    }
}

@PreviewLightDark
@Composable
private fun VerticalDividerPreview() = Framed { VerticalDividerSample() }

@Composable
internal fun MoreRowSample() {
    var open by remember { mutableStateOf(false) }
    val steps = listOf("Dig", "Plant", "Water", "Wait")
    Column {
        steps.take(if (open) steps.size else 2).forEach { ListRow(it) }
        if (!open) MoreRow("Show 2 more", onClick = { open = true })
    }
}

@PreviewLightDark
@Composable
private fun MoreRowPreview() = Framed { MoreRowSample() }
