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
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TextTone
import io.github.anshuman13.tilework.Tokens

const val OPENER = "opener"
const val HOLDER = "holder"

/** One page of the gallery; [parts] are the other components it shows. */
class Page(val name: String, vararg val parts: String, val content: @Composable ColumnScope.() -> Unit) {
    val covers get() = listOf(name) + parts
}

/** [over] is for pages that open something over the page. */
class PageGroup(val name: String, val pages: List<Page>, val over: Boolean = false)

val GROUPS = listOf(
    PageGroup("Controls", controlPages),
    PageGroup("Fields", fieldPages),
    PageGroup("Navigation", navigationPages),
    PageGroup("Lists", listPages),
    PageGroup("Marks", markPages),
    PageGroup("Notices", noticePages),
    PageGroup("Data", dataPages),
    PageGroup("Charts", chartPages),
    PageGroup("Text and theme", textPages),
    PageGroup("Over the page", overPages, over = true),
)

@Composable
fun <T> held(value: T): MutableState<T> = remember { mutableStateOf(value) }

@Composable
fun PageBody(page: Page, modifier: Modifier = Modifier) = Column(
    modifier.fillMaxWidth().padding(vertical = Tokens.sp4),
    verticalArrangement = Arrangement.spacedBy(Tokens.sp12)
) { page.content(this) }

/** States of a component under a name, [gap] apart; [wide] is for rows that bring their own side padding. */
@Composable
fun Sample(
    name: String,
    wide: Boolean = false,
    gap: Dp = if (wide) 0.dp else Tokens.sp4,
    content: @Composable ColumnScope.() -> Unit
) = Column(
    Modifier.fillMaxWidth(),
    verticalArrangement = Arrangement.spacedBy(Tokens.sp3)
) {
    Text(name, Modifier.padding(horizontal = Tokens.listPad), TextRole.Caption, TextTone.Muted)
    Column(
        Modifier.fillMaxWidth().padding(horizontal = if (wide) 0.dp else Tokens.listPad),
        verticalArrangement = Arrangement.spacedBy(gap),
        content = content
    )
}

/** Fields under each other, as far apart as in a form, so a hint does not touch the next label. */
@Composable
fun Fields(name: String, content: @Composable ColumnScope.() -> Unit) =
    Sample(name, gap = Tokens.sp8, content = content)

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Side(align: Alignment.Vertical = Alignment.CenterVertically, content: @Composable () -> Unit) = FlowRow(
    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
    verticalArrangement = Arrangement.spacedBy(Tokens.sp4),
    itemVerticalAlignment = align
) { content() }

/** A button that opens something over the page; the pictures tap every one of them. */
@Composable
fun Opener(name: String, over: @Composable (close: () -> Unit) -> Unit) {
    val open = held(false)
    Box(Modifier.padding(horizontal = Tokens.listPad)) {
        Button(name, { open.value = true }, Modifier.testTag(OPENER))
        if (open.value) over { open.value = false }
    }
}
