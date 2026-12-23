package io.github.anshuman13.tilework.gallery

import androidx.activity.ComponentActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.platform.WindowInfo
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.test.espresso.IdlingPolicies
import com.github.takahirom.roborazzi.ExperimentalRoborazziApi
import com.github.takahirom.roborazzi.captureRoboImage
import com.github.takahirom.roborazzi.captureScreenRoboImage
import io.github.anshuman13.tilework.PageHeader
import io.github.anshuman13.tilework.ThemeMode
import io.github.anshuman13.tilework.TileworkTheme
import io.github.anshuman13.tilework.palette
import org.junit.Rule
import org.junit.Test
import org.junit.rules.ExternalResource
import org.junit.runner.RunWith
import org.robolectric.ParameterizedRobolectricTestRunner
import org.robolectric.ParameterizedRobolectricTestRunner.Parameters
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.awt.Color
import java.awt.image.BufferedImage
import java.io.File
import java.util.concurrent.TimeUnit
import javax.imageio.ImageIO

private const val PAGE = "page"
private const val GAP = 24
private const val COLUMNS = 4
private val PHONE_HEIGHT = 760.dp
private const val LARGE_TEXT = 1.3f

/** The group whose picture shows what the pages open over themselves. */
private val OPENED = PageGroup("Opened", GROUPS.flatMap { it.pages })
private val SHEETS = GROUPS + OPENED

/**
 * One picture for each group in light and dark, in `pictures/`, and one with large text in `build/large/`. With
 * `-PcomparePictures` the first two are compared instead of written. Without `recordRoborazziDebug` every page is
 * still drawn, so a page that crashes fails here.
 */
@OptIn(ExperimentalRoborazziApi::class)
@RunWith(ParameterizedRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class PicturesTest(private val look: String, private val index: Int) {
    private val group = SHEETS[index]

    @get:Rule(order = 0)
    val scale = object : ExternalResource() {
        override fun before() {
            IdlingPolicies.setMasterPolicyTimeout(10, TimeUnit.SECONDS)
            holdStill()
            RuntimeEnvironment.setFontScale(if (look == "large") LARGE_TEXT else 1f)
            RuntimeEnvironment.setQualifiers(if (group == OPENED) "w393dp-h700dp-hdpi" else "w393dp-h4200dp-hdpi")
        }
    }

    @get:Rule(order = 1)
    val rule = createAndroidComposeRule<ComponentActivity>()

    private var page by mutableStateOf(group.pages.first())
    private var round by mutableStateOf(0)
    private val shots = mutableListOf<File>()

    @Test
    @Config(sdk = [34])
    fun draw() {
        // With the clock in hand, endless animations such as a spinner show in the picture.
        rule.mainClock.autoAdvance = false
        rule.setContent {
            TileworkTheme(mode = if (look == "dark") ThemeMode.Dark else ThemeMode.Light) {
                Box(Modifier.fillMaxSize().background(palette.bg)) {
                    Column(
                        Modifier.fillMaxWidth().wrapContentHeight(Alignment.Top).testTag(PAGE).background(palette.bg)
                    ) {
                        CompositionLocalProvider(LocalWindowInfo provides phoneWindow()) {
                            key(page, round) {
                                PageHeader(page.title)
                                PageBody(page)
                            }
                        }
                    }
                }
            }
        }
        for (next in group.pages) {
            page = next
            settle()
            // Markdown is parsed on another thread.
            if (next.title == "Markdown") {
                rule.waitUntil {
                    settle()
                    rule.onAllNodes(hasText("quiet", substring = true)).fetchSemanticsNodes().isNotEmpty() &&
                        rule.onAllNodes(hasText("window", substring = true)).fetchSemanticsNodes().isNotEmpty()
                }
            }
            if (group == OPENED) opened(next) else rule.onNodeWithTag(PAGE).captureRoboImage(shot(next.title))
        }
        join()
    }

    // An empty state looks at the height of the window, which is much taller here than a phone.
    @Composable
    private fun phoneWindow(): WindowInfo {
        val window = LocalWindowInfo.current
        val height = with(LocalDensity.current) { PHONE_HEIGHT.roundToPx() }
        return object : WindowInfo by window {
            override val containerSize = IntSize(window.containerSize.width, height)
        }
    }

    private fun settle() = rule.settle()

    private fun opened(next: Page) {
        rule.onAllNodes(hasTestTag(OPENER)).fetchSemanticsNodes().indices.forEach { i ->
            round++
            settle()
            // A button below the edge of the window cannot be tapped.
            rule.onAllNodes(hasTestTag(OPENER))[i].performSemanticsAction(SemanticsActions.OnClick)
            settle()
            captureScreenRoboImage(shot("${next.title}$i"))
        }
        if (rule.onAllNodes(hasTestTag(HOLDER)).fetchSemanticsNodes().isNotEmpty()) {
            rule.onNodeWithTag(HOLDER).performTouchInput { longClick() }
            settle()
            captureScreenRoboImage(shot(next.title))
        }
    }

    private fun shot(name: String) = File("build/shots/${group.name}-$look/$name.png").also { shots += it }.path

    private fun join() {
        if (System.getProperty("roborazzi.test.record") != "true") return
        val images = shots.map { ImageIO.read(it) }
        val heights = IntArray(COLUMNS)
        val spots = images.map { image ->
            val column = heights.indices.minBy { heights[it] }
            (column * (image.width + GAP) to heights[column]).also { heights[column] += image.height + GAP }
        }
        val width = COLUMNS * (images.first().width + GAP) - GAP
        val sheet = BufferedImage(width, heights.max() - GAP, BufferedImage.TYPE_INT_RGB)
        sheet.createGraphics().run {
            color = Color.GRAY
            fillRect(0, 0, sheet.width, sheet.height)
            images.zip(spots) { image, (x, y) -> drawImage(image, x, y, null) }
            dispose()
        }
        val name = "${group.name.lowercase().replace(' ', '-')}-$look.png"
        if (look != "large" && System.getProperty("comparePictures") == "true") {
            return compare(
                File("pictures", name),
                sheet
            )
        }
        val dir = File(if (look == "large") "build/large" else "pictures").apply { mkdirs() }
        ImageIO.write(sheet, "png", File(dir, name))
    }

    companion object {
        @JvmStatic
        @Parameters(name = "{0} {1}")
        fun looks() = listOf(
            "light",
            "dark",
            "large"
        ).flatMap { look -> SHEETS.indices.map { arrayOf<Any>(look, it) } }
    }
}
