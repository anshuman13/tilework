package io.github.anshuman13.tilework

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.DisableSelection
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MenuDefaults
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.ModalBottomSheetProperties
import androidx.compose.material3.SheetValue
import androidx.compose.material3.Snackbar
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.SnackbarVisuals
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalAccessibilityManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.Velocity
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.PopupProperties
import io.github.anshuman13.tilework.colors.TileworkColors
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlin.math.roundToInt

/**
 * A sheet that rises over the screen, for picks and details that keep the screen behind them. With [onBack] it shows a
 * back arrow, and Back calls it in place of closing. [motion] opens and closes it at the speed of the tokens.
 *
 * @param title What the sheet is about; null leaves the title line out, for a short list of actions.
 * @param padded Puts space at the sides of the content; false for rows, which bring their own.
 * @param full Opens at the full height it needs; false stops halfway first.
 * @param count A number after the title.
 * @param action An icon button or a plain button at the end of the title line.
 * @param onBack Shows a back arrow, and runs for it and for Back.
 * @param scroll The scroll position of the content.
 * @param motion Opens and closes it at the speed of the tokens.
 * @param foot Stays at the bottom while the rest scrolls, such as a field or a button; the sheet then fills most of the
 *   screen.
 * @param round Larger corners and no title line, for a sheet of [RoundCard]s.
 * @sample io.github.anshuman13.tilework.samples.SheetSample
 */
@Composable
public fun Sheet(
    onDismiss: () -> Unit,
    title: String?,
    modifier: Modifier = Modifier,
    padded: Boolean = true,
    full: Boolean = true,
    count: String? = null,
    action: (@Composable () -> Unit)? = null,
    onBack: (() -> Unit)? = null,
    scroll: ScrollState = rememberScrollState(),
    motion: Boolean = false,
    foot: (@Composable () -> Unit)? = null,
    round: Boolean = false,
    content: @Composable ColumnScope.() -> Unit
) {
    if (!motion) {
        return SheetBody(onDismiss, title, modifier, padded, full, count, action, onBack, scroll, foot, round, content)
    }
    SheetMotion { keep ->
        SheetBody(onDismiss, title, modifier, padded, full, count, action, onBack, scroll, foot, round) {
            val col = this
            keep { col.content() }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SheetBody(
    onDismiss: () -> Unit,
    title: String?,
    modifier: Modifier,
    padded: Boolean,
    full: Boolean,
    count: String?,
    action: (@Composable () -> Unit)?,
    onBack: (() -> Unit)?,
    scroll: ScrollState,
    foot: (@Composable () -> Unit)?,
    round: Boolean,
    content: @Composable ColumnScope.() -> Unit
) {
    val c = palette
    val corner = if (round) Tokens.radiusRoundSheet else Tokens.radiusSheet
    val handle = LocalStrings.current.dragHandle
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        modifier = modifier,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = full),
        properties = ModalBottomSheetProperties(shouldDismissOnBackPress = onBack == null),
        containerColor = c.containerLow,
        contentColor = c.fg,
        scrimColor = c.scrim,
        shape = RoundedCornerShape(topStart = corner, topEnd = corner),
        tonalElevation = 0.dp,
        dragHandle = {
            Box(
                Modifier.fillMaxWidth().height(if (round) Tokens.sp12 else Tokens.sp24).semantics {
                    contentDescription = handle
                },
                contentAlignment = Alignment.Center
            ) {
                Box(
                    Modifier.size(
                        Tokens.handleWidth,
                        Tokens.handleHeight
                    ).clip(RoundedCornerShape(Tokens.radiusSm))
                        .background(if (round) c.backgroundStrongNeutral else c.borderStrong)
                )
            }
        },
    ) {
        if (onBack != null) BackHandler(onBack = onBack)
        // The sheet is its own window: no text in it may register with a SelectionContainer behind it (that crashes on
        // a long press), so the body gets its own.
        DisableSelection {
            Column((if (foot != null) Modifier.fillMaxHeight(TALL) else Modifier).navigationBarsPadding()) {
                Column(
                    Modifier.weight(1f, fill = foot != null).nestedScroll(remember { DragOnlyToSheet() })
                        .verticalScroll(scroll).padding(bottom = Tokens.sp8)
                ) {
                    if (title != null) SheetTitle(title, count, action, onBack)
                    SelectionContainer {
                        CompositionLocalProvider(LocalSheetPadded provides padded) {
                            Column(
                                Modifier.padding(horizontal = if (padded) Tokens.sp8 else 0.dp),
                                content = content
                            )
                        }
                    }
                }
                foot?.invoke()
            }
        }
    }
}

// The part of the window that a sheet with a foot takes.
private const val TALL = 0.88f

@Composable
private fun SheetTitle(title: String, count: String?, action: (@Composable () -> Unit)?, onBack: (() -> Unit)?) = Row(
    Modifier.fillMaxWidth().heightIn(min = Tokens.rowOne).padding(
        start = if (onBack != null) Tokens.sp2 else Tokens.listPad,
        end = if (action != null) Tokens.sp2 else Tokens.listPad
    ),
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.spacedBy(Tokens.sp2)
) {
    if (onBack != null) {
        IconBtn("arrow-left", LocalStrings.current.back, onBack, Modifier.turned(), tint = palette.fg)
    }
    Row(
        Modifier.weight(1f),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
    ) {
        val name = Modifier.weight(1f, fill = false).semantics { heading() }
        Text(title, name, style = Type.title, color = palette.fg)
        if (count != null) Badge(count, BadgeTone.Quiet)
    }
    action?.invoke()
}

// It does not drag, so a scroll cannot close it.
/**
 * A full-height form with one button at the bottom; closing it asks first when [changed] is true.
 * [content] goes from side to side, as rows do; set [padded] for fields, which then get space around them.
 *
 * @param title What the form is for.
 * @param action The text of the button, a verb such as "Save".
 * @param ready Turns the button on.
 * @param changed Whether something was filled in; closing then asks first.
 * @param onAction Runs after a tap on the button; close the sheet here.
 * @param onDismiss Runs when it is closed without saving; take it off the page here.
 * @param padded Puts space around the content, for fields.
 * @sample io.github.anshuman13.tilework.samples.FormSheetSample
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
public fun FormSheet(
    title: String,
    action: String,
    ready: Boolean,
    changed: Boolean,
    onAction: () -> Unit,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    padded: Boolean = false,
    content: @Composable ColumnScope.() -> Unit
) {
    var asking by remember { mutableStateOf(false) }
    val dirty by rememberUpdatedState(changed)
    val close = { if (dirty) asking = true else onDismiss() }
    val mayHide = remember {
        {
                to: SheetValue ->
            val stay = to == SheetValue.Hidden && dirty
            if (stay) asking = true
            !stay
        }
    }
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        modifier = modifier,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true, confirmValueChange = mayHide),
        sheetGesturesEnabled = false,
        properties = ModalBottomSheetProperties(shouldDismissOnBackPress = false),
        containerColor = palette.containerLow,
        contentColor = palette.fg,
        scrimColor = palette.scrim,
        shape = RoundedCornerShape(topStart = Tokens.radiusSheet, topEnd = Tokens.radiusSheet),
        tonalElevation = 0.dp,
        dragHandle = null,
        contentWindowInsets = { WindowInsets.safeDrawing },
    ) {
        BackHandler(onBack = close)
        DisableSelection {
            Column(Modifier.fillMaxHeight()) {
                Row(
                    Modifier.fillMaxWidth().heightIn(min = Tokens.rowOne).padding(horizontal = Tokens.sp2),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(Tokens.sp2)
                ) {
                    IconBtn("close", LocalStrings.current.close, close, tint = palette.fg)
                    Text(title, Modifier.weight(1f).semantics { heading() }, style = Type.title, color = palette.fg)
                }
                Column(
                    Modifier.weight(1f).verticalScroll(rememberScrollState())
                        .padding(horizontal = if (padded) Tokens.listPad else 0.dp),
                    verticalArrangement = Arrangement.spacedBy(if (padded) Tokens.sp8 else 0.dp),
                    content = content
                )
                Button(
                    action,
                    onAction,
                    Modifier.padding(horizontal = Tokens.listPad, vertical = Tokens.sp4),
                    variant = if (ready) ButtonVariant.Filled else ButtonVariant.Outlined,
                    enabled = ready,
                    fill = true
                )
            }
        }
    }
    if (asking) {
        val s = LocalStrings.current
        ConfirmDialog(s.discardTitle, s.discardDetail, s.discard, onDismiss) {
            asking = false
        }
    }
}

/**
 * The page of one thing over the list it came from, as high as the screen: a cross and a menu at the top, content that
 * scrolls, and buttons that stay at the bottom. It has no title, because the first thing in it is its heading.
 *
 * @param onDismiss Runs when it is closed; take it off the page here.
 * @param menu The items of the menu behind the three dots; call `dismiss` in each.
 * @param buttons One to three buttons at the bottom, each with `Modifier.weight(1f)`.
 * @param onBack Shows a back arrow in place of the cross, for a page that another one in the sheet led to; Back calls
 *   it too.
 * @param end Icon buttons at the top, before the menu.
 * @param color The fill of the sheet.
 * @param scroll The scroll position of the content; pass a new one for each page the sheet shows.
 * @param snack Messages that show over the content, above [buttons]; a sheet covers those of the page.
 * @param content What scrolls. It goes from side to side, as rows do.
 * @sample io.github.anshuman13.tilework.samples.PageSheetSample
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
public fun PageSheet(
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    menu: (@Composable ColumnScope.(dismiss: () -> Unit) -> Unit)? = null,
    buttons: (@Composable RowScope.() -> Unit)? = null,
    onBack: (() -> Unit)? = null,
    end: (@Composable RowScope.() -> Unit)? = null,
    color: Color = palette.containerLow,
    scroll: ScrollState = rememberScrollState(),
    snack: SnackState? = null,
    content: @Composable ColumnScope.() -> Unit
) {
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        modifier = modifier,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        properties = ModalBottomSheetProperties(shouldDismissOnBackPress = onBack == null),
        containerColor = color,
        contentColor = palette.fg,
        scrimColor = palette.scrim,
        shape = RoundedCornerShape(topStart = Tokens.radiusSheet, topEnd = Tokens.radiusSheet),
        tonalElevation = 0.dp,
        dragHandle = null,
        contentWindowInsets = { WindowInsets.safeDrawing },
    ) {
        if (onBack != null) BackHandler(onBack = onBack)
        DisableSelection {
            Column(Modifier.fillMaxHeight()) {
                PageTop(onDismiss, onBack) {
                    end?.invoke(this)
                    if (menu != null) MoreButton(content = menu)
                }
                PageContent(scroll, snack, Modifier.weight(1f), content)
                if (buttons != null) ButtonRow(Modifier.padding(vertical = Tokens.sp6), buttons)
            }
        }
    }
}

@Composable
private fun PageContent(
    scroll: ScrollState,
    snack: SnackState?,
    modifier: Modifier,
    content: @Composable ColumnScope.() -> Unit
) = Box(modifier) {
    Column(
        Modifier.fillMaxSize().nestedScroll(remember { DragOnlyToSheet() })
            .verticalScroll(scroll).padding(bottom = Tokens.sp8),
        content = content
    )
    if (snack != null) SnackHost(snack, Modifier.align(Alignment.BottomCenter).padding(Tokens.sp6))
}

@Composable
private fun PageTop(onClose: () -> Unit, onBack: (() -> Unit)?, end: @Composable RowScope.() -> Unit) = Row(
    Modifier.fillMaxWidth().heightIn(min = Tokens.rowOne).padding(horizontal = Tokens.sp2),
    verticalAlignment = Alignment.CenterVertically
) {
    if (onBack != null) {
        IconBtn("arrow-left", LocalStrings.current.back, onBack, Modifier.turned(), tint = palette.fg)
    } else {
        IconBtn("close", LocalStrings.current.close, onClose, tint = palette.fg)
    }
    Spacer(Modifier.weight(1f))
    end()
}

/** For a scrolling list inside a sheet: a drag in it never moves the sheet, the handle and title still do. */
public fun Modifier.keepScrollInside(): Modifier = nestedScroll(KeepScrollInside)

private object KeepScrollInside : NestedScrollConnection {
    override fun onPostScroll(consumed: Offset, available: Offset, source: NestedScrollSource) = available
    override suspend fun onPostFling(consumed: Velocity, available: Velocity) = available
}

// The content's leftover fling stops here, else a fling that runs the content out of room flings the sheet shut.
// A drag past the top still moves the sheet, and its release velocity passes so the sheet settles open or closed.
private class DragOnlyToSheet : NestedScrollConnection {
    private var dragged = false
    override fun onPostScroll(consumed: Offset, available: Offset, source: NestedScrollSource): Offset {
        if (source == NestedScrollSource.UserInput && available.y != 0f) dragged = true
        return Offset.Zero
    }
    override suspend fun onPostFling(consumed: Velocity, available: Velocity): Velocity {
        val pass = dragged
        dragged = false
        return if (pass) Velocity.Zero else available
    }
}

/**
 * A menu at the element it opens from; fill it with [MenuItem], [MenuLabel] and [MenuSeparator].
 *
 * @param expanded Whether it is open.
 * @param keepKeyboard Leaves the keyboard open, for a menu that belongs to a text field.
 * @param round Rounder corners and lower lines, for the menu of a round button.
 * @sample io.github.anshuman13.tilework.samples.MenuSample
 */
@Composable
public fun Menu(
    expanded: Boolean,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    keepKeyboard: Boolean = false,
    round: Boolean = false,
    content: @Composable ColumnScope.() -> Unit
) {
    DropdownMenu(
        expanded,
        onDismiss,
        offset = DpOffset(0.dp, if (round) Tokens.sp4 else 0.dp),
        properties = PopupProperties(focusable = !keepKeyboard),
        modifier = modifier.widthIn(min = Tokens.menuMin),
        shape = RoundedCornerShape(if (round) Tokens.radiusRound else Tokens.radiusLg),
        containerColor = if (round) palette.bg else palette.raised,
        tonalElevation = 0.dp,
        shadowElevation = Tokens.elev3,
        border = if (round) BorderStroke(Tokens.hairline, palette.borderCard) else null,
    ) {
        CompositionLocalProvider(LocalRowEnd provides false, LocalRoundMenu provides round) {
            DisableSelection { content() }
        }
    }
}

private const val DISABLED_ALPHA = 0.38f

private val LocalRoundMenu = staticCompositionLocalOf { false }

private class LineState(val danger: Boolean, val enabled: Boolean, val checked: Boolean, val opens: Boolean)

// A line of a round menu.
@Composable
private fun RoundLine(
    text: String,
    icon: String,
    onClick: () -> Unit,
    modifier: Modifier,
    state: LineState
) = Row(
    modifier.fillMaxWidth().chosen(state.checked)
        .clickable(enabled = state.enabled, role = Role.Button, onClick = onClick)
        .alpha(if (state.enabled) 1f else DISABLED_ALPHA)
        .heightIn(min = Tokens.buttonMd).padding(horizontal = Tokens.sp8),
    horizontalArrangement = Arrangement.spacedBy(Tokens.sp6),
    verticalAlignment = Alignment.CenterVertically
) {
    val ink = if (state.danger) palette.hueRed else palette.fg
    val shown = if (state.checked) "check" else icon
    Box(Modifier.size(Tokens.icon)) { if (shown.isNotEmpty()) TileworkIcon(shown, null, Tokens.icon, tint = ink) }
    Text(text, Modifier.weight(1f, fill = state.opens), style = Type.body, color = ink)
    if (state.opens) TileworkIcon("chevron-right", null, Tokens.stateIcon, Modifier.turned(), palette.fgQuiet)
}

/**
 * One action or pick in a [Menu]; [danger] is for an action that deletes.
 *
 * @param text The action or the choice.
 * @param icon The name of an icon before the text; empty for none.
 * @param danger The colour of an action that deletes.
 * @param checked Shows a check mark in place of the icon.
 * @param value A muted word at the end, such as the current setting.
 * @param opens Shows an arrow at the end in a round menu: it opens more choices.
 * @sample io.github.anshuman13.tilework.samples.MenuSample
 */
@Composable
public fun MenuItem(
    text: String,
    icon: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    danger: Boolean = false,
    enabled: Boolean = true,
    checked: Boolean = false,
    value: String = "",
    opens: Boolean = false
): Unit = MenuLine(text, icon, onClick, modifier, danger, enabled, checked, value, opens = opens)

// Without an [icon] of its own a line keeps the place empty, unless no line of the menu has one ([bare]).
@Composable
private fun MenuLine(
    text: String,
    icon: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    danger: Boolean = false,
    enabled: Boolean = true,
    checked: Boolean = false,
    value: String = "",
    bare: Boolean = false,
    opens: Boolean = false
) {
    if (LocalRoundMenu.current) {
        return RoundLine(text, icon, onClick, modifier, LineState(danger, enabled, checked, opens))
    }
    val color = if (danger) palette.err else palette.fg
    DropdownMenuItem(
        text = { MenuItemText(text, if (checked) "check" else icon, value, bare) },
        onClick = onClick,
        enabled = enabled,
        colors = MenuDefaults.itemColors(textColor = color, leadingIconColor = color),
        contentPadding = PaddingValues(horizontal = Tokens.sp6),
        modifier = modifier.chosen(checked).padding(
            horizontal = Tokens.sp2
        ).clip(RoundedCornerShape(Tokens.radius)).heightIn(min = Tokens.touch),
    )
}

/** One line of [MenuEntries]. */
public class MenuEntry(
    /** The action or the choice. */
    public val text: String,
    /** The name of an icon before the text; empty for none. */
    public val icon: String = "",
    /** An action that deletes: red, and last after a line. */
    public val danger: Boolean = false,
    /** Off when false. */
    public val enabled: Boolean = true,
    /** A muted word at the end, such as the current setting. */
    public val value: String = "",
    /** Leaves the menu open, for an entry that shows others in its place. */
    public val stays: Boolean = false,
    /** Runs after a tap. */
    public val onClick: () -> Unit
)

private const val MENU_MAX = 6

/**
 * The items of a [Menu] from a list, the most used first. At most six show: the rest is behind More, and what deletes
 * is last after a line.
 *
 * @param entries The items.
 * @param dismiss Closes the menu.
 * @sample io.github.anshuman13.tilework.samples.MenuEntriesSample
 */
@Composable
public fun MenuEntries(entries: List<MenuEntry>, dismiss: () -> Unit, modifier: Modifier = Modifier) {
    var more by remember { mutableStateOf(false) }
    val bare = entries.all { it.icon.isEmpty() }
    val (danger, plain) = entries.partition { it.danger }
    val room = (MENU_MAX - danger.size).coerceAtLeast(1)
    val first = if (plain.size > room) plain.take(room - 1) else plain
    Column(modifier) {
        if (more) {
            plain.drop(first.size).forEach { Entry(it, bare, dismiss) }
        } else {
            first.forEach { Entry(it, bare, dismiss) }
            if (first.size < plain.size) {
                MenuLine(LocalStrings.current.more, "ellipsis", { more = true }, bare = bare)
            }
            if (danger.isNotEmpty() && plain.isNotEmpty()) MenuSeparator()
            danger.forEach { Entry(it, bare, dismiss) }
        }
    }
}

@Composable
private fun Entry(e: MenuEntry, bare: Boolean, dismiss: () -> Unit) = MenuLine(
    e.text,
    e.icon,
    {
        if (!e.stays) dismiss()
        e.onClick()
    },
    danger = e.danger,
    enabled = e.enabled,
    value = e.value,
    bare = bare
)

@Composable
private fun MenuItemText(text: String, icon: String, value: String, bare: Boolean) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
        verticalAlignment = Alignment.CenterVertically
    ) {
        if (!bare) {
            if (icon.isEmpty()) Spacer(Modifier.size(Tokens.iconMd)) else TileworkIcon(icon, null, Tokens.iconMd)
        }
        if (value.isEmpty()) {
            Text(text, Modifier.weight(1f), style = Type.body)
        } else {
            NameAndValue(Modifier.weight(1f)) {
                Text(text, style = Type.body)
                Text(value, style = Type.subheadline, color = palette.fgMuted)
            }
        }
    }
}

/**
 * The heading of a group in a [Menu].
 *
 * @sample io.github.anshuman13.tilework.samples.MenuSample
 */
@Composable
public fun MenuLabel(
    text: String,
    modifier: Modifier = Modifier
): Unit = Text(
    text,
    modifier.padding(start = Tokens.sp8, end = Tokens.sp8, top = Tokens.sp4, bottom = Tokens.sp2),
    style = Type.label,
    color = palette.fgMuted
)

/**
 * The line between two groups in a [Menu].
 *
 * @sample io.github.anshuman13.tilework.samples.MenuSample
 */
@Composable
public fun MenuSeparator(modifier: Modifier = Modifier): Unit = HorizontalDivider(
    modifier.padding(horizontal = if (LocalRoundMenu.current) Tokens.sp8 else 0.dp, vertical = Tokens.sp2),
    color = palette.border,
    thickness = Tokens.hairline
)

/**
 * The three dots that open a [Menu] with the actions of a row or a page.
 *
 * @param label What TalkBack reads for the button.
 * @param expanded Whether the menu is open, for opening it from somewhere else too.
 * @param icon The name of the icon, when three dots do not fit.
 * @param content The items of the menu; call `dismiss` in each.
 * @sample io.github.anshuman13.tilework.samples.MoreButtonSample
 */
@Composable
public fun MoreButton(
    modifier: Modifier = Modifier,
    label: String = LocalStrings.current.more,
    expanded: MutableState<Boolean> = remember {
        mutableStateOf(false)
    },
    icon: String = "kebab-vertical",
    content: @Composable ColumnScope.(dismiss: () -> Unit) -> Unit
) {
    var open by expanded
    Box(modifier.then(rowEndShift())) {
        CompositionLocalProvider(LocalRowEnd provides false) { IconBtn(icon, label, { open = true }) }
        Box(
            Modifier.matchParentSize().padding(end = Tokens.sp4)
        ) { Menu(open, { open = false }) { content { open = false } } }
    }
}

/** Where the input boxes on screen start, so a snack shows above them; share one between the boxes and the host. */
public class SnackFloor {
    private val tops = mutableStateMapOf<Any, Float>()

    internal fun set(box: Any, top: Float) {
        if (tops[box] != top) tops[box] = top
    }

    internal fun clear(box: Any) = tops.remove(box)

    // How far a snack that ends at bottom has to move.
    internal fun shift(bottom: Float) = ((tops.values.minOrNull() ?: bottom) - bottom).coerceAtMost(0f)
}

/** Marks an input box that a snack must not cover. */
@Composable
public fun Modifier.aboveSnacks(floor: SnackFloor): Modifier {
    val box = remember { Any() }
    DisposableEffect(floor) { onDispose { floor.clear(box) } }
    return onGloballyPositioned { floor.set(box, it.positionInRoot().y) }
}

/** What ended a snack: its action was tapped, or it went away. */
public enum class SnackResult { Dismissed, ActionPerformed }

/** The snack on screen; keep one for each [SnackHost] with `remember` and raise a snack with [rememberShowSnack]. */
@Stable
public class SnackState {
    internal val host = SnackbarHostState()

    /** Takes the snack on screen away. */
    public fun dismiss() {
        host.currentSnackbarData?.dismiss()
    }
}

// A tap or a sideways swipe dismisses it.
/**
 * The place where snacks show, at the bottom of a screen; with a [floor] they stay above the input box.
 *
 * @param state Which snack shows; made with `remember { SnackState() }`.
 * @param floor The input boxes the snack stays above.
 * @sample io.github.anshuman13.tilework.samples.SnackHostSample
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
public fun SnackHost(state: SnackState, modifier: Modifier = Modifier, floor: SnackFloor? = null) {
    var bottom by remember { mutableFloatStateOf(0f) }
    val place = if (floor == null) {
        modifier
    } else {
        modifier.onGloballyPositioned { bottom = it.positionInRoot().y + it.size.height }
            .offset { IntOffset(0, floor.shift(bottom).roundToInt()) }
    }
    SnackbarHost(state.host, place) { data ->
        val swipe =
            key(data) {
                rememberSwipeToDismissBoxState(confirmValueChange = { v ->
                    if (v != SwipeToDismissBoxValue.Settled) data.dismiss()
                    v != SwipeToDismissBoxValue.Settled
                })
            }
        SwipeToDismissBox(swipe, backgroundContent = {}) {
            Snackbar(
                data,
                modifier = Modifier.clickable(onClickLabel = LocalStrings.current.dismiss) { data.dismiss() },
                shape = RoundedCornerShape(Tokens.radius),
                containerColor = palette.inverseSurface,
                contentColor = palette.inverseOnSurface,
                actionColor = palette.inversePrimary,
            )
        }
    }
}

/** How long a snack stays at least, in milliseconds. */
public const val SNACK_MS: Long = 5000L

internal fun snackMillis(requested: Long, recommended: Long) = maxOf(requested, recommended, SNACK_MS)

/** A function that shows a text with an optional action for some milliseconds, in place of the snack showing. */
@Composable
public fun rememberShowSnack(state: SnackState): suspend (String, String?, Long) -> SnackResult {
    val access = LocalAccessibilityManager.current
    return remember(state, access) {
        {
                text, action, ms ->
            coroutineScope {
                val host = state.host
                host.currentSnackbarData?.dismiss()
                val shown =
                    snackMillis(
                        ms,
                        access?.calculateRecommendedTimeoutMillis(
                            ms,
                            containsIcons = false,
                            containsText = true,
                            containsControls = action != null
                        ) ?: 0L
                    )
                val visuals = object : SnackbarVisuals {
                    override val message = text
                    override val actionLabel = action
                    override val withDismissAction = false
                    override val duration = SnackbarDuration.Indefinite
                }
                val timer = launch {
                    snapshotFlow { host.currentSnackbarData?.visuals === visuals }.first { it }
                    delay(shown)
                    host.currentSnackbarData?.takeIf { it.visuals === visuals }?.dismiss()
                }
                val result = try { host.showSnackbar(visuals) } finally { timer.cancel() }
                when (result) {
                    SnackbarResult.Dismissed -> SnackResult.Dismissed
                    SnackbarResult.ActionPerformed -> SnackResult.ActionPerformed
                }
            }
        }
    }
}

/**
 * A question or a short form that has to be answered first; put the main action last in [actions].
 *
 * @param title The question, or what the form is for.
 * @param actions The buttons; the main one stands last.
 * @param detail What the answer leads to, in a sentence.
 * @param icon The name of an icon above the title.
 * @param tone The colour of the icon.
 * @param content More below the detail, such as a field.
 * @sample io.github.anshuman13.tilework.samples.DialogSample
 */
@Composable
public fun Dialog(
    title: String,
    onDismiss: () -> Unit,
    actions: @Composable RowScope.() -> Unit,
    modifier: Modifier = Modifier,
    detail: String? = null,
    icon: String? = null,
    tone: DialogTone = DialogTone.Neutral,
    content: (@Composable ColumnScope.() -> Unit)? = null,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        modifier = modifier.padding(horizontal = Tokens.sp8),
        containerColor = palette.raised,
        shape = RoundedCornerShape(Tokens.radiusLg),
        icon = icon?.let { { TileworkIcon(it, null, Tokens.iconLg, tint = tone.color(palette)) } },
        title = { DisableSelection { Text(title, style = Type.headline, color = palette.fg) } },
        text = if (detail.isNullOrEmpty() && content == null) {
            null
        } else {
            {
                DisableSelection {
                    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
                        if (!detail.isNullOrEmpty()) Text(detail, style = Type.body, color = palette.fgMuted)
                        content?.invoke(this)
                    }
                }
            }
        },
        confirmButton = { DialogButtons(content = actions) },
    )
}

// Buttons that do not fit beside each other go under each other, the main one last.
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun DialogButtons(modifier: Modifier = Modifier, content: @Composable RowScope.() -> Unit) = DisableSelection {
    FlowRow(modifier, horizontalArrangement = Arrangement.spacedBy(Tokens.sp4, Alignment.End)) { content() }
}

/** The colour of a dialog's icon; [Warn] when the answer can lose something. */
public enum class DialogTone { Neutral, Warn;
    internal fun color(c: TileworkColors): Color = if (this == Warn) c.warn else c.fgMuted
}

/**
 * Asks before one action; name [action] by its verb, and set [danger] to false when nothing is lost.
 *
 * @param title The question, such as "Delete the list?".
 * @param detail What will happen.
 * @param action The text of the button, the verb of the title.
 * @param onConfirm Runs after a tap on that button; [onDismiss] runs after it.
 * @param danger Colours the button for something that is lost.
 * @param forGood Fills Cancel in place of the action, for what cannot be undone.
 * @param extra More below the detail, such as a checkbox.
 * @param onDismiss Runs after either button, Back or a tap outside; take it off the page here.
 * @sample io.github.anshuman13.tilework.samples.ConfirmDialogSample
 */
@Composable
public fun ConfirmDialog(
    title: String,
    detail: String,
    action: String,
    onConfirm: () -> Unit,
    modifier: Modifier = Modifier,
    danger: Boolean = true,
    forGood: Boolean = false,
    extra: (@Composable () -> Unit)? = null,
    onDismiss: () -> Unit
) {
    Dialog(
        title,
        onDismiss,
        modifier = modifier,
        detail = detail,
        actions = {
            val cancel = if (forGood) ButtonVariant.Filled else ButtonVariant.Outlined
            Button(LocalStrings.current.cancel, onDismiss, variant = cancel)
            Button(action, {
                onConfirm()
                onDismiss()
            }, variant = if (danger) ButtonVariant.Danger else ButtonVariant.Filled)
        },
        content = extra?.let { { it() } },
    )
}

/**
 * The one [SnackHost] of a whole app; raise a toast with [rememberShowSnack].
 *
 * @param state Which toast shows; made with `remember { SnackState() }`.
 * @param floor The input boxes the toast stays above.
 * @sample io.github.anshuman13.tilework.samples.ToastSample
 */
@Composable
public fun Toast(state: SnackState, modifier: Modifier = Modifier, floor: SnackFloor? = null): Unit =
    SnackHost(state, modifier, floor)

/**
 * A toast that stays in the page until the app removes it.
 *
 * @param action The text of its button; null for none.
 * @param onAction Runs after a tap on that button.
 * @sample io.github.anshuman13.tilework.samples.ToastCardSample
 */
@Composable
public fun ToastCard(text: String, modifier: Modifier = Modifier, action: String? = null, onAction: () -> Unit = {}) {
    Snackbar(
        modifier = modifier,
        action = action?.let { {
            Text(
                it,
                Modifier.clip(
                    RoundedCornerShape(Tokens.radius)
                ).clickable(
                    onClick = onAction
                ).heightIn(min = Tokens.touch).padding(horizontal = Tokens.sp4).wrapContentHeight(),
                style = Type.callout,
                color = palette.inversePrimary
            )
        }
        },
        shape = RoundedCornerShape(Tokens.radius),
        containerColor = palette.inverseSurface,
        contentColor = palette.inverseOnSurface,
        actionContentColor = palette.inversePrimary,
    ) { Text(text, style = Type.subheadline) }
}

/**
 * Asks for one line of text, such as a new name.
 *
 * @param title What the text is for.
 * @param initial The text in the box at first.
 * @param action The text of the button, a verb such as "Rename".
 * @param onSave Gets the text; [onDismiss] runs after it.
 * @param onDismiss Runs after either button, Back or a tap outside; take it off the page here.
 * @param maxLength The most characters it takes.
 * @param detail A sentence above the box.
 * @sample io.github.anshuman13.tilework.samples.TextDialogSample
 */
@Composable
public fun TextDialog(
    title: String,
    initial: String,
    action: String,
    onSave: (String) -> Unit,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    maxLength: Int = Int.MAX_VALUE,
    detail: String? = null
) {
    var field by remember { mutableStateOf(TextFieldValue(initial, TextRange(initial.length))) }
    val text = field.text
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { focus.requestFocus() }
    AlertDialog(
        onDismissRequest = onDismiss,
        modifier = modifier.padding(horizontal = Tokens.sp8),
        containerColor = palette.raised,
        shape = RoundedCornerShape(Tokens.radiusLg),
        title = { DisableSelection { Text(title, style = Type.headline, color = palette.fg) } },
        text = {
            DisableSelection {
                Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
                    if (!detail.isNullOrEmpty()) Text(detail, style = Type.body, color = palette.fgMuted)
                    NamedField(
                        field,
                        { if (it.text.length <= maxLength) field = it },
                        title,
                        Modifier.focusRequester(focus),
                        singleLine = true
                    )
                }
            }
        },
        confirmButton = {
            DialogButtons {
                Button(LocalStrings.current.cancel, onDismiss)
                Button(action, {
                    onSave(text)
                    onDismiss()
                }, variant = ButtonVariant.Filled)
            }
        },
    )
}
