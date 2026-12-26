package io.github.anshuman13.tilework

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import kotlinx.coroutines.delay

// Longer than the pause in a double tap.
private const val REST_MS = 500L

private val LocalResting = compositionLocalOf { false }

/** Whether the [Rest] around this holds the buttons now, for a control of your own. */
public val resting: Boolean
    @Composable get() = LocalResting.current

/**
 * Holds the buttons in it for half a second after one question took the place of another, so the second tap of a double
 * tap does not answer what just came.
 *
 * @param of What the card asks; when it changes, the buttons rest again.
 * @param content The card with its buttons.
 * @sample io.github.anshuman13.tilework.samples.RestSample
 */
@Composable
public fun Rest(of: Any?, content: @Composable () -> Unit) {
    var rests by remember(of) { mutableStateOf(true) }
    LaunchedEffect(of) {
        delay(REST_MS)
        rests = false
    }
    CompositionLocalProvider(LocalResting provides (rests || resting), content = content)
}

/** Takes every tap while [on], such as while a page slides in. */
public fun Modifier.noTaps(on: Boolean): Modifier = if (!on) {
    this
} else {
    pointerInput(Unit) {
        awaitPointerEventScope {
            while (true) awaitPointerEvent(PointerEventPass.Initial).changes.forEach { it.consume() }
        }
    }
}
