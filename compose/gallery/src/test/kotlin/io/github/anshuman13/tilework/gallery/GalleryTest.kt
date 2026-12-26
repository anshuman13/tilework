package io.github.anshuman13.tilework.gallery

import androidx.activity.ComponentActivity
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasScrollToKeyAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToKey
import androidx.compose.ui.test.performTextInput
import androidx.test.espresso.IdlingPolicies
import com.github.takahirom.roborazzi.ExperimentalRoborazziApi
import com.github.takahirom.roborazzi.captureScreenRoboImage
import io.github.anshuman13.tilework.Contrast
import io.github.anshuman13.tilework.colors.Themes
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.io.File
import java.util.concurrent.TimeUnit
import javax.imageio.ImageIO

private val COMPONENT = Regex("""@Composable\s+public fun (?:<[^>]+> )?([A-Z]\w*)\(""")

private const val PHONE = "w390dp-h844dp"

@OptIn(ExperimentalRoborazziApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [34], qualifiers = "$PHONE-notnight-xhdpi")
class GalleryTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    @Before fun impatient() = IdlingPolicies.setMasterPolicyTimeout(10, TimeUnit.SECONDS)

    @Before fun still() = holdStill()

    private fun open() {
        rule.mainClock.autoAdvance = false
        rule.setContent { Gallery() }
        rule.settle()
    }

    private fun tap(node: SemanticsNodeInteraction) {
        node.performClick()
        rule.settle()
    }

    private fun search(words: String) {
        rule.onNode(hasSetTextAction()).performTextInput(words)
        rule.settle()
    }

    private val components = kotlin(File("../tilework/src/main/kotlin"))
        .flatMap { file -> COMPONENT.findAll(file).map { it.groupValues[1] } }.toSet()
    private val pages = GROUPS.flatMap { it.pages }
    private val covered = pages.flatMap { it.covers.toList() }

    private fun kotlin(dir: File) = dir.walkTopDown().filter { it.extension == "kt" }.map { it.readText() }.toList()

    @Test fun everyComponentHasAPage() {
        assertTrue("Too few components found: $components", components.size > 80)
        assertEquals("Public components without a page", emptySet<String>(), components - covered.toSet())
        assertEquals("Pages for something that is gone", emptySet<String>(), covered.toSet() - components)
        assertEquals("On two pages", emptySet<String>(), covered.groupBy { it }.filterValues { it.size > 1 }.keys)
    }

    @Test fun everyPageDrawsWhatItNames() {
        val code = kotlin(File("src/main/kotlin")).joinToString("\n")
        val unused = covered.filterNot { Regex("""(?<!fun )\b$it(\(| \{)""").containsMatchIn(code) }
        assertEquals(emptyList<String>(), unused)
    }

    @Test fun themesAreReadable() = Themes.all.forEach {
        assertEquals("${it.name}, dark", emptyList<Any>(), Contrast.check(it.dark))
        assertEquals("${it.name}, light", emptyList<Any>(), Contrast.check(it.light))
    }

    @Test fun homeHasTheGroupsOfTheDocs() {
        val docs = File("../docs/components")
        val listed = Regex(""""([a-z-]+)"""").findAll(docs.resolve("index.json").readText()).map { it.groupValues[1] }
        val expected = listed.map { name ->
            val text = docs.resolve("$name.md").readText()
            fun field(key: String) = text.substringAfter("\n$key: ").substringBefore("\n")
            field("group") to field("title")
        }.toList()
        assertEquals(expected, GROUPS.flatMap { group -> group.pages.map { group.name to it.title } })
    }

    @Test fun everyLineOpensItsPage() {
        open()
        for (page in pages) {
            val line = hasText(page.title) and hasClickAction() and !hasSetTextAction()
            rule.onNode(hasScrollToKeyAction()).performScrollToKey(page.title)
            rule.settle()
            tap(rule.onNode(line))
            assertEquals(page.title, 0, rule.onAllNodes(hasText("Tilework")).fetchSemanticsNodes().size)
            rule.runOnUiThread { rule.activity.onBackPressedDispatcher.onBackPressed() }
            rule.settle()
            rule.onNodeWithText("Tilework").assertIsDisplayed()
        }
    }

    @Test fun searchFindsTitlesAndCodeNames() {
        open()
        search("iconbtn")
        rule.onNodeWithText("Icon button").assertIsDisplayed()
        rule.onNodeWithText("Floating button").assertDoesNotExist()
        rule.onNodeWithText("Input").assertDoesNotExist()
    }

    @Test fun emptySearchCanBeCleared() {
        open()
        search("calendar")
        rule.onNodeWithText("No component matches").assertIsDisplayed()
        tap(rule.onNodeWithText("Clear the search"))
        rule.onNodeWithText("Actions").assertIsDisplayed()
    }

    @Test fun themeStaysPicked() {
        open()
        tap(rule.onNodeWithContentDescription("Theme"))
        rule.onNodeWithText("Violet").assertIsSelected()
        tap(rule.onNodeWithText("Teal"))
        tap(rule.onNodeWithText("Dark"))
        tap(rule.onNodeWithContentDescription("Back"))
        rule.onNodeWithText("Tilework").assertIsDisplayed()
        tap(rule.onNodeWithContentDescription("Theme"))
        rule.onNodeWithText("Teal").assertIsSelected()
        rule.onNodeWithText("Violet").assertIsNotSelected()
        rule.onNodeWithText("Dark").assertIsSelected()
    }

    @Test fun themesFitTheLargestText() {
        RuntimeEnvironment.setFontScale(2f)
        open()
        tap(rule.onNodeWithContentDescription("Theme"))
        Themes.all.forEach {
            rule.onNode(hasScrollToKeyAction()).performScrollToKey(it.id)
            rule.onNodeWithText(it.name).assertIsDisplayed()
        }
        captureScreenRoboImage("build/large/theme.png")
    }

    @Test fun lightPictures() = pictures("light")

    @Test
    @Config(sdk = [34], qualifiers = "$PHONE-night-xhdpi")
    fun darkPictures() = pictures("dark")

    private fun pictures(look: String) {
        open()
        keep("home-$look.png")
        tap(rule.onNodeWithText("Button"))
        keep("button-$look.png")
        tap(rule.onNodeWithContentDescription("Back"))
        tap(rule.onNodeWithContentDescription("Theme"))
        keep("theme-$look.png")
        tap(rule.onNodeWithContentDescription("Back"))
        search("calendar")
        keep("home-empty-$look.png")
    }

    private fun keep(name: String) {
        rule.settle()
        val shot = File("build/home/$name")
        captureScreenRoboImage(shot.path)
        if (System.getProperty("roborazzi.test.record") != "true") return
        val committed = File("pictures", name)
        if (System.getProperty("comparePictures") == "true") {
            compare(committed, ImageIO.read(shot))
        } else {
            shot.copyTo(committed, overwrite = true)
        }
    }
}
