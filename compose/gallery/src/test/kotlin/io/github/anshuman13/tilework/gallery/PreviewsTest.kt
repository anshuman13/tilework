package io.github.anshuman13.tilework.gallery

import androidx.activity.ComponentActivity
import androidx.compose.runtime.currentComposer
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.reflect.ComposableMethod
import androidx.compose.runtime.reflect.getDeclaredComposableMethod
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import com.github.takahirom.roborazzi.ExperimentalRoborazziApi
import com.github.takahirom.roborazzi.captureScreenRoboImage
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import org.robolectric.shadows.ShadowLooper
import java.io.File

private const val SAMPLES = "io.github.anshuman13.tilework.samples"
private const val SETTLE_MS = 500L

/** Runs the examples of the documentation, so one that crashes fails. Recording puts them in `build/previews/`. */
@OptIn(ExperimentalRoborazziApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class PreviewsTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    private var shown by mutableStateOf<Pair<String, ComposableMethod>?>(null)

    private fun previews() = File("../tilework/src/samples/kotlin").walkTopDown()
        .filter { it.name.endsWith("Samples.kt") }
        .flatMap { file ->
            val holder = Class.forName("$SAMPLES.${file.nameWithoutExtension}Kt")
            Regex("""fun (\w+Preview)\(""").findAll(file.readText()).map { it.groupValues[1] }.map { name ->
                name to holder.getDeclaredComposableMethod(name).also { it.asMethod().isAccessible = true }
            }
        }.toList()

    @Test
    @Config(sdk = [34], qualifiers = "w393dp-h500dp-mdpi")
    fun everyExampleRuns() {
        val previews = previews()
        assertTrue("Too few examples found: ${previews.size}", previews.size > 80)
        rule.mainClock.autoAdvance = false
        rule.setContent { shown?.let { (name, method) -> key(name) { method.invoke(currentComposer, null) } } }
        for (next in previews) {
            shown = next
            repeat(2) {
                ShadowLooper.idleMainLooper()
                rule.mainClock.advanceTimeBy(SETTLE_MS)
            }
            ShadowLooper.idleMainLooper()
            captureScreenRoboImage(File("build/previews/${next.first}.png").path)
        }
    }
}
