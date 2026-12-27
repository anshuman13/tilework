package io.github.anshuman13.tilework

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics

@Composable
private fun Floats(
    modifier: Modifier = Modifier,
    shape: Shape = CircleShape,
    content: @Composable () -> Unit
) = Surface(
    modifier,
    shape = shape,
    color = palette.raised,
    contentColor = palette.fg,
    border = BorderStroke(Tokens.hairline, palette.border),
    shadowElevation = Tokens.shadowSm,
    content = content
)

/**
 * The main pages of the app in a bar that floats over the foot of the page, as icons without words. The pages that do
 * not fit open from its last button. Put it at the bottom of a `Box` around the page. For an app that people open now
 * and then, a [NavBar] with words is easier.
 *
 * @param items The main pages, three or four. The bar shows their icons, and TalkBack reads their names.
 * @param more The other pages, in a menu that opens from the last button.
 * @param action What people do most on every page, such as a search, in a round button beside the bar.
 * @sample io.github.anshuman13.tilework.samples.FloatingBarSample
 */
@Composable
public fun FloatingBar(
    items: List<RailItem>,
    modifier: Modifier = Modifier,
    more: List<RailItem> = emptyList(),
    action: RailItem? = null
) {
    Row(
        modifier.fillMaxWidth().padding(horizontal = Tokens.sp8, vertical = Tokens.sp4),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Floats(Modifier.weight(1f, fill = false)) {
            Row(Modifier.padding(Tokens.sp2).selectableGroup()) {
                items.forEach { Slot(it, Modifier.weight(1f, fill = false)) }
                if (more.isNotEmpty()) MoreSlot(more, Modifier.weight(1f, fill = false))
            }
        }
        if (action != null) {
            Floats(Modifier.padding(start = Tokens.sp6)) {
                Box(
                    Modifier.size(Tokens.fab).clip(CircleShape).clickable(role = Role.Button, onClick = action.onClick)
                        .semantics { contentDescription = action.label },
                    Alignment.Center
                ) { action.icon() }
            }
        }
    }
}

@Composable
private fun Slot(item: RailItem, modifier: Modifier = Modifier) = Icons(
    item.selected,
    modifier.selectable(item.selected, role = Role.Tab, onClick = item.onClick)
        .semantics { contentDescription = item.label },
    { item.icon() }
)

@Composable
private fun Icons(on: Boolean, modifier: Modifier = Modifier, content: @Composable RowScope.() -> Unit) = Row(
    Modifier.clip(CircleShape).background(if (on) palette.selected else palette.raised).then(modifier)
        .widthIn(max = Tokens.tabbarH).fillMaxWidth().heightIn(min = Tokens.touch),
    horizontalArrangement = Arrangement.Center,
    verticalAlignment = Alignment.CenterVertically
) {
    CompositionLocalProvider(LocalContentColor provides if (on) palette.fg else palette.fgMuted) { content() }
}

// On one of the other pages it shows the icon of that page.
@Composable
private fun MoreSlot(more: List<RailItem>, modifier: Modifier = Modifier) {
    var open by remember { mutableStateOf(false) }
    val at = more.find { it.selected }
    val s = LocalStrings.current
    Box(modifier) {
        val name = listOfNotNull(at?.label, s.morePages).joinToString(", ")
        val press = Modifier.clickable(role = Role.Button) { open = true }.chosen(at != null)
            .semantics { contentDescription = name }
        Icons(at != null, press) {
            at?.icon?.invoke()
            TileworkIcon("chevron-up", null, if (at == null) Tokens.iconMd else Tokens.stateIcon)
        }
        Menu(open, { open = false }) {
            more.forEach { page ->
                Row(
                    Modifier.fillMaxWidth().selectable(page.selected, role = Role.Tab) {
                        open = false
                        page.onClick()
                    }.background(if (page.selected) palette.selected else palette.raised)
                        .heightIn(min = Tokens.touch).padding(horizontal = Tokens.sp8),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(Tokens.sp6)
                ) {
                    page.icon()
                    Text(page.label)
                }
            }
        }
    }
}

/**
 * What can be done with the rows that are chosen, in a bar that floats over the foot of their list. It takes the place
 * of a [NavBar] or [FloatingBar] meanwhile. Back chooses none.
 *
 * @param count How many rows are chosen. It shows nothing for 0.
 * @param onNone Ends the choosing.
 * @param actions The actions: [IconBtn]s, and a [Button] for the main one.
 * @sample io.github.anshuman13.tilework.samples.ActionBarSample
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
public fun ActionBar(
    count: Int,
    onNone: () -> Unit,
    modifier: Modifier = Modifier,
    actions: @Composable RowScope.() -> Unit
) {
    if (count == 0) return
    BackHandler(onBack = onNone)
    val s = LocalStrings.current
    // Two lines of a large text get the corners of one.
    val shape = RoundedCornerShape(Tokens.fab / 2)
    Floats(modifier.padding(horizontal = Tokens.sp8, vertical = Tokens.sp4), shape) {
        FlowRow(
            Modifier.fillMaxWidth().heightIn(min = Tokens.fab).padding(horizontal = Tokens.sp2),
            horizontalArrangement = Arrangement.SpaceBetween,
            itemVerticalAlignment = Alignment.CenterVertically
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                IconBtn("close", s.chooseNone, onNone)
                Text(
                    s.chosenCount.replace("%s", "$count"),
                    Modifier.padding(end = Tokens.sp6).semantics { liveRegion = LiveRegionMode.Polite },
                    style = Type.callout
                )
            }
            Row(
                Modifier.heightIn(min = Tokens.fab),
                verticalAlignment = Alignment.CenterVertically,
                content = actions
            )
        }
    }
}
