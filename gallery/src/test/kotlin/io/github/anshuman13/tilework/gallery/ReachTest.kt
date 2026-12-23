package io.github.anshuman13.tilework.gallery

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import io.github.anshuman13.tilework.PageHeader
import io.github.anshuman13.tilework.TileworkTheme
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private const val RTL = "ar-ldrtl-w360dp-h720dp-mdpi"

/** What people meet who use the largest text, a language that reads from right to left, or TalkBack. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [34], qualifiers = "w360dp-h720dp-mdpi")
class ReachTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    @Before fun still() = holdStill()

    private fun show(textSize: Float = 1f, content: @Composable () -> Unit) {
        RuntimeEnvironment.setFontScale(textSize)
        rule.setContent { TileworkTheme { content() } }
    }

    private val SemanticsNodeInteraction.place: Rect get() = fetchSemanticsNode().boundsInRoot
    private val middle get() = rule.onRoot().place.center.x

    @Test
    @Config(qualifiers = RTL)
    fun aPageTurnsAround() {
        show { PageHeader("Notes", onBack = {}) }
        assertTrue(rule.onNodeWithContentDescription("Back").place.left > middle)
        assertTrue(rule.onNodeWithText("Notes").place.left > middle)
    }
}
