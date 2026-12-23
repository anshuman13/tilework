package io.github.anshuman13.tilework.gallery

import androidx.activity.ComponentActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.test.espresso.IdlingPolicies
import com.github.takahirom.roborazzi.ExperimentalRoborazziApi
import com.github.takahirom.roborazzi.captureScreenRoboImage
import io.github.anshuman13.tilework.ThemeMode
import io.github.anshuman13.tilework.TileworkTheme
import io.github.anshuman13.tilework.palette
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.ParameterizedRobolectricTestRunner
import org.robolectric.ParameterizedRobolectricTestRunner.Parameters
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.awt.Color
import java.awt.image.BufferedImage
import java.io.File
import java.util.concurrent.TimeUnit
import javax.imageio.ImageIO

private const val MARGIN = 32
private val DOCS = File("../docs/components")
private val PICTURE = Regex("""images/([a-z0-9-]+)-light\.png""")

/** The name of a sample as a part of a file name: "With an icon" is `with-an-icon`. */
private fun slug(name: String) = name.lowercase().replace(Regex("[^a-z0-9]+"), "-").trim('-')

/**
 * The pictures of docs/components: `images/<page>-<sample>-light.png` in a page there is the sample of that name on a
 * page of the gallery that shows one of the page's `names`. Recording writes them, `-PcomparePictures` compares them.
 */
@OptIn(ExperimentalRoborazziApi::class)
@RunWith(ParameterizedRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class DocPicturesTest(private val look: String) {
    private class Shot(val file: String, val pages: List<Page>, val sample: String)

    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    private var shown by mutableStateOf<Pair<Page, String>?>(null)

    @Before fun impatient() = IdlingPolicies.setMasterPolicyTimeout(10, TimeUnit.SECONDS)

    private fun shots() = DOCS.listFiles { file -> file.extension == "md" }.orEmpty().sorted().flatMap { file ->
        val page = file.nameWithoutExtension
        val text = file.readText()
        val names = text.substringAfter("\nnames: [").substringBefore("]").split(", ")
        PICTURE.findAll(text).map { it.groupValues[1] }.distinct().map { name ->
            Shot(
                name,
                GROUPS.flatMap { it.pages }.filter { it.covers.any(names::contains) },
                name.removePrefix("$page-")
            )
        }
    }

    // A sample has no list of its own, so its name is looked up in the code of the gallery.
    private val samples = File("src/main/kotlin").walkTopDown().filter { it.extension == "kt" }
        .flatMap { file -> Regex("""\b(?:Sample|Fields|Opener)\(\s*"([^"]+)"""").findAll(file.readText()) }
        .map { it.groupValues[1] }.toSet().groupBy(::slug)

    @Test
    @Config(sdk = [34], qualifiers = "w393dp-h760dp-xhdpi")
    fun draw() {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            TileworkTheme(mode = if (look == "dark") ThemeMode.Dark else ThemeMode.Light) {
                Box(Modifier.fillMaxSize().background(palette.bg)) {
                    shown?.let { (page, sample) ->
                        CompositionLocalProvider(LocalPictured provides sample) {
                            key(page, sample) { PageBody(page) }
                        }
                    }
                }
            }
        }
        val missing = shots().filterNot { shot ->
            shot.pages.any { page -> samples[shot.sample].orEmpty().any { drew(page, it, shot.file) } }
        }
        assertEquals("No sample for these pictures", emptyList<String>(), missing.map { it.file })
    }

    private fun drew(page: Page, sample: String, name: String): Boolean {
        shown = null
        rule.settle()
        shown = page to sample
        rule.settle()
        if (page.name == "Markdown") repeat(10) { Thread.sleep(50).also { rule.settle() } }
        rule.onAllNodes(hasTestTag(OPENER)).run {
            if (fetchSemanticsNodes().isNotEmpty()) get(0).performClick()
        }
        rule.onAllNodes(hasTestTag(HOLDER)).run {
            if (fetchSemanticsNodes().isNotEmpty()) get(0).performTouchInput { longClick() }
        }
        rule.settle()
        val shot = File("build/docs/$name-$look.png")
        captureScreenRoboImage(shot.path)
        if (System.getProperty("roborazzi.test.record") != "true") return true
        val image = trimmed(ImageIO.read(shot))
        if (image != null) keep(DOCS.resolve("images/${shot.name}"), image)
        return image != null
    }

    private fun keep(committed: File, image: BufferedImage) {
        if (System.getProperty("comparePictures") == "true") {
            compare(committed, image)
        } else {
            ImageIO.write(image, "png", committed.also { it.parentFile?.mkdirs() })
        }
    }

    /** With the same empty margin above and below what is drawn; null when nothing is. */
    private fun trimmed(image: BufferedImage): BufferedImage? {
        val drawn = (0 until image.height).filter { y ->
            (1 until image.width).any { image.getRGB(it, y) != image.getRGB(0, y) }
        }
        if (drawn.isEmpty()) return null
        val top = drawn.first()
        val height = drawn.last() - top + 1
        val part = BufferedImage(image.width, height + 2 * MARGIN, BufferedImage.TYPE_INT_RGB)
        part.createGraphics().run {
            color = Color(image.getRGB(0, (top - 1).coerceAtLeast(0)))
            fillRect(0, 0, part.width, part.height)
            drawImage(image.getSubimage(0, top, image.width, height), 0, MARGIN, null)
            dispose()
        }
        return part
    }

    companion object {
        @JvmStatic
        @Parameters(name = "{0}")
        fun looks() = listOf(arrayOf<Any>("light"), arrayOf<Any>("dark"))
    }
}
