package io.github.anshuman13.tilework.gallery

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Matrix
import androidx.activity.ComponentActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.test.espresso.IdlingPolicies
import io.github.anshuman13.tilework.AvatarGroup
import io.github.anshuman13.tilework.Badge
import io.github.anshuman13.tilework.BadgedIcon
import io.github.anshuman13.tilework.Banner
import io.github.anshuman13.tilework.BarChart
import io.github.anshuman13.tilework.BarRow
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonRow
import io.github.anshuman13.tilework.ChartPoint
import io.github.anshuman13.tilework.ChartSeries
import io.github.anshuman13.tilework.Chevron
import io.github.anshuman13.tilework.Chip
import io.github.anshuman13.tilework.ChipRow
import io.github.anshuman13.tilework.Choice
import io.github.anshuman13.tilework.CodeBlock
import io.github.anshuman13.tilework.CodeField
import io.github.anshuman13.tilework.ColumnAlign
import io.github.anshuman13.tilework.CurveChart
import io.github.anshuman13.tilework.CurveLine
import io.github.anshuman13.tilework.CurvePoint
import io.github.anshuman13.tilework.Dialog
import io.github.anshuman13.tilework.EmptyState
import io.github.anshuman13.tilework.FormSheet
import io.github.anshuman13.tilework.HeatLegend
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.KeyValueItem
import io.github.anshuman13.tilework.KeyValueList
import io.github.anshuman13.tilework.LineChart
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.Markdown
import io.github.anshuman13.tilework.MenuItem
import io.github.anshuman13.tilework.Meter
import io.github.anshuman13.tilework.NavBar
import io.github.anshuman13.tilework.PageHeader
import io.github.anshuman13.tilework.PairBars
import io.github.anshuman13.tilework.PairRow
import io.github.anshuman13.tilework.PercentRing
import io.github.anshuman13.tilework.RailItem
import io.github.anshuman13.tilework.RangeSlider
import io.github.anshuman13.tilework.SearchField
import io.github.anshuman13.tilework.SectionHeader
import io.github.anshuman13.tilework.SegmentedControl
import io.github.anshuman13.tilework.Select
import io.github.anshuman13.tilework.SettingsRow
import io.github.anshuman13.tilework.ShareBar
import io.github.anshuman13.tilework.ShareSlice
import io.github.anshuman13.tilework.Sheet
import io.github.anshuman13.tilework.Slider
import io.github.anshuman13.tilework.StatChange
import io.github.anshuman13.tilework.StatTile
import io.github.anshuman13.tilework.StatTone
import io.github.anshuman13.tilework.Step
import io.github.anshuman13.tilework.StepState
import io.github.anshuman13.tilework.Steps
import io.github.anshuman13.tilework.Table
import io.github.anshuman13.tilework.TableColumn
import io.github.anshuman13.tilework.TextDialog
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.TileworkTheme
import io.github.anshuman13.tilework.TimeDialog
import io.github.anshuman13.tilework.TimelineRow
import io.github.anshuman13.tilework.colors.DarkColors
import io.github.anshuman13.tilework.palette
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.util.concurrent.TimeUnit
import kotlin.math.abs

private const val LARGEST = 2f
private const val RTL = "ar-ldrtl-w360dp-h720dp-mdpi"

// How far the shade of two points may lie apart, and the share of them that may.
private const val INK = 64
private const val CLOSE = 0.0005f

/** What people meet who use the largest text, a language that reads from right to left, or TalkBack. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [34], qualifiers = "w360dp-h720dp-mdpi")
class ReachTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    @Before fun impatient() = IdlingPolicies.setMasterPolicyTimeout(10, TimeUnit.SECONDS)

    @Before fun still() = holdStill()

    private fun show(textSize: Float = 1f, content: @Composable () -> Unit) {
        RuntimeEnvironment.setFontScale(textSize)
        rule.setContent { TileworkTheme { content() } }
    }

    private val SemanticsNodeInteraction.place: Rect get() = fetchSemanticsNode().boundsInRoot
    private val middle get() = rule.onRoot().place.center.x

    /** The part of the screen in [area], as drawn. */
    private fun drawn(area: Rect): Bitmap {
        rule.waitForIdle()
        val window = rule.activity.window.decorView
        val whole = Bitmap.createBitmap(window.width, window.height, Bitmap.Config.ARGB_8888)
        rule.runOnUiThread { window.draw(Canvas(whole)) }
        return Bitmap.createBitmap(
            whole,
            area.left.toInt(),
            area.top.toInt(),
            area.width.toInt(),
            area.height.toInt()
        )
    }

    /** Draws the same twice, once for each reading direction. */
    private fun bothWays(content: @Composable () -> Unit) = show {
        Column {
            for (way in LayoutDirection.entries) {
                CompositionLocalProvider(LocalLayoutDirection provides way) {
                    Box(Modifier.testTag(way.name)) { content() }
                }
            }
        }
    }

    private fun drawn(way: LayoutDirection) = drawn(rule.onNodeWithTag(way.name).place)

    private fun Bitmap.mirrored() =
        Bitmap.createBitmap(this, 0, 0, width, height, Matrix().apply { setScale(-1f, 1f) }, false)

    private fun Bitmap.differs(other: Bitmap): Float {
        assertEquals(width to height, other.width to other.height)
        val apart = (0 until height).sumOf { y ->
            (0 until width).count { x -> abs(Color.red(getPixel(x, y)) - Color.red(other.getPixel(x, y))) > INK }
        }
        return apart / (width * height).toFloat()
    }

    private fun assertMirrored() {
        val (left, right) = drawn(LayoutDirection.Ltr) to drawn(LayoutDirection.Rtl)
        assertEquals(0f, left.mirrored().differs(right), CLOSE)
        assertTrue("The picture is the same from both sides", left.differs(right) > CLOSE)
    }

    @Test fun theArrowOfARowPointsOn() {
        bothWays { Chevron() }
        assertMirrored()
    }

    @Test fun theArrowOfAHeaderPointsBack() {
        bothWays { PageHeader("", onBack = {}) }
        assertMirrored()
    }

    @Test fun theArrowOfAFoldedGroupPointsToIt() {
        bothWays { SectionHeader("", open = false, onToggle = {}) }
        assertMirrored()
    }

    @Test
    @Config(qualifiers = RTL)
    fun aPageTurnsAround() {
        show { PageHeader("Notes", onBack = {}) }
        assertTrue(rule.onNodeWithContentDescription("Back").place.left > middle)
        assertTrue(rule.onNodeWithText("Notes").place.left > middle)
    }

    @Test fun theEdgeThatHidesMoreIsFaded() {
        bothWays { ChipRow { Box(Modifier.size(600.dp, 40.dp).background(palette.fg)) } }
        assertMirrored()
    }

    @Test fun barsStartAtTheirName() {
        bothWays { BarChart(listOf(BarRow("a", "", 4.0), BarRow("b", "", -2.0)), { "" }, "Savings", plain = true) }
        assertMirrored()
    }

    @Test
    @Config(qualifiers = RTL)
    fun theDaysOfAChartStandUnderTheirPoints() {
        val days = listOf(ChartPoint("2026-03-12", 1.0), ChartPoint("2026-03-21", 2.0))
        show { LineChart(listOf(ChartSeries("a", color = palette.fg, points = days)), { "" }, "Steps") }
        assertTrue(rule.onNodeWithText("12 Mar 2026").place.left < rule.onNodeWithText("21 Mar 2026").place.left)
    }

    /** The words look the same, and are not put in another order from right to left. */
    private fun assertSameWords(words: String) {
        val (left, right) = LayoutDirection.entries.map { way ->
            val inside = hasAnyAncestor(hasTestTag(way.name)) and hasText(words)
            drawn(rule.onNode(inside, useUnmergedTree = true).place)
        }
        assertEquals(0f, left.differs(right), CLOSE)
    }

    @Test fun codeReadsFromTheLeft() {
        bothWays { CodeBlock("fun water(pots: Int) {\n    pots * 2\n}", lang = "kotlin") }
        assertSameWords("fun water(pots: Int) {\n    pots * 2\n}")
    }

    @Test fun aNumberKeepsItsSignInFront() {
        bothWays {
            Column {
                StatTile("", "+320 kr", change = StatChange("-14.0%", StatTone.Loss))
                KeyValueList(listOf(KeyValueItem("", "-140 kr")))
                Badge("2 new")
                AvatarGroup(listOf("Noor", "Sam", "Kim"), max = 2)
            }
        }
        listOf("+320 kr", "-14.0%", "-140 kr", "2 new").forEach(::assertSameWords)
    }

    @Test
    @Config(qualifiers = RTL)
    fun theButtonsOfADialogStandApart() {
        show { TimeDialog("Start", 9, 30, "Set", "Cancel", { _, _ -> }, {}, {}) }
        val gap = rule.onNodeWithText("Cancel").place.left - rule.onNodeWithText("Set").place.right
        assertEquals(8f, gap, 1f)
    }

    @Test fun theButtonsOfADialogGoUnderEachOther() {
        show(LARGEST) {
            Dialog("Close it?", {}, actions = {
                Button("Keep writing", {})
                Button("Discard it all", {})
            })
        }
        assertTrue(rule.onNodeWithText("Keep writing").place.bottom <= rule.onNodeWithText("Discard it all").place.top)
    }

    @Test
    @Config(qualifiers = RTL)
    fun aShortCodeStandsOnTheSideOfItsLabel() {
        show { CodeField("7", {}, "Code", length = 4) }
        assertTrue(rule.onNode(hasText("7") and !hasSetTextAction(), useUnmergedTree = true).place.left > 100)
    }

    private fun laidOut(words: String): TextLayoutResult {
        val node = rule.onNodeWithText(words, useUnmergedTree = true).fetchSemanticsNode()
        val out = mutableListOf<TextLayoutResult>()
        node.config[SemanticsActions.GetTextLayoutResult].action?.invoke(out)
        return out.single()
    }

    /** No line of [words] is cut, and no word is broken in two. */
    private fun assertWhole(words: String) {
        val text = laidOut(words)
        assertFalse("$words is cut", text.isLineEllipsized(text.lineCount - 1) || text.multiParagraph.didExceedMaxLines)
        val inside = text.layoutInput.text.text
        val broken = (0 until text.lineCount - 1).map { text.getLineEnd(it) }.filter {
            inside[it - 1].isLetter() && inside[it].isLetter()
        }
        assertEquals("$words is broken inside a word", emptyList<Int>(), broken)
    }

    @Test fun aChipGrowsWithItsText() {
        show(LARGEST) { Chip("Shared", {}) }
        assertWhole("Shared")
        val chip = rule.onNodeWithText("Shared").place
        val text = rule.onNodeWithText("Shared", useUnmergedTree = true).place
        assertTrue("The chip is not higher than its text", chip.height >= text.height + 4)
    }

    @Test fun aLongButtonWraps() {
        show(LARGEST) { Button("Send the invitations again", {}) }
        assertWhole("Send the invitations again")
    }

    @Test fun buttonsGoBelowWhenTheyDoNotFit() {
        show(LARGEST) {
            ButtonRow { listOf("Cancel", "Archive", "Share").forEach { Button(it, {}, Modifier.weight(1f)) } }
        }
        listOf("Cancel", "Archive", "Share").forEach(::assertWhole)
        val (first, second, last) = listOf("Cancel", "Archive", "Share").map { rule.onNodeWithText(it).place }
        assertEquals(first.width, second.width, 1f)
        assertTrue(last.top >= first.bottom)
    }

    @Test fun segmentsThatDoNotFitGoUnderEachOther() {
        val sizes = listOf("Small", "Medium", "Large")
        show(LARGEST) { SegmentedControl(sizes.map { Choice(it, it) }, "Medium", {}, Modifier.padding(16.dp)) }
        sizes.forEach(::assertWhole)
        val places = sizes.map { rule.onNodeWithText(it).place }
        assertTrue(places[0].bottom <= places[1].top && places[1].bottom <= places[2].top)
        places.forEach { assertTrue("$it is too low", it.height >= 48) }
    }

    @Test fun segmentsThatFitStandSideBySide() {
        show { SegmentedControl(listOf(Choice("a", "List"), Choice("b", "Board")), "a", {}) }
        val (list, board) = listOf("List", "Board").map { rule.onNodeWithText(it).place }
        assertEquals(list.top, board.top, 0f)
        assertEquals(list.width, board.width, 1f)
    }

    @Test fun aTableKeepsItsWordsWhole() {
        val count = TableColumn("Count", align = ColumnAlign.End)
        val columns = listOf(TableColumn("Plant", 2f), TableColumn("Bed"), count)
        show(LARGEST) { Table(columns, listOf(listOf("Sweet pea, climbing", "B", "8")), Modifier.padding(16.dp)) }
        listOf("Plant", "Bed", "Count", "Sweet pea, climbing").forEach(::assertWhole)
    }

    @Test fun aLongValueKeepsTheWordsOfItsLabelWhole() {
        show(LARGEST) { KeyValueList(listOf(KeyValueItem("Address", "The yellow house behind the old school"))) }
        assertWhole("Address")
    }

    /** All that show stand clear of each other. */
    private fun assertApart(vararg words: String, least: Int) {
        val places = words.flatMap { word ->
            rule.onAllNodesWithText(word, useUnmergedTree = true).fetchSemanticsNodes()
                .filter { it.layoutInfo.isPlaced }.map { word to it.boundsInRoot }
        }
        assertTrue("Only ${places.map { it.first }} show", places.size >= least)
        for ((i, a) in places.withIndex()) {
            places.drop(i + 1).forEach { b -> assertFalse("$a lies on $b", a.second.deflate(1f).overlaps(b.second)) }
        }
    }

    @Test fun theNamesOfBarsAreWhole() {
        val rows = listOf("Tuesday", "Wednesday").map { BarRow(it, it, 4.0) }
        show(LARGEST) { BarChart(rows, { "$it" }, "Walks", Modifier.padding(16.dp)) }
        listOf("Tuesday", "Wednesday").forEach(::assertWhole)
    }

    @Test fun theLabelsUnderAChartStandApart() {
        val weeks = List(5) { "Week ${it + 1}" }
        val points = weeks.mapIndexed { i, week -> CurvePoint(week, listOf(i * 1.0, i * 1.1)) }
        val lines = listOf("Plan", "Done").map { CurveLine(it, DarkColors.fg) }
        show(LARGEST) { CurveChart(points, lines, { "$it" }, "Boxes", Modifier.padding(16.dp)) }
        assertApart(*weeks.toTypedArray(), least = 2)
        listOf("Week 1", "Week 5").forEach(::assertWhole)
        assertApart("Plan", "Done", least = 2)
    }

    @Test fun theLegendOfATreemapStandsApart() {
        show(LARGEST) { HeatLegend(Modifier.padding(16.dp)) }
        assertApart("-2%", "-1%", "0", "+1%", "+2%", least = 3)
    }

    @Test fun aRowOfBarsCanBeTapped() {
        val rows = listOf("January", "March").map { PairRow(it, it, listOf(4.0)) }
        show { PairBars(rows, listOf(CurveLine("Boxes", DarkColors.fg)), { "$it" }, "Boxes") }
        rows.forEach { assertTrue(rule.onNodeWithText(it.label).place.height >= 48) }
    }

    @Test fun aNumberInAListKeepsItsDot() {
        show(LARGEST) { Markdown("9. Fill the pots\n10. Water them") }
        rule.waitUntil { rule.onAllNodesWithText("10.").fetchSemanticsNodes().isNotEmpty() }
        assertEquals(1, laidOut("10.").lineCount)
        assertEquals(rule.onNodeWithText("Fill the pots").place.left, rule.onNodeWithText("Water them").place.left, 0f)
    }

    @Test fun aBadgeLeavesItsIconInSight() {
        show(LARGEST) {
            Box(Modifier.padding(40.dp)) { BadgedIcon({ Badge("3") }) { TileworkIcon("bell", "New") } }
        }
        val icon = rule.onNodeWithContentDescription("New", useUnmergedTree = true).place
        val badge = rule.onNodeWithText("3", useUnmergedTree = true).place
        assertTrue("$badge covers $icon", badge.left > icon.center.x)
    }

    @Test fun theNumberFitsInItsRing() {
        show(LARGEST) { PercentRing(100, DarkColors.fg, Modifier.testTag("ring")) }
        val number = rule.onNode(hasAnyAncestor(hasTestTag("ring")), useUnmergedTree = true).place
        assertTrue("$number", number.width < rule.onNodeWithTag("ring").place.width - 4)
    }

    @Test fun marksStandBesideTheFirstLine() {
        show(LARGEST) {
            Column {
                Banner("Saved", onDismiss = {})
                Steps(listOf(Step("Dig", StepState.Todo)))
            }
        }
        fun middle(words: String) = rule.onNodeWithText(words, useUnmergedTree = true).place.center.y
        assertEquals(middle("Saved"), rule.onNodeWithContentDescription("Dismiss").place.center.y, 3f)
        assertEquals(middle("Dig"), rule.onNodeWithContentDescription("Step 1", true).place.center.y, 3f)
    }

    @Test fun aLongValueLeavesRoomForItsName() {
        val long = "The yellow house behind the old school"
        show(LARGEST) {
            Column {
                SettingsRow("Place", value = long, onClick = {})
                Meter("Photos", 4.0, amount = long)
                MenuItem("Date", "", {}, value = long)
            }
        }
        listOf("Place", "Photos", "Date").forEach(::assertWhole)
    }

    @Test fun chipsBelowATitleGoOnTheNextLine() {
        val chips = listOf("Saturday", "Shared", "Garden")
        show(LARGEST) { ListRow("Paint", below = { chips.forEach { Chip(it, {}) } }) }
        chips.forEach(::assertWhole)
    }

    @Test fun fivePagesFitInTheBar() {
        val pages = listOf("Notes", "Calendar", "Garden", "Friends", "Settings")
        show(LARGEST) { NavBar(pages.map { RailItem(it, false, {}) { TileworkIcon("note") } }) }
        pages.forEach(::assertWhole)
    }

    private fun assertHeading(words: String) =
        rule.onNodeWithText(words).assert(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))

    @Test fun titlesAreHeadings() {
        val long = "Everything we want to plant along the south wall before the summer starts"
        show {
            Column {
                PageHeader("Notes")
                PageHeader(long)
            }
            FormSheet("New note", "Save", ready = true, changed = false, {}, {}) {}
        }
        listOf("Notes", long, "New note").forEach(::assertHeading)
    }

    @Test fun theTitleOfASheetIsAHeading() {
        show { Sheet({}, "Move to") {} }
        assertHeading("Move to")
    }

    @Test fun whatIsChosenIsSaid() {
        show {
            Column {
                Chip("Open", {}, on = true)
                IconBtn("star-full", "Favourite", {}, on = true)
                ListRow("Garden plan", selected = true, onClick = {})
                TimelineRow("09:00", "Breakfast", selected = true)
                MenuItem("Name", "", {}, checked = true)
                Chip("Done", {})
            }
        }
        listOf("Open", "Garden plan", "Breakfast", "Name").forEach { rule.onNodeWithText(it).assertIsSelected() }
        rule.onNodeWithContentDescription("Favourite").assertIsSelected()
        rule.onNodeWithText("Done").assert(SemanticsMatcher.keyNotDefined(SemanticsProperties.Selected))
    }

    @Test fun aGroupSaysThatItFolds() {
        show {
            Column {
                SectionHeader("Finished", open = true, onToggle = {})
                SectionHeader("Archived", open = false, onToggle = {})
            }
        }
        rule.onNodeWithText("Finished").assert(SemanticsMatcher.keyIsDefined(SemanticsActions.Collapse))
        rule.onNodeWithText("Archived").assert(SemanticsMatcher.keyIsDefined(SemanticsActions.Expand))
    }

    @Test fun aLabelIsReadOnce() {
        show {
            Column {
                Select(listOf(Choice("a", "Blue")), "a", {}, "Colour")
                CodeField("7", {}, "Code")
                Slider(0.4f, {}, "Volume")
                RangeSlider(0.2f..0.4f, {}, "Price")
            }
        }
        for (label in listOf("Colour", "Code", "Volume", "Price")) {
            rule.onNodeWithText(label).assertDoesNotExist()
            rule.onNodeWithContentDescription(label).assertExists()
        }
        val state = SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "20% - 40%")
        rule.onNodeWithContentDescription("Price").assert(state)
    }

    @Test fun aFilledFieldKeepsItsName() {
        // The caret of a field in a dialog never rests.
        rule.mainClock.autoAdvance = false
        var asking by mutableStateOf(false)
        show {
            SearchField("tomato", {}, "Search notes")
            if (asking) TextDialog("Rename note", "Garden plan", "Save", {}, {})
        }
        asking = true
        rule.settle()
        rule.onNode(hasSetTextAction() and hasText("tomato")).assert(hasContentDescription("Search notes"))
        rule.onNode(hasSetTextAction() and hasText("Garden plan")).assert(hasText("Rename note"))
    }

    @Test fun aValueIsReadWithItsName() {
        val parts = listOf(ShareSlice("a", "Rest", 1.0, 0.1), ShareSlice("b", "Work", 9.0, 0.9))
        show {
            Column {
                BarChart(listOf(BarRow("a", "Food", 4.0)), { "4 h" }, "Work")
                ShareBar("Time", parts, { "$it h" })
                Meter("Storage", 42.0, meta = "4.2 of 10 GB")
            }
        }
        rule.onNodeWithText("Food").assert(hasText("+4 h"))
        rule.onNodeWithText("Rest").assert(hasText("1.0 h") and hasText("10%"))
        rule.onNodeWithContentDescription("Storage 42%, 4.2 of 10 GB").assertExists()
    }

    @Test fun aHeadingInMarkdownIsAHeading() {
        show { Markdown("## Packing\n\nTwo bags.") }
        rule.waitUntil { rule.onAllNodesWithText("Packing").fetchSemanticsNodes().isNotEmpty() }
        assertHeading("Packing")
    }

    @Test fun anEmptyPageFitsOnALowScreen() {
        val hint = "What you write down shows here, newest first."
        show(LARGEST) {
            EmptyState("No notes yet", Modifier.height(340.dp).testTag("page"), hint, "note", small = false) {
                Button("Add note", {})
            }
        }
        assertTrue(rule.onNodeWithText("Add note").place.bottom <= rule.onNodeWithTag("page").place.bottom)
    }
}
