package io.github.anshuman13.tilework

import androidx.compose.animation.core.tween
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.DrawerState
import androidx.compose.material3.DrawerValue
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.ModalDrawerSheet
import androidx.compose.material3.ModalNavigationDrawer
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.NavigationRailItemDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.material3.rememberDrawerState
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import kotlinx.coroutines.launch

// App structure: the scaffold, the side rail, the swipe row, pull to refresh and the divider, so an app never has to
// import material3.

/**
 * The frame of a screen: the page, a bar at the bottom, and the place where snacks from [toast] show.
 *
 * @param toast Which toast shows; share it with what raises one.
 * @param floor The input boxes a toast stays above.
 * @param bottomBar The bar at the bottom, usually a [NavBar].
 * @param content The page; put the padding it gets around it.
 * @sample io.github.anshuman13.tilework.samples.AppScaffoldSample
 */
@Composable
public fun AppScaffold(
    toast: SnackState = remember { SnackState() },
    floor: SnackFloor = remember { SnackFloor() },
    modifier: Modifier = Modifier,
    bottomBar: @Composable () -> Unit = {},
    content: @Composable (PaddingValues) -> Unit
): Unit =
    Scaffold(modifier, containerColor = palette.bg, contentColor = palette.fg, snackbarHost = {
        Toast(toast, floor = floor)
    }, bottomBar = bottomBar, content = content)

/** One page in a [NavRail]. */
public class RailItem(
    /** The name under the icon. */
    public val label: String,
    /** Whether this is the page that shows. */
    public val selected: Boolean,
    /** Runs when the item is tapped. */
    public val onClick: () -> Unit,
    /** Draws the icon, usually an [TileworkIcon]. */
    public val icon: @Composable () -> Unit
)

/**
 * The main pages of the app at the side of a wide screen.
 *
 * @param items The main pages.
 * @sample io.github.anshuman13.tilework.samples.NavRailSample
 */
@Composable
public fun NavRail(
    items: List<RailItem>,
    modifier: Modifier = Modifier
): Unit = NavigationRail(modifier, containerColor = palette.surface) {
    val colors = NavigationRailItemDefaults.colors(
        selectedIconColor = palette.fg,
        selectedTextColor = palette.fg,
        indicatorColor = palette.selected,
        unselectedIconColor = palette.fgMuted,
        unselectedTextColor = palette.fgMuted,
    )
    items.forEach { d ->
        NavigationRailItem(selected = d.selected, onClick = d.onClick, icon = d.icon, label = {
            SlotText(d.label)
        }, colors = colors)
    }
}

/**
 * An icon with a [Badge] on its corner.
 *
 * @param badge The [Badge] on the corner.
 * @param icon The icon.
 * @sample io.github.anshuman13.tilework.samples.BadgedIconSample
 */
@Composable
public fun BadgedIcon(
    badge: @Composable () -> Unit,
    modifier: Modifier = Modifier,
    icon: @Composable () -> Unit
): Unit = Layout({
    Box { icon() }
    Box { badge() }
}, modifier) { (icon, badge), room ->
    val under = icon.measure(room.copy(minWidth = 0, minHeight = 0))
    val over = badge.measure(Constraints())
    // Only the corners touch, so the icon can be seen behind a count with a large text size.
    val corner = Tokens.sp3.roundToPx()
    layout(under.width, under.height) {
        under.placeRelative(0, 0)
        over.placeRelative(under.width - corner, (corner - over.height).coerceAtLeast(-corner))
    }
}

/**
 * Sets the colour that icons and [SlotText] inside take.
 *
 * @param color The colour for everything inside.
 * @sample io.github.anshuman13.tilework.samples.ContentColorSample
 */
@Composable
public fun ContentColor(
    color: Color,
    content: @Composable () -> Unit
): Unit = CompositionLocalProvider(LocalContentColor provides color, content = content)

/**
 * A line across the full width; use [Hairline] between the rows of a list.
 *
 * @param color The colour of the line.
 * @param thickness How thick the line is.
 * @sample io.github.anshuman13.tilework.samples.DividerSample
 */
@Composable
public fun Divider(
    modifier: Modifier = Modifier,
    color: Color = palette.border,
    thickness: Dp = Tokens.hairline
): Unit = HorizontalDivider(modifier, thickness, color)

/** The side of the row that a swipe uncovers. */
public enum class SwipeSide { Start, End }

// The side being swiped, null at rest: then nothing is drawn behind the row.
@OptIn(ExperimentalMaterial3Api::class)
private fun swipeSide(v: SwipeToDismissBoxValue) = when (v) {
    SwipeToDismissBoxValue.StartToEnd -> SwipeSide.Start
    SwipeToDismissBoxValue.EndToStart -> SwipeSide.End
    SwipeToDismissBoxValue.Settled -> null
}

/** What a swipe does; [label] names it in the actions menu of TalkBack. */
public class SwipeAction(
    /** The name TalkBack reads, and that shows behind the row. */
    public val label: String,
    /** The name of the icon that shows behind the row; null shows only the fill. */
    public val icon: String?,
    /** Runs after the swipe, or from the actions menu. */
    public val onSwipe: () -> Unit
) {
    /** For a row that draws what is behind it by itself. */
    public constructor(label: String, onSwipe: () -> Unit) : this(label, null, onSwipe)
}

private val LocalSwipeActions = compositionLocalOf { emptyList<SwipeAction>() }

/**
 * Offers the actions of the swipe row around this element to TalkBack. [ListRow] has it; add it to the element that
 * takes the tap when the swiped content is your own.
 */
@Composable
public fun Modifier.swipeActions(): Modifier {
    val actions = LocalSwipeActions.current
    if (actions.isEmpty()) return this
    return semantics {
        customActions = actions.map { a ->
            CustomAccessibilityAction(a.label) {
                a.onSwipe()
                true
            }
        }
    }
}

/**
 * A row with a swipe action on each side; letting go past 96dp runs it, and the row springs back. The
 * icon and the name of the action show behind the row; give the content the fill of [rowFill].
 *
 * @param onStart The action of a swipe to the right; null for none.
 * @param onEnd The action of a swipe to the left; null for none.
 * @param background Draws something else behind the row for the side that is swiped, usually a [SwipeLabel]. Without
 *   it the action at the start is green, for finishing, and the one at the end grey.
 * @param content The row, filled with [rowFill].
 * @sample io.github.anshuman13.tilework.samples.SwipeRowSample
 */
@Composable
public fun SwipeRow(
    onStart: SwipeAction?,
    onEnd: SwipeAction?,
    modifier: Modifier = Modifier,
    background: (@Composable (SwipeSide) -> Unit)? = null,
    content: @Composable () -> Unit
) {
    val haptic = LocalHapticFeedback.current
    val far = with(LocalDensity.current) { Tokens.swipeAt.toPx() }
    val rtl = LocalLayoutDirection.current == LayoutDirection.Rtl
    DragSwipeRow(
        onRelease = { dx ->
            val way = if (rtl) -dx else dx
            val act = if (way >= far) onStart else if (way <= -far) onEnd else null
            act?.let {
                haptic.performHapticFeedback(HapticFeedbackType.Confirm)
                it.onSwipe()
            }
        },
        actions = listOfNotNull(onStart, onEnd),
        modifier = modifier,
        background = { side, _ ->
            if (background != null) {
                background(
                    side
                )
            } else {
                SwipeBack(if (side == SwipeSide.Start) onStart else onEnd, side)
            }
        },
        start = onStart != null,
        end = onEnd != null,
        content = content
    )
}

@Composable
private fun SwipeBack(action: SwipeAction?, side: SwipeSide) {
    if (action == null) return
    val start = side == SwipeSide.Start
    SwipeLabel(
        if (start) palette.okContainer else palette.backgroundQuiet,
        icon = action.icon,
        text = action.label,
        tint = if (start) palette.onOkContainer else palette.fg,
        start = start
    )
}

/**
 * Pull down to refresh the scrolling list inside.
 *
 * @param refreshing Whether it is reading again; shows the spinner.
 * @param onRefresh Runs after a pull.
 * @param content The scrolling list.
 * @sample io.github.anshuman13.tilework.samples.PullToRefreshSample
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
public fun PullToRefresh(
    refreshing: Boolean,
    onRefresh: () -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable BoxScope.() -> Unit
): Unit =
    PullToRefreshBox(refreshing, onRefresh, modifier, content = content)

/**
 * A row dragged sideways that acts on release, for more than one action on a side: [onRelease] gets the offset where
 * the finger let go, then the row springs back. [background] gets the side being dragged and that offset, live while
 * pressed. [actions] lists all that a drag can do, for TalkBack.
 *
 * @param onRelease Gets how far the row was dragged when the finger let go, in pixels; below 0 to the left.
 * @param actions Everything a drag can do, for TalkBack.
 * @param background Draws what shows behind the row, for the side and the distance.
 * @param start Whether it can be dragged to uncover its start.
 * @param end Whether it can be dragged to uncover its end.
 * @param content The row, filled with [rowFill].
 * @sample io.github.anshuman13.tilework.samples.DragSwipeRowSample
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
public fun DragSwipeRow(
    onRelease: (Float) -> Unit,
    actions: List<SwipeAction>,
    modifier: Modifier = Modifier,
    background: @Composable (SwipeSide, Float) -> Unit,
    start: Boolean = true,
    end: Boolean = true,
    content: @Composable () -> Unit
) {
    val release by rememberUpdatedState(onRelease)
    val state = rememberSwipeToDismissBoxState(positionalThreshold = { it / 2 })
    val scope = rememberCoroutineScope()
    var released by remember { mutableFloatStateOf(0f) }
    var pressed by remember { mutableStateOf(false) }
    SwipeToDismissBox(
        state = state,
        modifier = modifier.pointerInput(Unit) {
            awaitEachGesture {
                awaitFirstDown(requireUnconsumed = false)
                pressed = true
                while (awaitPointerEvent(PointerEventPass.Initial).changes.any { it.pressed }) Unit
                released = state.requireOffset()
                pressed = false
                release(released)
            }
        },
        enableDismissFromStartToEnd = start,
        enableDismissFromEndToStart = end,
        onDismiss = { scope.launch { state.reset() } },
        backgroundContent = {
            swipeSide(state.dismissDirection)?.let { background(it, if (pressed) state.requireOffset() else released) }
        },
        content = { CompositionLocalProvider(LocalSwipeActions provides actions, content = content) },
    )
}

/** Whether a [SideDrawer] is open; get one from [rememberSideDrawer]. */
public class SideDrawerState internal constructor(internal val drawer: DrawerState) {
    /** Whether the drawer is open. */
    public val isOpen: Boolean get() = drawer.isOpen

    /** Slides the drawer in. */
    public suspend fun open(): Unit = drawer.animateTo(
        DrawerValue.Open,
        tween(Tokens.motionDuration, easing = Tokens.motionEaseIn)
    )

    /** Slides the drawer out. */
    public suspend fun close(): Unit = drawer.close()
}

/** The state for a [SideDrawer], closed at first. */
@Composable
public fun rememberSideDrawer(): SideDrawerState {
    val drawer = rememberDrawerState(DrawerValue.Closed)
    return remember(drawer) { SideDrawerState(drawer) }
}

/**
 * A list that slides in from the side over the page, such as the one [PageHeader] opens with its menu button.
 *
 * @param state Whether it is open; from [rememberSideDrawer].
 * @param sheet The list in the drawer.
 * @param content The page under it.
 * @sample io.github.anshuman13.tilework.samples.SideDrawerSample
 */
@Composable
public fun SideDrawer(
    state: SideDrawerState,
    sheet: @Composable ColumnScope.() -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit
): Unit =
    DrawerMotion { keep ->
        ModalNavigationDrawer(
            drawerContent = {
                keep {
                    ModalDrawerSheet(
                        Modifier.widthIn(max = Tokens.sidebarW),
                        drawerContainerColor = palette.bg,
                        content = sheet
                    )
                }
            },
            modifier = modifier,
            drawerState = state.drawer,
            gesturesEnabled = state.isOpen,
        ) { keep(content) }
    }

/** The colour that icons and [SlotText] take here, for what you draw beside them. */
public val currentContentColor: Color @Composable get() = LocalContentColor.current

/**
 * One setting with a hint and one control at its end. With [onClick] the row opens a page and ends in [value] and an
 * arrow; with [toggle] the whole row is the switch.
 *
 * @param label The name of the setting.
 * @param hint What it does, in one muted line.
 * @param value What it is set to.
 * @param onClick Opens the page of the setting, and shows an arrow.
 * @param toggle Makes the row a switch.
 * @param control A control of your own at the end.
 * @sample io.github.anshuman13.tilework.samples.SettingsRowSample
 */
@Composable
public fun SettingsRow(
    label: String,
    modifier: Modifier = Modifier,
    hint: String? = null,
    value: String? = null,
    onClick: (() -> Unit)? = null,
    toggle: Toggle? = null,
    control: (@Composable RowScope.() -> Unit)? = null
) {
    val trailing: (@Composable RowScope.() -> Unit)? = when {
        onClick != null -> { { Chevron(count = value) } }
        control != null -> {
            {
                value?.let { SettingValue(it) }
                control()
            }
        }
        value != null -> { { SettingValue(value) } }
        else -> null
    }
    ListRow(
        title = label,
        meta = hint,
        trailing = trailing,
        modifier = modifier,
        onClick = onClick,
        toggle = toggle
    )
}

@Composable
private fun SettingValue(text: String) =
    Text(text, Modifier.besideName(), style = Type.body.asValue(), color = palette.fgMuted)
