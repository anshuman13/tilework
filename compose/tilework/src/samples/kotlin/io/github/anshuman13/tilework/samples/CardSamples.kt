package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonSize
import io.github.anshuman13.tilework.Card
import io.github.anshuman13.tilework.CardGrid
import io.github.anshuman13.tilework.CoverCard
import io.github.anshuman13.tilework.Divider
import io.github.anshuman13.tilework.DragSwipeRow
import io.github.anshuman13.tilework.Group
import io.github.anshuman13.tilework.Hairline
import io.github.anshuman13.tilework.Heading
import io.github.anshuman13.tilework.HeadingRole
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.MenuItem
import io.github.anshuman13.tilework.Panel
import io.github.anshuman13.tilework.SectionHeader
import io.github.anshuman13.tilework.SwipeAction
import io.github.anshuman13.tilework.SwipeLabel
import io.github.anshuman13.tilework.SwipeRow
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.VerticalDivider
import io.github.anshuman13.tilework.lazyGroup
import io.github.anshuman13.tilework.palette
import io.github.anshuman13.tilework.rowFill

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
internal fun SwipeBothSample() {
    SwipeRow(
        onStart = SwipeAction("Done", "check") {},
        onEnd = SwipeAction("Later", "calendar") {}
    ) {
        ListRow("Water the lemon tree", "Today", modifier = Modifier.background(rowFill()))
    }
}

@PreviewLightDark
@Composable
private fun SwipeBothPreview() = Framed { SwipeBothSample() }

@Composable
internal fun CoverCardSample() {
    CoverCard("Trip to the coast", onClick = {}, meta = "4 to 6 July", menu = { dismiss ->
        MenuItem("Rename", "edit", onClick = dismiss)
    }) {
        TileworkIcon("map", modifier = Modifier.align(Alignment.Center), size = Tokens.iconXl)
    }
}

@PreviewLightDark
@Composable
private fun CoverCardPreview() = Framed { CoverCardSample() }

@Composable
internal fun CardGridSample() {
    CardGrid(listOf("Bird box" to "hexagon-half", "Greenhouse" to "hexagon-done")) { (name, icon) ->
        CoverCard(name, onClick = {}) {
            TileworkIcon(icon, modifier = Modifier.align(Alignment.Center), size = Tokens.iconXl)
        }
    }
}

@PreviewLightDark
@Composable
private fun CardGridPreview() = Framed { CardGridSample() }

@Composable
internal fun LazyGroupLimitSample() {
    val days = listOf("Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday")
    var limit by remember { mutableIntStateOf(2) }
    LazyColumn(Modifier.height(Tokens.scrollShort)) {
        lazyGroup(days, key = { it }, limit = limit, onMore = { limit = days.size }) { ListRow(it) }
    }
}

@PreviewLightDark
@Composable
private fun LazyGroupLimitPreview() = Framed { LazyGroupLimitSample() }
