package io.github.anshuman13.tilework.gallery

import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import io.github.anshuman13.tilework.Choice
import io.github.anshuman13.tilework.Combobox
import io.github.anshuman13.tilework.TextField
import io.github.anshuman13.tilework.TileworkTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class FieldsTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    @Test fun aFieldKeepsFocusWhenItsErrorComesAndGoes() {
        var error by mutableStateOf<String?>(null)
        rule.setContent {
            TileworkTheme {
                Column {
                    // Without a finger on the screen, lost focus goes to the first field.
                    TextField("Sam", {})
                    TextField("sam@", {}, error = error)
                }
            }
        }
        val field = rule.onNode(hasSetTextAction() and hasText("sam@"))
        field.performClick().assertIsFocused()
        error = "Not complete"
        rule.onNodeWithText("Not complete", useUnmergedTree = true).assertExists()
        field.assertIsFocused()
        error = null
        rule.onNodeWithText("Not complete", useUnmergedTree = true).assertDoesNotExist()
        field.assertIsFocused()
    }

    @Test fun aChoiceThatIsOffSaysSo() {
        val items = listOf(Choice("a", "Post"), Choice("b", "Courier", enabled = false))
        rule.setContent { TileworkTheme { Combobox(items, null, {}, "Delivery") } }
        rule.onNodeWithContentDescription("Delivery").performClick()
        rule.onNodeWithText("Post").assertIsEnabled()
        rule.onNodeWithText("Courier").assertIsNotEnabled()
    }
}
