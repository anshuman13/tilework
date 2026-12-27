package io.github.anshuman13.tilework.gallery

import androidx.activity.ComponentActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.dp
import androidx.test.espresso.IdlingPolicies
import com.github.takahirom.roborazzi.ExperimentalRoborazziApi
import com.github.takahirom.roborazzi.captureRoboImage
import com.github.takahirom.roborazzi.captureScreenRoboImage
import io.github.anshuman13.tilework.PageHeader
import io.github.anshuman13.tilework.ThemeMode
import io.github.anshuman13.tilework.TileworkTheme
import io.github.anshuman13.tilework.palette
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.ExternalResource
import org.junit.runner.RunWith
import org.robolectric.ParameterizedRobolectricTestRunner
import org.robolectric.ParameterizedRobolectricTestRunner.Parameters
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.util.concurrent.TimeUnit

private const val PAGE = "page"
private const val LARGEST_TEXT = 2f
private val LEAST_TOUCH = 48.dp
private const val SLACK = 1f
private val ICONS = '\uE000'..'\uF8FF'

// Samples that show what a cut text looks like; a tap or a long press shows all of it.
private val CUT_ON_PURPOSE = setOf(
    "Everything we want to plant along the south wall before the summer starts and the beds get too dry",
    "Everything we want to plant along the south wall before the summer starts",
    "photos/summer/coast/the-long-walk-to-the-lighthouse.jpg",
    "Home and garden"
)

// They share one pill of 44dp, so each takes the taps of its own half and no more.
private val TIGHT_ON_PURPOSE = setOf("Tabs" to "Filter", "Floating header" to "New bed", "Floating header" to "More")

// The button of the page that the open drawer lies over.
private val BEHIND_THE_DRAWER = "Side drawer" to "Open"

/**
 * Every page and what it opens on a phone of 360dp with the largest text, in both reading directions, light and dark.
 * No text may be cut or lie on another, and all that takes a tap has a name and 48dp. Recording puts the pictures in
 * `build/largest/`.
 */
@OptIn(ExperimentalRoborazziApi::class)
@RunWith(ParameterizedRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class LargestTextTest(private val look: String, private val opened: Boolean) {
    @get:Rule(order = 0)
    val phone = object : ExternalResource() {
        override fun before() {
            IdlingPolicies.setMasterPolicyTimeout(10, TimeUnit.SECONDS)
            holdStill()
            val way = if ("rtl" in look) "ar-ldrtl" else "en-ldltr"
            RuntimeEnvironment.setQualifiers("$way-w360dp-h${if (opened) 720 else 9000}dp-hdpi")
            RuntimeEnvironment.setFontScale(if ("usual" in look) 1f else LARGEST_TEXT)
        }
    }

    @get:Rule(order = 1)
    val rule = createAndroidComposeRule<ComponentActivity>()

    private var page by mutableStateOf(GROUPS.first().pages.first())
    private var round by mutableIntStateOf(0)
    private val found = mutableListOf<String>()

    @Test
    @Config(sdk = [34])
    fun everythingFits() {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            TileworkTheme(mode = if ("dark" in look) ThemeMode.Dark else ThemeMode.Light) {
                Box(Modifier.fillMaxSize().background(palette.bg)) {
                    Column(
                        Modifier.fillMaxWidth().wrapContentHeight(Alignment.Top).testTag(PAGE).background(palette.bg)
                    ) {
                        CompositionLocalProvider(LocalWindowInfo provides phoneWindow()) {
                            key(page, round) {
                                PageHeader(page.title, onBack = {})
                                PageBody(page)
                            }
                        }
                    }
                }
            }
        }
        for (next in GROUPS.flatMap { it.pages }) {
            page = next
            rule.settle()
            if (opened) open(next) else show(next)
        }
        assertEquals("", found.joinToString("\n"))
    }

    private fun show(next: Page) {
        if (next.title == "Markdown") {
            rule.waitUntil {
                rule.settle()
                rule.onAllNodes(hasText("quiet", substring = true)).fetchSemanticsNodes().isNotEmpty()
            }
        }
        rule.onNodeWithTag(PAGE).captureRoboImage("build/largest/$look/${next.title}.png")
        look(next.title)
    }

    private fun open(next: Page) {
        rule.onAllNodes(hasTestTag(OPENER)).fetchSemanticsNodes().indices.forEach { i ->
            round++
            rule.settle()
            rule.onAllNodes(hasTestTag(OPENER))[i].performSemanticsAction(SemanticsActions.OnClick)
            rule.settle()
            captureScreenRoboImage("build/largest/$look/${next.title}-$i.png")
            look("${next.title} $i")
        }
        if (rule.onAllNodes(hasTestTag(HOLDER)).fetchSemanticsNodes().isNotEmpty()) {
            rule.onNodeWithTag(HOLDER).performTouchInput { longClick() }
            rule.settle()
            captureScreenRoboImage("build/largest/$look/${next.title}-held.png")
            look("${next.title} held")
        }
    }

    private fun nodes(whole: Boolean) = rule.onAllNodes(SemanticsMatcher("any") { true }, useUnmergedTree = !whole)
        .fetchSemanticsNodes().filter { it.layoutInfo.isPlaced }

    private fun look(place: String) {
        // What lies behind a dialog or sheet cannot be reached.
        val top = nodes(whole = true).last().root
        val texts = nodes(whole = false).filter { it.root === top }
            .mapNotNull { node -> node.layout()?.let { node to it } }
        for ((node, text) in texts) lookAtText(place, node, text)
        texts.forEachIndexed { i, (a, _) ->
            texts.drop(i + 1).filter { (b, _) -> !a.holds(b) && over(a.boundsInRoot, b.boundsInRoot) }
                .forEach { (b, _) -> note(place, "\"${a.words()}\" lies on \"${b.words()}\"") }
        }
        val taps = nodes(whole = true).filter {
            it.root === top && SemanticsActions.OnClick in it.config && !it.boundsInRoot.isEmpty && !it.isLink() &&
                place to it.words() != BEHIND_THE_DRAWER
        }
        for (node in taps) lookAtTap(place, node, taps - node)
    }

    private fun lookAtText(place: String, node: SemanticsNode, text: TextLayoutResult) {
        val words = text.layoutInput.text.text
        if (words in CUT_ON_PURPOSE) return
        if (text.isCut() || node.isClipped()) note(place, "\"$words\" is cut")
        if (text.breaksAWord()) note(place, "\"$words\" is broken inside a word")
    }

    private fun lookAtTap(place: String, node: SemanticsNode, others: List<SemanticsNode>) {
        if (node.words().isBlank()) note(place, "no name at ${node.boundsInRoot}")
        val least = with(node.layoutInfo.density) { LEAST_TOUCH.toPx() } - SLACK
        if (minOf(node.size.width, node.size.height) >= least || place to node.words() in TIGHT_ON_PURPOSE) return
        // Compose widens a small one, but not into its neighbour.
        others.filter { !it.surrounds(node) && over(node.touchBoundsInRoot, it.touchBoundsInRoot) }
            .forEach { note(place, "\"${node.words()}\" is too small beside \"${it.words()}\"") }
    }

    private fun note(place: String, what: String) {
        found += "$look, $place: $what"
    }

    private fun SemanticsNode.surrounds(other: SemanticsNode) = boundsInRoot.inflate(SLACK).let {
        other.boundsInRoot.topLeft in it && other.boundsInRoot.bottomRight in it
    }

    private fun over(a: Rect, b: Rect) = !a.isEmpty && !b.isEmpty && a.deflate(SLACK).overlaps(b)

    private fun SemanticsNode.holds(other: SemanticsNode) = generateSequence(other) { it.parent }.any { it.id == id }

    // The text around a link reads it out.
    private fun SemanticsNode.isLink() = parent?.config?.getOrNull(SemanticsProperties.Text).orEmpty()
        .any { it.hasLinkAnnotations(0, it.length) }

    // Icons are letters of a font of their own.
    private fun SemanticsNode.layout(): TextLayoutResult? {
        val out = mutableListOf<TextLayoutResult>()
        config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action?.invoke(out)
        return out.firstOrNull()?.takeIf { text ->
            text.layoutInput.text.any { !it.isWhitespace() && it !in ICONS }
        }
    }

    private fun TextLayoutResult.isCut() = multiParagraph.didExceedMaxLines || isLineEllipsized(lineCount - 1) ||
        getLineBottom(lineCount - 1) > size.height + SLACK ||
        (0 until lineCount).any { getLineRight(it) - getLineLeft(it) > size.width + SLACK }

    private fun TextLayoutResult.breaksAWord() = layoutInput.text.text.let { words ->
        (0 until lineCount - 1).map { getLineEnd(it) }
            .any { words[it - 1].isLetterOrDigit() && words[it].isLetterOrDigit() }
    }

    // What scrolls may go on beyond the edge.
    private fun SemanticsNode.isClipped(): Boolean {
        val scrolls = generateSequence(this) { it.parent }.any {
            SemanticsProperties.HorizontalScrollAxisRange in it.config ||
                SemanticsProperties.VerticalScrollAxisRange in it.config
        }
        return !scrolls && (boundsInRoot.width < size.width - SLACK || boundsInRoot.height < size.height - SLACK)
    }

    private fun SemanticsNode.words() = config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()
        .plus(config.getOrNull(SemanticsProperties.Text).orEmpty().map { it.text })
        .plus(listOfNotNull(config.getOrNull(SemanticsProperties.EditableText)?.text)).joinToString(" ")

    companion object {
        @JvmStatic
        @Parameters(name = "{0} opened {1}")
        fun looks() = listOf("light", "dark", "light-rtl", "dark-rtl", "light-rtl-usual", "dark-rtl-usual")
            .flatMap { look -> listOf(false, true).map { arrayOf<Any>(look, it) } }
    }
}
