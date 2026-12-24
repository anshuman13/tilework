package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TextTone
import io.github.anshuman13.tilework.Tokens

const val OPENER = "opener"
const val HOLDER = "holder"

/**
 * The page of one component, with the title of its page in `docs/components`; [covers] are the names in code that it
 * shows.
 */
class Page(val title: String, vararg val covers: String, val content: @Composable ColumnScope.() -> Unit) {
    fun matches(query: String) = (covers.toList() + title).any { it.contains(query.trim(), true) }
}

class PageGroup(val name: String, val pages: List<Page>)

/** The groups of `docs/components`, in the order of its `index.json`. */
val GROUPS = listOf(
    PageGroup("Actions", actionPages),
    PageGroup("Input", inputPages),
    PageGroup("Navigation", navigationPages),
    PageGroup("Content", contentPages),
    PageGroup("Feedback", feedbackPages),
    PageGroup("Overlays", overlayPages),
    PageGroup("Layout", layoutPages),
)

/** The name of the one sample to draw, for a picture in the docs; null draws the whole page. */
@Suppress("CompositionLocalAllowlist")
val LocalPictured = staticCompositionLocalOf<String?> { null }

@Composable
fun <T> held(value: T): MutableState<T> = remember { mutableStateOf(value) }

@Composable
fun PageBody(page: Page, modifier: Modifier = Modifier) = Column(
    modifier.fillMaxWidth().padding(vertical = Tokens.sp24),
    verticalArrangement = Arrangement.spacedBy(Tokens.sp24)
) { page.content(this) }

/**
 * One part of a component with room around it and its [caption] under it; [wide] is for what has its own side padding.
 */
@Composable
fun Sample(
    name: String,
    caption: String = name,
    wide: Boolean = false,
    content: @Composable ColumnScope.() -> Unit
) = Samples(name, wide) { Part(caption, content) }

/**
 * Parts that the app shows one at a time, and a picture of the docs under each other, [gap] apart, or [side] by side.
 */
@Suppress("ContentSlotReused") // A page never turns into a picture.
@Composable
fun Samples(
    name: String,
    wide: Boolean = false,
    gap: Dp = if (wide) 0.dp else Tokens.sp4,
    side: Boolean = false,
    align: Alignment.Vertical = Alignment.CenterVertically,
    content: @Composable Parts.() -> Unit
) {
    val pictured = LocalPictured.current
    if (pictured != null && pictured != name) return
    val parts = Parts(wide, pictured != null)
    Column(
        Modifier.fillMaxWidth().padding(horizontal = if (wide || pictured == null) 0.dp else Tokens.listPad),
        verticalArrangement = Arrangement.spacedBy(if (pictured == null) Tokens.sp24 else gap)
    ) { if (side && pictured != null) Side(align, gap) { parts.content() } else parts.content() }
}

/** Fields, in a picture of the docs as far apart as in a form, so a hint does not touch the next label. */
@Composable
fun Fields(name: String, content: @Composable Parts.() -> Unit) = Samples(name, gap = Tokens.sp8, content = content)

class Parts(private val wide: Boolean, private val pictured: Boolean) {
    private val pad = if (wide || pictured) 0.dp else Tokens.listPad
    private val gap = if (wide) 0.dp else Tokens.sp4

    @Composable
    fun Part(name: String, content: @Composable ColumnScope.() -> Unit) = Column(
        if (pictured) Modifier else Modifier.fillMaxWidth().padding(horizontal = pad),
        verticalArrangement = Arrangement.spacedBy(gap),
        horizontalAlignment = if (pictured) Alignment.Start else Alignment.CenterHorizontally
    ) {
        content()
        if (!pictured) Caption(name, if (wide) Tokens.sp6 else Tokens.sp3)
    }
}

@Composable
private fun Caption(name: String, above: Dp) = Text(
    name,
    Modifier.padding(start = Tokens.listPad, top = above, end = Tokens.listPad),
    TextRole.Caption,
    TextTone.Muted,
    textAlign = TextAlign.Center
)

/** For what the app leaves out because another part shows it already. */
@Composable
fun DocsOnly(content: @Composable () -> Unit) {
    if (LocalPictured.current != null) content()
}

/** The words of a part: a picture of the docs has no caption, so there the part [named] itself. */
@Composable
fun words(text: String, named: String) = if (LocalPictured.current == null) text else named

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Side(
    align: Alignment.Vertical = Alignment.CenterVertically,
    gap: Dp = Tokens.sp4,
    content: @Composable () -> Unit
) = FlowRow(
    horizontalArrangement = Arrangement.spacedBy(gap),
    verticalArrangement = Arrangement.spacedBy(Tokens.sp4),
    itemVerticalAlignment = align
) { content() }

/**
 * A button that opens something over the page; the pictures tap every one of them. What covers the page ([modal]) is
 * open at once in a picture of the docs, without the button.
 */
@Composable
fun Opener(name: String, caption: String = name, modal: Boolean = true, over: @Composable (close: () -> Unit) -> Unit) =
    Sample(name, caption) {
        val alone = LocalPictured.current != null && modal
        val open = held(alone)
        Box {
            if (!alone) {
                Button(
                    words("Open", name),
                    { open.value = true },
                    Modifier.testTag(OPENER).semantics { contentDescription = "Open: $caption" }
                )
            }
            if (open.value) over { open.value = false }
        }
    }
