package io.github.anshuman13.tilework

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.repeatOnLifecycle
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.shareIn

@Composable
internal fun WhileStarted(vararg keys: Any?, block: suspend CoroutineScope.() -> Unit) {
    val owner = LocalLifecycleOwner.current
    LaunchedEffect(owner, *keys) { owner.lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED, block) }
}

private const val TICK_MS = 1000L

// The only one-second clock: every mark that shows work going on changes in the same frame. It runs while something
// visible watches it.
private object Tick {
    val beat = mutableIntStateOf(0)
    val now = mutableLongStateOf(System.currentTimeMillis())
    private val clock = flow<Nothing> {
        while (true) {
            now.longValue = System.currentTimeMillis()
            beat.intValue++
            delay(TICK_MS)
        }
    }.shareIn(CoroutineScope(SupervisorJob() + Dispatchers.Main), SharingStarted.WhileSubscribed())

    suspend fun run(): Unit = clock.collect {}
}

/**
 * The time in milliseconds, once a second while [active], for how long something has run. Everything that shows time
 * changes in the same frame.
 */
@Composable
public fun rememberNow(active: Boolean = true): State<Long> {
    WhileStarted(active) { if (active) Tick.run() }
    return remember(active) {
        // Never older than when it became active.
        val from = System.currentTimeMillis()
        if (active) derivedStateOf { maxOf(from, Tick.now.longValue) } else mutableLongStateOf(from)
    }
}

/**
 * A number that grows by one each second, for a mark of your own that shows work going on; 0 when motion is off. Read
 * it while drawing (`drawBehind`, `graphicsLayer`), so only the mark is drawn again.
 */
@Composable
public fun rememberBeat(active: Boolean = true): () -> Int {
    val moves = active && !motionOff()
    WhileStarted(moves) { if (moves) Tick.run() }
    return remember(moves) { if (moves) ({ Tick.beat.intValue }) else ({ 0 }) }
}
