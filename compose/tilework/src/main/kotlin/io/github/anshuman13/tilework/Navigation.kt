package io.github.anshuman13.tilework

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.PagerState
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.collapse
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.expand
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.material3.Text as M3Text

private const val DISABLED_ALPHA = 0.5f
private const val OPEN_ROTATION = 90f

/**
 * The two to five main pages of the app at the bottom of a phone; use [NavRail] on a wide screen.
 *
 * @param items The main pages, two to five.
 * @sample io.github.anshuman13.tilework.samples.NavBarSample
 */
@Composable
public fun NavBar(items: List<RailItem>, modifier: Modifier = Modifier) {
    NavigationBar(modifier, containerColor = palette.surface) {
        val colors = NavigationBarItemDefaults.colors(
            selectedIconColor = palette.fg,
            selectedTextColor = palette.fg,
            indicatorColor = palette.selected,
            unselectedIconColor = palette.fgMuted,
            unselectedTextColor = palette.fgMuted,
        )
        // A large text shrinks to its part of the bar, but not below its usual size.
        val least = with(LocalDensity.current) { Tokens.sp6.toSp() }
        val fitted = Type.label.fontSize.takeIf { it > least }?.let { TextAutoSize.StepBased(least, it) }
        items.forEach { d ->
            NavigationBarItem(selected = d.selected, onClick = d.onClick, icon = d.icon, label = {
                M3Text(d.label, maxLines = 1, overflow = TextOverflow.Ellipsis, autoSize = fitted)
            }, colors = colors)
        }
    }
}

// Points to the content when closed.
@Composable
internal fun FoldArrow(open: Boolean, color: Color = palette.fgMuted) = TileworkIcon(
    "chevron-right",
    null,
    Tokens.icon,
    Modifier.turned().rotate(if (open) OPEN_ROTATION else 0f),
    color
)

internal fun Modifier.folds(open: Boolean, onToggle: () -> Unit) = semantics {
    if (open) {
        collapse {
            onToggle()
            true
        }
    } else {
        expand {
            onToggle()
            true
        }
    }
}

/**
 * A title that opens and closes the content under it; put several under each other with a [Hairline] between them.
 *
 * @param title The question or the name of what is inside.
 * @param open Whether the content shows.
 * @param onToggle Runs after a tap on the title.
 * @param hint A muted line under the title.
 * @sample io.github.anshuman13.tilework.samples.AccordionSample
 */
@Composable
public fun Accordion(
    title: String,
    open: Boolean,
    onToggle: () -> Unit,
    modifier: Modifier = Modifier,
    hint: String? = null,
    enabled: Boolean = true,
    content: @Composable ColumnScope.() -> Unit
) {
    val still = motionOff()
    Column(modifier.fillMaxWidth()) {
        Row(
            Modifier.fillMaxWidth().alpha(if (enabled) 1f else DISABLED_ALPHA)
                .clickable(enabled = enabled, role = Role.Button, onClick = onToggle)
                .then(if (enabled) Modifier.folds(open, onToggle) else Modifier).heightIn(min = Tokens.rowOne)
                .padding(horizontal = Tokens.listPad, vertical = Tokens.sp4),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Tokens.sp8)
        ) {
            Column(Modifier.weight(1f)) {
                Text(title)
                if (hint != null) Text(hint, role = TextRole.Meta)
            }
            FoldArrow(open)
        }
        AnimatedVisibility(
            open,
            enter = if (still) {
                EnterTransition.None
            } else {
                expandVertically(tween(Tokens.motionDuration, easing = Tokens.motionEaseIn))
            },
            exit = if (still) {
                ExitTransition.None
            } else {
                shrinkVertically(tween(Tokens.motionDuration, easing = Tokens.motionEaseOut))
            }
        ) {
            Column(
                Modifier.fillMaxWidth().padding(start = Tokens.listPad, end = Tokens.listPad, bottom = Tokens.sp8),
                content = content
            )
        }
    }
}

/** One entry of a [Tree]; an entry with [children] opens and closes. */
@Immutable
public data class TreeNode(
    /** What `onOpen` gets, and what the set of open entries holds. */
    public val id: String,
    /** The name that shows. */
    public val label: String,
    /** The entries inside; empty for a leaf. */
    public val children: List<TreeNode> = emptyList(),
    /** The icon before the name; null for none. */
    public val icon: String? = null
)

internal data class TreeRow(val node: TreeNode, val depth: Int)

internal fun treeRows(nodes: List<TreeNode>, open: Set<String>, depth: Int = 0): List<TreeRow> = nodes.flatMap { n ->
    listOf(TreeRow(n, depth)) + if (n.id in open) treeRows(n.children, open, depth + 1) else emptyList()
}

/**
 * Nested entries, such as folders and files; [open] holds the open ones, and [onOpen] gets a tapped leaf.
 *
 * @param nodes The entries at the top level.
 * @param open The `id` of every open entry.
 * @param onOpenChange Gets the new set after an entry opens or closes.
 * @param onOpen Gets the `id` of a tapped entry without children.
 * @param selected The `id` of the entry that shows as chosen.
 * @sample io.github.anshuman13.tilework.samples.TreeSample
 */
@Composable
public fun Tree(
    nodes: List<TreeNode>,
    open: Set<String>,
    onOpenChange: (Set<String>) -> Unit,
    onOpen: (String) -> Unit,
    modifier: Modifier = Modifier,
    selected: String? = null,
) {
    Column(modifier.fillMaxWidth()) {
        for ((node, depth) in treeRows(nodes, open)) {
            key(node.id) {
                val isOpen = node.id in open
                val toggle = { onOpenChange(if (isOpen) open - node.id else open + node.id) }
                TreeLine(node, depth, isOpen, node.id == selected) {
                    if (node.children.isEmpty()) onOpen(node.id) else toggle()
                }
            }
        }
    }
}

@Composable
private fun TreeLine(node: TreeNode, depth: Int, open: Boolean, chosen: Boolean, onClick: () -> Unit) {
    val branch = node.children.isNotEmpty()
    Row(
        Modifier.fillMaxWidth().background(if (chosen) palette.selected else Color.Transparent)
            .clickable(onClick = onClick)
            .then(if (branch) Modifier.folds(open, onClick) else Modifier).semantics { selected = chosen }
            .heightIn(min = Tokens.touch)
            .padding(start = Tokens.listPad + Tokens.sp8 * depth, end = Tokens.listPad)
            .padding(vertical = Tokens.sp4),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
    ) {
        Box(Modifier.size(Tokens.icon)) { if (branch) FoldArrow(open) }
        if (node.icon != null) TileworkIcon(node.icon, null, Tokens.icon, tint = palette.fgMuted)
        Text(node.label, Modifier.weight(1f))
    }
}

/**
 * The way to the page that shows, such as the folders above a file; the last item is that page and opens nothing.
 *
 * @param items The way to this page, from the top; the last one is this page.
 * @param onOpen Gets the `id` of the level that was tapped.
 * @sample io.github.anshuman13.tilework.samples.BreadcrumbsSample
 */
@Composable
public fun Breadcrumbs(items: List<TabItem>, onOpen: (String) -> Unit, modifier: Modifier = Modifier) {
    // Another way starts at its end again, where this page is.
    val scroll = remember(items) { ScrollState(Int.MAX_VALUE) }
    Row(
        modifier.fillMaxWidth().edgeFade(scroll).horizontalScroll(scroll)
            .padding(horizontal = Tokens.listPad - Tokens.sp2),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp2)
    ) {
        items.forEachIndexed { i, item ->
            val last = i == items.lastIndex
            Text(
                item.label,
                Modifier.then(if (last) Modifier else Modifier.clickable(role = Role.Button) { onOpen(item.id) })
                    .heightIn(min = Tokens.touch).wrapContentHeight().padding(horizontal = Tokens.sp2),
                style = Type.callout,
                color = if (last) palette.fg else palette.fgMuted,
                maxLines = 1
            )
            if (!last) TileworkIcon("chevron-right", null, Tokens.iconSm, Modifier.turned(), palette.fgMuted)
        }
    }
}

/**
 * Pages side by side that a swipe turns, with a dot for each; [state] says which page shows.
 *
 * @param count How many pages there are.
 * @param state Which page shows; keep one yourself to turn the pages.
 * @param page Draws one page by its number, from 0.
 * @sample io.github.anshuman13.tilework.samples.CarouselSample
 */
@Composable
public fun Carousel(
    count: Int,
    modifier: Modifier = Modifier,
    state: PagerState = rememberPagerState { count },
    page: @Composable (Int) -> Unit
) {
    val words = LocalStrings.current.pageOf.replace("%1", "${state.currentPage + 1}").replace("%2", "$count")
    Column(modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
        HorizontalPager(state, Modifier.fillMaxWidth(), pageSpacing = Tokens.sp8) { page(it) }
        if (count > 1) {
            Row(
                Modifier.padding(vertical = Tokens.sp6).clearAndSetSemantics { contentDescription = words },
                horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
            ) {
                repeat(count) { i ->
                    val shown = i == state.currentPage
                    Box(
                        Modifier.size(if (shown) Tokens.sp10 else Tokens.dot, Tokens.dot).clip(CircleShape)
                            .background(if (shown) palette.primary else palette.fgFaint)
                    )
                }
            }
        }
    }
}
