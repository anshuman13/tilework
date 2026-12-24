package io.github.anshuman13.tilework.sample

import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import com.github.takahirom.roborazzi.ExperimentalRoborazziApi
import com.github.takahirom.roborazzi.captureScreenRoboImage
import io.github.anshuman13.tilework.Contrast
import io.github.anshuman13.tilework.ThemeMode
import io.github.anshuman13.tilework.TileworkTheme
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.ParameterizedRobolectricTestRunner
import org.robolectric.ParameterizedRobolectricTestRunner.Parameters
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.awt.image.BufferedImage
import java.io.File
import java.time.LocalDate
import javax.imageio.ImageIO

private const val GAP = 24

@OptIn(ExperimentalRoborazziApi::class)
@RunWith(ParameterizedRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [34], qualifiers = "w393dp-h800dp-hdpi")
class SampleTest(private val mode: ThemeMode) {
    @get:Rule val rule = createAndroidComposeRule<ComponentActivity>()

    private val shots = mutableListOf<File>()

    @Test fun coloursAreReadable() =
        assertEquals(emptyList<Any>(), Contrast.check(if (mode == ThemeMode.Dark) NotesDark else NotesLight))

    @Test fun draw() {
        var round by mutableStateOf(0)
        rule.setContent {
            TileworkTheme(NotesDark, NotesLight, mode) { key(round) { NotesApp(LocalDate.of(2027, 3, 11)) } }
        }
        shot("list")
        rule.onNodeWithText("Week").performClick()
        shot("week")
        round++
        rule.onNodeWithText("Bread that worked").performClick()
        shot("sheet")
        round++
        rule.onNodeWithContentDescription("New note").performClick()
        shot("form")
        join()
    }

    private fun shot(name: String) {
        rule.waitForIdle()
        captureScreenRoboImage(File("build/shots/$mode-$name.png").also { shots += it }.path)
    }

    private fun join() {
        if (System.getProperty("roborazzi.test.record") != "true") return
        val images = shots.map { ImageIO.read(it) }
        val sheet =
            BufferedImage(images.sumOf { it.width + GAP } - GAP, images.maxOf { it.height }, BufferedImage.TYPE_INT_RGB)
        images.fold(0) { x, image ->
            sheet.graphics.drawImage(image, x, 0, null)
            x + image.width + GAP
        }
        ImageIO.write(sheet, "png", File("pictures").apply { mkdirs() }.resolve("${mode.name.lowercase()}.png"))
    }

    companion object {
        @JvmStatic
        @Parameters(name = "{0}")
        fun modes() = listOf(ThemeMode.Light, ThemeMode.Dark)
    }
}
