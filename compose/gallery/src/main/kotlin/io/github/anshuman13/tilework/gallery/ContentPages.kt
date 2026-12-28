package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.withStyle
import io.github.anshuman13.tilework.Avatar
import io.github.anshuman13.tilework.AvatarGroup
import io.github.anshuman13.tilework.AvatarSize
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.Carousel
import io.github.anshuman13.tilework.Chevron
import io.github.anshuman13.tilework.Chip
import io.github.anshuman13.tilework.CodeBlock
import io.github.anshuman13.tilework.ColumnAlign
import io.github.anshuman13.tilework.ContentColor
import io.github.anshuman13.tilework.DoneRing
import io.github.anshuman13.tilework.DragSwipeRow
import io.github.anshuman13.tilework.FileIcon
import io.github.anshuman13.tilework.Found
import io.github.anshuman13.tilework.FoundText
import io.github.anshuman13.tilework.Heading
import io.github.anshuman13.tilework.HeadingRole
import io.github.anshuman13.tilework.KeyValueItem
import io.github.anshuman13.tilework.KeyValueList
import io.github.anshuman13.tilework.KeyValueTone
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.LoadMore
import io.github.anshuman13.tilework.MarkButton
import io.github.anshuman13.tilework.Markdown
import io.github.anshuman13.tilework.MenuItem
import io.github.anshuman13.tilework.Meter
import io.github.anshuman13.tilework.MoreRow
import io.github.anshuman13.tilework.OneLine
import io.github.anshuman13.tilework.Panel
import io.github.anshuman13.tilework.PropChip
import io.github.anshuman13.tilework.PropPanel
import io.github.anshuman13.tilework.PullToRefresh
import io.github.anshuman13.tilework.ROW_TITLE_LINES
import io.github.anshuman13.tilework.RailRow
import io.github.anshuman13.tilework.RoundCard
import io.github.anshuman13.tilework.RoundChip
import io.github.anshuman13.tilework.RoundRow
import io.github.anshuman13.tilework.RowLabel
import io.github.anshuman13.tilework.RowTime
import io.github.anshuman13.tilework.SettingsRow
import io.github.anshuman13.tilework.ShowAll
import io.github.anshuman13.tilework.SlotText
import io.github.anshuman13.tilework.StatTile
import io.github.anshuman13.tilework.StatTone
import io.github.anshuman13.tilework.SwipeAction
import io.github.anshuman13.tilework.SwipeLabel
import io.github.anshuman13.tilework.SwipeRow
import io.github.anshuman13.tilework.SwipeSide
import io.github.anshuman13.tilework.Table
import io.github.anshuman13.tilework.TableColumn
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TextTone
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.TimelineRow
import io.github.anshuman13.tilework.Toggle
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.Tree
import io.github.anshuman13.tilework.TreeNode
import io.github.anshuman13.tilework.color
import io.github.anshuman13.tilework.palette
import io.github.anshuman13.tilework.railRowH
import io.github.anshuman13.tilework.rowFill
import io.github.anshuman13.tilework.statChange
import io.github.anshuman13.tilework.stateLine
import io.github.anshuman13.tilework.textStyle

private const val LONG = "Everything we want to plant along the south wall before the summer starts"

private val FILES = listOf(
    TreeNode(
        "home",
        "Home",
        listOf(
            TreeNode("plan", "Garden plan", icon = "file"),
            TreeNode("bills", "Bills", listOf(TreeNode("may", "May", icon = "file")), "folder")
        ),
        "folder"
    ),
    TreeNode("trips", "Trips", listOf(TreeNode("coast", "Coast", icon = "file")), "folder"),
    TreeNode("todo", "To do", icon = "file"),
)

private val ICONS = listOf(
    "add", "edit", "trash", "search", "gear", "home", "calendar", "bell", "check", "close", "folder", "file", "note",
    "mail", "lock", "eye", "heart", "star-full", "star-empty", "person", "share", "cloud", "gift", "flame", "tag", "pin"
)

private const val ARTICLE = """# Tomatoes
Sow them **indoors** in *March* and read [the guide](https://example.com) first. Use `potting soil`.

## What you need
- Seeds
- A bright window
  - South is best

1. Fill the pots
2. Water them

> Patience is most of the work.

| Sort | Days |
|---|---:|
| Cherry | 60 |
| Plum | 75 |

```kotlin
val pots = 12
```
"""

val contentPages = listOf(
    Page("List row", "ListRow", "RowLabel", "SettingsRow", "Chevron", "RowTime", "MarkButton") {
        Samples("Text and slots", wide = true) {
            Part("One line") { ListRow("Garden plan", onClick = {}) }
            Part("Two lines, an icon and an arrow") {
                ListRow(
                    "Garden plan",
                    "Changed today",
                    leading = { TileworkIcon("note") },
                    trailing = { Chevron() },
                    onClick = {}
                )
            }
            Part("With a state") { ListRow("Shopping", "4 items", state = { RowLabel("Shared") }, onClick = {}) }
            Part("With an avatar and a menu") {
                ListRow("Trip to the coast", "Two nights", leading = { Avatar("Noor Lind") }, menu = { close ->
                    MenuItem("Rename", "edit", close)
                }, onClick = {})
            }
        }
        Sample("With a count", wide = true) {
            ListRow("Shopping", trailing = { Chevron(count = "4") }, onClick = {})
        }
        Samples("Times and marks", wide = true) {
            Part("With a time") { ListRow("The train leaves", leading = { RowTime("9:12") }, onClick = {}) }
            Part("With a mark to tap") {
                var done by held(false)
                ListRow("Paint the fence", stateLine("Late", palette.warn, "2 days"), leading = {
                    MarkButton("Finish", { done = !done }) { TileworkIcon(if (done) "mark-done" else "mark-empty") }
                }, strike = done, onClick = {})
            }
            Part("Menu on a long press") {
                ListRow("Garden plan", menu = { close ->
                    MenuItem("Rename", "edit", close)
                }, menuButton = false, onClick = {})
            }
        }
        Samples("Looks", wide = true) {
            Part("Chosen") {
                ListRow(
                    "Garden plan",
                    "Shows in the page beside it",
                    selected = true,
                    onClick = {}
                )
            }
            Part("Finished") { ListRow("Bought the seeds", strike = true, muted = true, onClick = {}) }
            Part("Dense") { ListRow("Seeds to order", dense = true, onClick = {}) }
            Part("Compact") {
                ListRow("Shopping", "4 items", compact = true, onClick = {})
            }
        }
        Samples("Long texts", wide = true) {
            Part("Long texts wrap") {
                ListRow(LONG, "The second line wraps too when it says more than fits in one line", onClick = {})
            }
            Part("Cut off after two lines") {
                ListRow(
                    words("$LONG and the beds get too dry", LONG),
                    clamp = ROW_TITLE_LINES,
                    trailing = { Chevron() },
                    onClick = {}
                )
            }
            Part("Kept on one line") {
                ListRow("photos/summer/coast/the-long-walk-to-the-lighthouse.jpg", oneLine = true, onClick = {})
            }
        }
        Samples("As a switch, and with chips below", wide = true) {
            var on by held(true)
            Part("As a switch") { ListRow("Show finished", toggle = Toggle(on) { on = it }) }
            Part("With a chip below") {
                ListRow("Paint the fence", below = { Chip("Saturday", {}, icon = "calendar") }, onClick = {})
            }
        }
        Samples("Value, switch, control", wide = true) {
            var on by held(true)
            Part("A setting with a value") { SettingsRow("Language", value = "English", onClick = {}) }
            DocsOnly {
                SettingsRow("Backup", hint = "Every night on Wi-Fi", toggle = Toggle(on) { on = it })
                SettingsRow("Off", toggle = Toggle(false, enabled = false) {})
            }
            Part("A setting with a button") {
                SettingsRow("Storage", hint = "212 MB in use") { Button("Clear", {}) }
            }
        }
    },
    Page("Property chip", "PropChip", "PropPanel", "DoneRing") {
        Sample("In a row", wide = true) {
            ListRow("Night train to the coast", below = {
                PropChip("Booked", icon = "mark-done", tint = palette.ok)
                PropChip("Lofoten", icon = "hexagon")
            })
        }
        Samples("Progress", side = true) {
            listOf("0 of 4" to 0f, "1 of 4" to 0.25f, "4 of 4" to 1f).forEach { (words, done) ->
                Part(words) { PropChip(words, done = done) }
            }
        }
        Sample("Ring") { DoneRing(0.5f) }
        Sample("On a page") {
            PropPanel(onAdd = {}) {
                PropChip("Booked", icon = "mark-done", tint = palette.ok, onClick = {})
                PropChip("Day", icon = "calendar", set = false, onClick = {})
            }
        }
    },
    Page("Round card", "RoundCard", "RoundRow", "RoundChip") {
        Sample("Options", wide = true) {
            var weekends by held(true)
            RoundCard {
                RoundRow("Grouping", value = "Day", line = false, onClick = {})
                RoundRow("Show weekends", on = weekends, onToggle = { weekends = it })
            }
        }
        Samples("Chips", side = true) {
            Part("On") { RoundChip("Time", true, {}) }
            Part("Off") { RoundChip("Place", false, {}) }
        }
    },
    Page("Swipe row", "SwipeRow", "DragSwipeRow", "SwipeLabel") {
        Sample("Swipe to either side", wide = true) {
            var last by held("Swipe me")
            SwipeRow(
                SwipeAction("Finish", "check") { last = "Finished" },
                SwipeAction("Later", "calendar") { last = "Moved" }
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
    },
    Page("Pull to refresh", "PullToRefresh") {
        Sample("Refreshing", wide = true) {
            PullToRefresh(true, {}, Modifier.fillMaxWidth().height(FRAME / 2)) {
                ListRow("Garden plan", "Changed today")
            }
        }
    },
    Page("Load more", "ShowAll", "MoreRow", "LoadMore") {
        Samples("A shortened list", wide = true) {
            Part("The rest of a list") { ShowAll(24, {}) }
            Part("Words of your own") { MoreRow("Show 5 more", {}) }
        }
        Samples("The end of a list", wide = true) {
            Part("The next part of a long list") { LoadMore({}) }
            Part("Loading") { LoadMore({}, loading = true) }
            Part("With an error") { LoadMore({}, error = "No connection") }
        }
    },
    Page("Tree", "Tree") {
        Sample("Folders", wide = true) {
            var open by held(setOf("home", "bills"))
            var at by held("plan")
            Tree(FILES, open, { open = it }, { at = it }, selected = at)
        }
    },
    Page("Avatar", "Avatar", "AvatarGroup") {
        Samples("Sizes", side = true) {
            Part("Small") { Avatar("Noor Lind", size = AvatarSize.Sm) }
            Part("Medium") { Avatar("Noor Lind", size = AvatarSize.Md) }
            Part("Large") { Avatar("Noor Lind", size = AvatarSize.Lg) }
        }
        Samples("With a picture, one name", side = true) {
            Part("With a picture") { Avatar("Sam Berg", image = Portrait(palette.hueTeal, palette.raised)) }
            Part("One name") { Avatar("Sam") }
        }
        Samples("Groups") {
            Part("Three people") { AvatarGroup(listOf("Noor Lind", "Sam Berg", "Kai Holm")) }
            Part("More than fit") {
                AvatarGroup(listOf("Noor Lind", "Sam Berg", "Kai Holm", "Ada Vik", "Bo Dahl", "Liv Moe"))
            }
        }
    },
    Page("Stat tile", "StatTile") {
        Samples("Changes", gap = Tokens.sp12, side = true, align = Alignment.Top) {
            Part("Up") { StatTile("Steps", "8 214", change = statChange(8214.0, 7600.0)) }
            Part("Down") { StatTile("Sleep", "6 h 10 min", change = statChange(370.0, 430.0)) }
            Part("With a note") { StatTile("Water", "1.5 l", note = "Goal 2 l") }
            Part("A gain") { StatTile("Balance", "+320 kr", tone = StatTone.Gain) }
        }
    },
    Page("Key-value list", "KeyValueList") {
        Sample("Facts", wide = true) {
            KeyValueList(
                listOf(
                    KeyValueItem("Created", "12 March 2026"),
                    KeyValueItem("Saved this month", "+320 kr", KeyValueTone.Gain),
                    KeyValueItem("Spent more on food", "-140 kr", KeyValueTone.Loss),
                    KeyValueItem("Place", "None", KeyValueTone.Muted),
                    KeyValueItem("Address", "The yellow house behind the old school, second door on the left")
                )
            )
        }
    },
    Page("Table", "Table") {
        val columns = listOf(
            TableColumn("Plant", 2f),
            TableColumn("Bed"),
            TableColumn("Count", align = ColumnAlign.End)
        )
        Sample("Rows") {
            Table(
                columns,
                listOf(listOf("Tomato", "A", "12"), listOf("Sweet pea, climbing", "B", "8"), listOf("Kale", "A", "104"))
            )
        }
        Sample("Empty") { Table(columns, emptyList(), empty = "Nothing planted") }
    },
    chartsPage,
    Page("Meter", "Meter") {
        Samples("Below, near and at the limit", gap = Tokens.sp8) {
            Part("Below the limit") { Meter("Storage", 42.0, meta = "4.2 of 10 GB") }
            Part("Near the limit, with a mark") { Meter("Photos", 94.0, mark = 60.0) }
            Part("Over the limit") { Meter("Budget", 520.0, limit = 500.0, amount = "520 kr") }
        }
    },
    Page("Timeline", "TimelineRow", "RailRow") {
        Sample("A day", wide = true) {
            TimelineRow("09:00", "Breakfast", icon = "home")
            TimelineRow("11:30", "Walk to the lighthouse", meta = "Bring water", selected = true, onClick = {})
            TimelineRow("16:00", "Train home", last = true)
        }
        Sample("Steps") {
            Column {
                RailRow(palette.ok, null, "Done") { RailText("Picked the colours") }
                RailRow(palette.hueSky, palette.hueSky, "Running") {
                    RailText("Painting the fence")
                    Text("Two boards left", role = TextRole.Meta)
                }
                RailRow(palette.borderStrong, null, "Not started") { RailText("Clean the brushes") }
            }
        }
    },
    Page("Text", "Text", "Heading", "OneLine", "ContentColor", "SlotText") {
        Samples("Roles") {
            TextRole.entries.dropLast(1).forEach {
                Part(it.name) { Text(words("Water the tomatoes", it.size()), role = it) }
            }
            DocsOnly { Text(TextRole.Reading.size(), role = TextRole.Reading) }
        }
        Samples("Tones") {
            DocsOnly { Text("Garden plan") }
            Part("Muted") { Text("Changed today", tone = TextTone.Muted) }
            Part("Danger") { Text("The backup failed", tone = TextTone.Danger) }
            Part("Ok") { Text("All notes are saved", tone = TextTone.Ok) }
        }
        Sample("With spans", "With a coloured word") {
            Text(
                buildAnnotatedString {
                    append("Water the ")
                    withStyle(SpanStyle(color = palette.accent)) { append("tomatoes") }
                    append(" today")
                }
            )
        }
        Samples("Levels") {
            Part("Large title") { Heading("Garden plan", role = HeadingRole.LargeTitle) }
            Part("Title") { Heading("Garden plan", role = HeadingRole.Title) }
            Part("Headline") { Heading("Garden plan", role = HeadingRole.Headline) }
            Part("Section") { Heading("Garden plan", role = HeadingRole.Section) }
        }
        Sample("Tap to unfold") { OneLine(LONG) }
        Sample("Icons and text take the colour") {
            ContentColor(palette.accent) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    TileworkIcon("heart")
                    SlotText("Saved")
                }
            }
        }
    },
    Page("Markdown", "Markdown", "FoundText") {
        Sample("Every part") { Markdown(ARTICLE) }
        Sample("What a search found") {
            FoundText(AnnotatedString("Water the tomatoes on Friday\nBuy new pots"), Found("tomatoes"))
        }
        Sample("Reading style") { Markdown("The garden was quiet when we came back.", reading = true) }
    },
    Page("Code block", "CodeBlock") {
        Sample("With a language") { CodeBlock("fun water(pots: Int) = pots * 2", lang = "kotlin") }
        Sample("Without a language") {
            CodeBlock("copy photos/summer/coast to the album of the garden club")
        }
    },
    Page("Icon", "TileworkIcon", "FileIcon") {
        Samples("Sizes", side = true) {
            Part("Small") { TileworkIcon("calendar", size = Tokens.iconSm) }
            Part("Medium") { TileworkIcon("calendar", size = Tokens.icon) }
            Part("Large") { TileworkIcon("calendar", size = Tokens.iconMd) }
        }
        Sample("Some of the icons") { Side { ICONS.forEach { TileworkIcon(it, size = Tokens.iconMd) } } }
        Sample("Marks") { Side { MARKS.forEach { TileworkIcon(it, size = Tokens.iconMd) } } }
        Sample("Files and folders") {
            Side {
                FileIcon("docs", folder = true, size = Tokens.iconMd)
                FileIcon("src", folder = true, open = true, size = Tokens.iconMd)
                FILE_NAMES.forEach { FileIcon(it, size = Tokens.iconMd) }
            }
        }
    },
    Page("Carousel", "Carousel") {
        Sample("Three pages") { Carousel(TIPS.size) { i -> Panel(Modifier.fillMaxWidth()) { Text(TIPS[i]) } } }
    },
)

private val TIPS = listOf("Pin a note to keep it on top.", "Swipe a note to delete it.", "Share a list with a friend.")

private fun TextRole.size() = "$name, ${textStyle(this).fontSize.value.toInt()} sp"

/** A head and shoulders in place of a photo. */
private class Portrait(private val back: Color, private val person: Color) : Painter() {
    override val intrinsicSize = Size.Unspecified

    override fun DrawScope.onDraw() {
        drawRect(back)
        drawCircle(person, size.width * HEAD, Offset(size.width / 2, size.height * FACE))
        drawCircle(person, size.width * BODY, Offset(size.width / 2, size.height * 1.05f))
    }
}

private const val HEAD = 0.18f
private const val FACE = 0.38f
private const val BODY = 0.38f

@Composable
private fun SwipeBack(start: Boolean) = if (start) {
    SwipeLabel(palette.okContainer, icon = "check", text = "Finish", tint = palette.onOkContainer, start = true)
} else {
    SwipeLabel(palette.errContainer, icon = "trash", text = "Delete", tint = palette.onErrContainer)
}

@Composable
private fun RailText(text: String) = Box(Modifier.height(railRowH), Alignment.CenterStart) { Text(text) }

private val FILE_NAMES = listOf(
    "garden.kt", "main.py", "page.html", "list.json", "photo.png", "map.pdf", "notes.md", "photos.zip", "other"
)

private val MARKS = listOf(
    "mark-dashed",
    "mark-empty",
    "mark-working",
    "mark-half",
    "mark-question",
    "mark-done",
    "mark-failed",
    "mark-minus",
    "mark-dot",
    "hexagon",
    "hexagon-quarter",
    "hexagon-half",
    "hexagon-most",
    "hexagon-done",
    "panels"
)
