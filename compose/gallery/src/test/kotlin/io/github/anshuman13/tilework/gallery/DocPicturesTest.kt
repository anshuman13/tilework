package io.github.anshuman13.tilework.gallery

import androidx.activity.ComponentActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.currentComposer
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.reflect.getDeclaredComposableMethod
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.SemanticsNodeInteractionsProvider
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.test.espresso.IdlingPolicies
import com.github.takahirom.roborazzi.ExperimentalRoborazziApi
import com.github.takahirom.roborazzi.captureScreenRoboImage
import io.github.anshuman13.tilework.ThemeMode
import io.github.anshuman13.tilework.TileworkTheme
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.palette
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.ExternalResource
import org.junit.runner.RunWith
import org.robolectric.ParameterizedRobolectricTestRunner
import org.robolectric.ParameterizedRobolectricTestRunner.Parameters
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.awt.image.BufferedImage
import java.io.File
import java.util.concurrent.TimeUnit
import javax.imageio.ImageIO

private const val MARGIN = 32
private val DOCS = File("../docs/components")
private val PICTURE = Regex("""images/([a-z0-9-]+)-light\.png\)(?:\s+<!-- code: (\w+) -->)?""")
private val EXAMPLES = File("../tilework/src/samples/kotlin")
private val EXAMPLE = Regex("""internal fun (\w+Sample)\(\) \{\n([\s\S]*?)\n\}\n""")

/** Components with their own space at the sides, or that run from side to side. */
private val WIDE = Regex(
    """\b(ListRow|SettingsRow|Group|SectionHeader|PageHeader|CloseHeader|NavBar|NavRail|Tabs|Breadcrumbs|Accordion|""" +
        """Tree|ButtonRow|ChipRow|SearchField|Steps|TimelineRow|KeyValueList|SkeletonRows|SwipeRow|LoadMore|""" +
        """PageTitle|HintLine|FloatingBar|ActionBar|\w+Layout)\s*[({]"""
)

/** Pages with something over the full height, which are drawn on a low phone. */
private val LOW = setOf("app-scaffold", "form-sheet", "page-sheet", "side-drawer")

/** Pages whose example is a screen of its own, up to the edges. */
private val SCREENS = setOf("app-scaffold", "page-layout", "side-drawer")

/** What a finger does before the picture of this name is taken. */
private val TOUCHES = mapOf<String, SemanticsNodeInteractionsProvider.() -> Unit>(
    "combobox-open-list" to { onNodeWithText("Blue").performClick() },
    "filter-sheet-example" to { onNodeWithText("Filter").performClick() },
    "menu-behind-more" to { onNodeWithContentDescription("More").performClick() },
    "menu-in-a-row" to { onNodeWithContentDescription("More for Garden plan").performClick() },
    "picker-example" to { onNodeWithText("Booked").performClick() },
    "select-example" to { onNodeWithText("Garden").performClick() },
    "side-drawer-example" to { onNodeWithContentDescription("Menu").performClick() },
    "swipe-row-example" to { pull("Shopping for the weekend") },
    "swipe-row-more-than-one-action" to { pull("News from the garden club") },
    "swipe-row-an-action-on-each-side" to { pull("Water the lemon tree") },
    "toast-example" to { onNodeWithText("Delete the note").performClick() },
    "tooltip-example" to { onNodeWithContentDescription("Pin to the top").performTouchInput { longClick() } }
)

// The finger stays down, so the row does not spring back.
private fun SemanticsNodeInteractionsProvider.pull(row: String) = onNodeWithText(row).performTouchInput {
    down(centerRight)
    repeat(PULLS) { moveBy(Offset(-width * PULL, 0f)) }
}

private const val PULLS = 4
private const val PULL = 0.07f

/** The name of a sample as a part of a file name: "With an icon" is `with-an-icon`. */
private fun slug(name: String) = name.lowercase().replace(Regex("[^a-z0-9]+"), "-").trim('-')

/**
 * The pictures of docs/components. One right above an example is of that example, from the samples of the library. Any
 * other `images/<page>-<sample>-light.png` is the sample of that name on the page of the gallery with its title.
 * Recording writes them, `-PcomparePictures` compares them.
 */
@OptIn(ExperimentalRoborazziApi::class)
@RunWith(ParameterizedRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class DocPicturesTest(private val look: String) {
    private class Shot(val file: String, val page: String, val tries: List<@Composable () -> Unit>)

    @get:Rule(order = 0)
    val phone = object : ExternalResource() {
        // For an example with a theme of its own, which follows the phone.
        override fun before() = RuntimeEnvironment.setQualifiers(if (look == "dark") "+night" else "+notnight")
    }

    @get:Rule(order = 1)
    val rule = createAndroidComposeRule<ComponentActivity>()

    private var shown by mutableStateOf<(@Composable () -> Unit)?>(null)

    @Before fun impatient() = IdlingPolicies.setMasterPolicyTimeout(10, TimeUnit.SECONDS)

    @Before fun still() = holdStill()

    private val pages = GROUPS.flatMap { it.pages }.associateBy { it.title }

    private fun shots() = DOCS.listFiles { file -> file.extension == "md" }.orEmpty().sorted().flatMap { file ->
        val page = file.nameWithoutExtension
        val text = file.readText()
        val title = text.substringAfter("\ntitle: ").substringBefore("\n")
        PICTURE.findAll(text).distinctBy { it.groupValues[1] }.map { found ->
            val (name, example) = found.destructured
            val sample = name.removePrefix("$page-")
            val above = if (page in SCREENS) 0.dp else Tokens.sp24
            val tries = if (example.isEmpty()) inGallery(pages[title], sample) else listOf(example(example, above))
            Shot(name, page, tries)
        }
    }

    private fun inGallery(page: Page?, sample: String) = samples[sample].orEmpty().map { name ->
        @Composable { CompositionLocalProvider(LocalPictured provides name) { page?.let { PageBody(it) } } }
    }

    private val examples = EXAMPLES.walkTopDown().filter { it.extension == "kt" }.flatMap { file ->
        val holder = "io.github.anshuman13.tilework.samples.${file.nameWithoutExtension}Kt"
        EXAMPLE.findAll(file.readText()).map { it.groupValues[1] to (holder to it.groupValues[2]) }
    }.toMap()

    private fun example(name: String, above: Dp): @Composable () -> Unit {
        val (holder, code) = examples.getValue(name)
        val method = Class.forName(holder).getDeclaredComposableMethod(name)
        val side = if (WIDE.containsMatchIn(code)) 0.dp else Tokens.listPad
        return {
            Column(Modifier.fillMaxWidth().padding(side, above)) { method.invoke(currentComposer, null) }
        }
    }

    // A sample has no list of its own, so its name is looked up in the code of the gallery.
    private val samples = File("src/main/kotlin").walkTopDown().filter { it.extension == "kt" }
        .flatMap { file -> Regex("""\b(?:Samples?|Fields|Opener)\(\s*"([^"]+)"""").findAll(file.readText()) }
        .map { it.groupValues[1] }.toSet().groupBy(::slug)

    @Test
    @Config(sdk = [34], qualifiers = "w393dp-h760dp-xhdpi")
    fun draw() = draw(shots().filter { it.page !in LOW })

    @Test
    @Config(sdk = [34], qualifiers = "w393dp-h480dp-xhdpi")
    fun drawLow() = draw(shots().filter { it.page in LOW })

    private fun draw(shots: List<Shot>) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            TileworkTheme(mode = if (look == "dark") ThemeMode.Dark else ThemeMode.Light) {
                Box(Modifier.fillMaxSize().background(palette.bg)) { shown?.let { key(it) { it() } } }
            }
        }
        val missing = shots.filterNot { shot -> shot.tries.any { drew(it, shot) } }
        assertEquals("No sample for these pictures", emptyList<String>(), missing.map { it.file })
    }

    private fun drew(content: @Composable () -> Unit, shot: Shot): Boolean {
        shown = null
        rule.settle()
        shown = content
        rule.settle()
        if (shot.page == "markdown") repeat(10) { Thread.sleep(50).also { rule.settle() } }
        TOUCHES[shot.file]?.invoke(rule)
        rule.onAllNodes(hasTestTag(OPENER)).run {
            if (fetchSemanticsNodes().isNotEmpty()) get(0).performClick()
        }
        rule.onAllNodes(hasTestTag(HOLDER)).run {
            if (fetchSemanticsNodes().isNotEmpty()) get(0).performTouchInput { longClick() }
        }
        rule.settle()
        val file = File("build/docs/${shot.file}-$look.png")
        captureScreenRoboImage(file.path)
        if (shot.page == "swipe-row") rule.onRoot().performTouchInput { cancel() }
        if (System.getProperty("roborazzi.test.record") != "true") return true
        val image = trimmed(ImageIO.read(file))
        if (image != null) keep(DOCS.resolve("images/${file.name}"), image)
        return image != null
    }

    private fun keep(committed: File, image: BufferedImage) {
        if (System.getProperty("comparePictures") == "true") {
            compare(committed, image)
        } else {
            ImageIO.write(image, "png", committed.also { it.parentFile?.mkdirs() })
        }
    }

    /** What is drawn, with the same margin above and below, but not beyond the screen; null when nothing is. */
    private fun trimmed(image: BufferedImage): BufferedImage? {
        val rows = 0 until image.height
        val drawn = rows.filter { y -> (1 until image.width).any { image.getRGB(it, y) != image.getRGB(0, y) } }
        if (drawn.isEmpty()) return null
        val top = (edge(image, drawn.first(), -1) - MARGIN).coerceAtLeast(0)
        val bottom = (edge(image, drawn.last(), 1) + MARGIN).coerceAtMost(rows.last)
        val part = BufferedImage(image.width, bottom - top + 1, BufferedImage.TYPE_INT_RGB)
        part.createGraphics().run {
            drawImage(image, 0, -top, null)
            dispose()
        }
        return part
    }

    // A row or bar of one colour goes on beyond its text. A colour that reaches the end of the picture is the page's.
    private fun edge(image: BufferedImage, from: Int, step: Int): Int {
        val rows = 0 until image.height
        if (from + step !in rows) return from
        val fill = image.getRGB(0, from + step)
        var y = from + step
        while (y in rows && image.getRGB(0, y) == fill) y += step
        return if (y in rows) y - step else from
    }

    companion object {
        @JvmStatic
        @Parameters(name = "{0}")
        fun looks() = listOf(arrayOf<Any>("light"), arrayOf<Any>("dark"))
    }
}
