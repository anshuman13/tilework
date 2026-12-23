package io.github.anshuman13.tilework.gallery

import android.graphics.Bitmap
import android.graphics.Canvas
import android.provider.Settings
import android.view.View
import android.view.inspector.WindowInspector
import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.platform.WindowInfo
import androidx.compose.ui.test.junit4.AndroidComposeTestRule
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import org.junit.Assert.assertTrue
import org.robolectric.RuntimeEnvironment
import org.robolectric.shadows.ShadowLooper
import java.awt.image.BufferedImage
import java.io.File
import javax.imageio.ImageIO
import kotlin.math.abs

private const val SETTLE_MS = 300L

// Edges of letters differ a little between systems.
private const val CHANNEL_STEP = 32
private const val CHANGED_SHARE = 0.0001
private const val CHANGED_LEAST = 40.0

internal typealias Rule = AndroidComposeTestRule<*, ComponentActivity>

// A mark that turns once a second would look different in every run.
internal fun holdStill() {
    val resolver = RuntimeEnvironment.getApplication().contentResolver
    Settings.Global.putFloat(resolver, Settings.Global.ANIMATOR_DURATION_SCALE, 0f)
}

// `waitForIdle` never returns while the field of a dialog has the focus.
internal fun Rule.settle() {
    repeat(3) {
        ShadowLooper.idleMainLooper()
        mainClock.advanceTimeBy(SETTLE_MS)
    }
    ShadowLooper.idleMainLooper()
    runOnUiThread { WindowInspector.getGlobalWindowViews().forEach(::drawn) }
}

// Nothing else draws a window when the pictures are not recorded.
private fun drawn(window: View) {
    if (window.width == 0 || window.height == 0) return
    val bitmap = Bitmap.createBitmap(window.width, window.height, Bitmap.Config.ARGB_8888)
    window.draw(Canvas(bitmap))
    bitmap.recycle()
}

internal fun compare(committed: File, new: BufferedImage) {
    val name = committed.name
    val old = committed.takeIf { it.exists() }?.let { ImageIO.read(it) }
    val hint = "$name has changed. Look at build/changed, then run ./gradlew :gallery:recordRoborazziDebug"
    val same = old != null && old.width == new.width && old.height == new.height &&
        changed(old, new) <= maxOf(new.width * new.height * CHANGED_SHARE, CHANGED_LEAST)
    if (!same) ImageIO.write(new, "png", File("build/changed").apply { mkdirs() }.resolve(name))
    assertTrue(hint, same)
}

private fun changed(old: BufferedImage, new: BufferedImage) = (0 until new.height).sumOf { y ->
    (0 until new.width).count { x -> differs(old.getRGB(x, y), new.getRGB(x, y)) }
}

private fun differs(a: Int, b: Int) =
    listOf(16, 8, 0).any { abs((a shr it and 0xFF) - (b shr it and 0xFF)) > CHANNEL_STEP }

private val PHONE_HEIGHT = 760.dp

// An empty state looks at the height of the window, which is much taller in a test than a phone.
@Composable
internal fun phoneWindow(): WindowInfo {
    val window = LocalWindowInfo.current
    val height = with(LocalDensity.current) { PHONE_HEIGHT.roundToPx() }
    return object : WindowInfo by window {
        override val containerSize = IntSize(window.containerSize.width, height)
    }
}
