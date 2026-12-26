package io.github.anshuman13.tilework

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.ProvideTextStyle
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.FirstBaseline
import androidx.compose.ui.layout.LastBaseline
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupProperties
import io.github.anshuman13.tilework.colors.TileworkColors
import kotlin.math.roundToInt

// How much taller a line of code is than its text.
private const val CODE_LEADING = 6
private const val TITLE_LINES = 2
private const val PAGE_THIRD = 3

/** The style of code and other text in fixed columns; its size follows [TextOptions.codeSize]. */
public val Mono: TextStyle
    @Composable get() = LocalTextOptions.current.codeSize.let {
        TextStyle(fontFamily = MonoFont, fontSize = it, lineHeight = (it.value + CODE_LEADING).sp)
    }

/**
 * What waits behind the menu of every [PageHeader], such as "3 need an answer": a dot on the menu button, and TalkBack
 * reads this. Provide it once near the top of the app; null shows no dot.
 */
public val LocalMenuDot: ProvidableCompositionLocal<String?> = staticCompositionLocalOf { null }

@Composable
private fun MenuButton(onMenu: () -> Unit) = Box {
    IconBtn("menu", LocalStrings.current.menu, onMenu)
    LocalMenuDot.current?.let {
        StatusDot(DotState.Warn, Modifier.align(Alignment.TopEnd).padding(Tokens.sp4), it)
    }
}

/**
 * The top of a page: [onBack] on a page that was opened, [onMenu] on one that has a side list. A long title shows two
 * lines and opens on tap; [actions] are icon buttons at the end.
 *
 * @param title The name of the page.
 * @param onBack Shows a back arrow, and runs after a tap on it.
 * @param subtitle A muted line under the title.
 * @param onMenu Shows a menu button, and runs after a tap on it; [onBack] goes first.
 * @param trailing A muted word after the title.
 * @param actions Icon buttons at the end, two at most.
 * @sample io.github.anshuman13.tilework.samples.PageHeaderSample
 */
@Composable
public fun PageHeader(
    title: String,
    modifier: Modifier = Modifier,
    onBack: (() -> Unit)? = null,
    subtitle: (@Composable () -> Unit)? = null,
    onMenu: (() -> Unit)? = null,
    trailing: String? = null,
    actions: @Composable RowScope.() -> Unit = {
    }
) {
    val line = with(LocalDensity.current) { Type.title.lineHeight.toDp() }
    val first = maxOf(Tokens.tabbarH - Tokens.sp2 * 2, line)
    val lead = onBack != null || onMenu != null
    Row(
        modifier.fillMaxWidth().padding(
            start = if (lead) Tokens.sp2 else Tokens.listPad,
            top = Tokens.sp2,
            end = Tokens.sp2,
            bottom = Tokens.sp2
        )
    ) {
        Row(Modifier.height(first), verticalAlignment = Alignment.CenterVertically) {
            if (onBack != null) {
                IconBtn("arrow-left", LocalStrings.current.back, onBack, Modifier.turned())
            } else if (onMenu != null) MenuButton(onMenu)
        }
        TitleLines(
            title,
            trailing,
            subtitle,
            first,
            Modifier.weight(1f).padding(start = if (lead) Tokens.sp2 else 0.dp, end = Tokens.sp2)
        )
        Row(
            Modifier.height(first),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Tokens.sp2),
            content = actions
        )
    }
}

@Composable
private fun TitleLines(
    title: String,
    trailing: String?,
    subtitle: (@Composable () -> Unit)?,
    first: Dp,
    modifier: Modifier = Modifier
) {
    Column(modifier) {
        Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
            CutText(
                title,
                Modifier.weight(1f, fill = false).firstLineIn(first),
                Modifier.semantics { heading() },
                Type.title,
                lines = TITLE_LINES
            )
            if (trailing != null) {
                Text(trailing, Modifier.firstLineIn(first), style = Type.subheadline, color = palette.fgMuted)
            }
        }
        if (subtitle != null) {
            CompositionLocalProvider(LocalContentColor provides palette.fgMuted) {
                ProvideTextStyle(Type.subheadline, subtitle)
            }
        }
    }
}

// Centres the first line of a text in a band of this height; more lines go below it.
internal fun Modifier.firstLineIn(band: Dp) = layout { measurable, constraints ->
    val text = measurable.measure(constraints)
    val line = text.height - (text[LastBaseline] - text[FirstBaseline])
    val top = ((band.roundToPx() - line) / 2f).roundToInt().coerceAtLeast(0)
    layout(text.width, text.height + top) { text.place(0, top) }
}

/**
 * The top of a page that covers everything, such as a picture or a step: a cross, a short text in the middle and at
 * most one action.
 *
 * @param text A short text such as "1 of 8", or the name of the page with [title].
 * @param onClose Runs after a tap on the cross.
 * @param title Shows the text as the title of the page, beside the cross.
 * @param action One icon button.
 * @sample io.github.anshuman13.tilework.samples.CloseHeaderSample
 */
@Composable
public fun CloseHeader(
    text: String,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    title: Boolean = false,
    action: (@Composable () -> Unit)? = null
): Unit = Row(
    modifier.fillMaxWidth().heightIn(min = Tokens.tabbarH).padding(horizontal = Tokens.sp2),
    verticalAlignment = Alignment.CenterVertically
) {
    IconBtn("close", LocalStrings.current.close, onClose, tint = palette.fg)
    if (title) {
        Heading(text, Modifier.weight(1f).padding(start = Tokens.sp2))
    } else {
        Text(
            text,
            Modifier.weight(1f),
            style = Type.subheadline,
            color = palette.fgMuted,
            textAlign = TextAlign.Center
        )
    }
    // Empty without an action, so the text is in the middle.
    Box(Modifier.size(Tokens.touch)) { action?.invoke() }
}

// True inside a padded Sheet, whose content already sits 16dp in: a SectionHeader there starts and ends at that edge,
// with the field labels, instead of adding the list inset again.
internal val LocalSheetPadded = staticCompositionLocalOf { false }

@Composable
private fun HeaderLead(open: Boolean?, icon: String?, color: Color) {
    if (open != null) FoldArrow(open, color)
    if (icon != null) TileworkIcon(icon, null, Tokens.icon, tint = palette.fgMuted)
}

@Composable
private fun HeaderText(label: String, caps: Boolean, color: Color, modifier: Modifier = Modifier) = Text(
    if (caps) label.uppercase() else label,
    modifier.semantics { heading() },
    style = if (caps) Type.label else Type.callout,
    color = color
)

/**
 * The label over a group of rows, with a count and actions; with [onToggle] it folds the group.
 *
 * @param label The name of the group.
 * @param count A number after the name.
 * @param open Whether the group is open, when it folds.
 * @param onToggle Makes the header fold the group, and runs after a tap.
 * @param color The colour of the name.
 * @param caps Sets the name in capitals.
 * @param icon The name of an icon before the name.
 * @param menu What a long press offers for the whole group; call `dismiss` in each item.
 * @param action Buttons at the end.
 * @sample io.github.anshuman13.tilework.samples.SectionHeaderSample
 */
@Composable
public fun SectionHeader(
    label: String,
    modifier: Modifier = Modifier,
    count: String? = null,
    open: Boolean? = null,
    onToggle: (() -> Unit)? = null,
    color: Color = palette.fgMuted,
    caps: Boolean = false,
    icon: String? = null,
    menu: (@Composable ColumnScope.(dismiss: () -> Unit) -> Unit)? = null,
    action: (@Composable RowScope.() -> Unit)? = null
) {
    var held by remember { mutableStateOf(false) }
    val press = when {
        menu != null -> Modifier.combinedClickable(
            onLongClickLabel = LocalStrings.current.more,
            onLongClick = { held = true },
            onClick = { onToggle?.invoke() ?: run { held = true } }
        )
        onToggle != null -> Modifier.clickable(role = Role.Button, onClick = onToggle)
        else -> Modifier
    }
    val inset = if (LocalSheetPadded.current) 0.dp else Tokens.listPad
    Row(
        modifier.fillMaxWidth().padding(top = Tokens.sp4, end = inset),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
    ) {
        Row(
            Modifier.weight(
                1f
            ).heightIn(
                min = Tokens.touchMd
            ).then(press).then(
                onToggle?.let { Modifier.folds(open == true, it) } ?: Modifier
            ).padding(start = inset, end = Tokens.listPad, top = Tokens.sp4, bottom = Tokens.sp4),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
        ) {
            HeaderLead((open == true).takeIf { onToggle != null }, icon, color)
            HeaderText(label, caps, palette.fg.takeIf { icon != null } ?: color, Modifier.weight(1f, fill = false))
            if (count != null) Badge(count, BadgeTone.Quiet)
            if (menu != null) Box { Menu(held, { held = false }) { menu { held = false } } }
        }
        if (action != null) {
            CompositionLocalProvider(LocalContentColor provides palette.fgMuted, LocalRowEnd provides true) { action() }
        }
    }
}

/** Provide true on a page where every [Group] lies flat on the page, without a card. */
public val LocalFlatGroups: ProvidableCompositionLocal<Boolean> = staticCompositionLocalOf { false }

// The fill a row paints under itself (swipe rows need one): the card fill inside a Group card, else the page.
internal val LocalRowFill = staticCompositionLocalOf<Color?> { null }

/** The fill for the content of a row that can be swiped, so the action behind it stays hidden. */
@Composable
public fun rowFill(): Color = LocalRowFill.current ?: palette.bg

/**
 * A card around a few rows that belong together; use [lazyGroup] for a long list.
 *
 * @param content The rows, with a [Hairline] between them.
 * @sample io.github.anshuman13.tilework.samples.GroupSample
 */
@Composable
public fun Group(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    if (LocalFlatGroups.current) {
        Column(modifier.padding(bottom = Tokens.sp8).fillMaxWidth(), content = content)
        return
    }
    val shape = RoundedCornerShape(Tokens.radiusLg)
    CompositionLocalProvider(LocalRowFill provides palette.groupCard) {
        Column(
            modifier.padding(
                start = Tokens.listPad,
                end = Tokens.listPad,
                bottom = Tokens.sp8
            ).fillMaxWidth().clip(shape).background(palette.groupCard),
            content = content
        )
    }
}

private val CUT = Modifier.drawWithContent { clipRect { this@drawWithContent.drawContent() } }

/** Makes one item of a lazy list a slice of a [Group] card; [lazyGroup] does this for you. */
@Composable
public fun Modifier.groupSlice(first: Boolean, last: Boolean): Modifier {
    if (LocalFlatGroups.current) return padding(bottom = if (last) Tokens.sp8 else 0.dp).fillMaxWidth()
    val top = if (first) Tokens.radiusLg else 0.dp
    val bottom = if (last) Tokens.radiusLg else 0.dp
    // Only the ends need the rounded clip, which costs a layer; the rows between clip a swiped row while drawing.
    val cut = if (first || last) Modifier.clip(RoundedCornerShape(top, top, bottom, bottom)) else CUT
    return padding(
        start = Tokens.listPad,
        end = Tokens.listPad,
        bottom = if (last) Tokens.sp8 else 0.dp
    ).fillMaxWidth().then(cut).background(palette.groupCard)
}

/**
 * A [Group] card for a long list, with a [Hairline] between the rows. With a [limit] the first rows show, and a line
 * under them shows the rest.
 *
 * @param rows The rows.
 * @param key What tells one row from another.
 * @param lead Starts the lines after the leading icon of the rows.
 * @param limit The most rows; leave it out to show all.
 * @param onMore Runs after a tap on "Show 5 more"; raise [limit] here.
 * @param row Draws one row.
 * @sample io.github.anshuman13.tilework.samples.LazyGroupSample
 */
public fun <T> LazyListScope.lazyGroup(
    rows: List<T>,
    key: (T) -> Any,
    lead: Boolean = false,
    limit: Int = Int.MAX_VALUE,
    onMore: () -> Unit = {},
    row: @Composable (T) -> Unit
) {
    val rest = rows.size - limit
    itemsIndexed(rows.take(limit), key = { _, r -> key(r) }) { i, r ->
        Column(Modifier.groupSlice(i == 0, i == rows.lastIndex)) {
            if (i > 0) Hairline(lead = lead)
            val fill = if (LocalFlatGroups.current) LocalRowFill.current else palette.groupCard
            CompositionLocalProvider(LocalRowFill provides fill) { row(r) }
        }
    }
    if (rest > 0) item { GroupRest(rest, limit == 0, lead, onMore) }
}

@Composable
private fun GroupRest(rest: Int, only: Boolean, lead: Boolean, onMore: () -> Unit) =
    Column(Modifier.groupSlice(only, true)) {
        if (!only) Hairline(lead = lead)
        val start = Tokens.listPad + if (lead) Tokens.leadWidth + Tokens.sp8 else 0.dp
        MoreRow(LocalStrings.current.showMoreCount.replace("%s", "$rest"), onMore, start = start)
    }

/**
 * The line under a shortened list that shows all [n] rows.
 *
 * @param n How many rows there are.
 * @param start Where its text begins, to stay in line with the rows.
 * @sample io.github.anshuman13.tilework.samples.ShowAllSample
 */
@Composable
public fun ShowAll(n: Int, onClick: () -> Unit, modifier: Modifier = Modifier, start: Dp = Tokens.listPad): Unit =
    MoreRow(LocalStrings.current.showAllCount.replace("%s", "$n"), onClick, modifier, start)

/**
 * A muted line that shows more of what is above it, in words of your own; [ShowAll] has its words ready.
 *
 * @param text What a tap shows, such as "Show 5 more".
 * @param start Where its text begins, to stay in line with the rows.
 * @param wide Takes the full width; false is only as wide as the text.
 * @param icon The name of an icon before the text, such as an arrow when it leads to a page.
 * @sample io.github.anshuman13.tilework.samples.MoreRowSample
 */
@Composable
public fun MoreRow(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    start: Dp = Tokens.listPad,
    wide: Boolean = true,
    icon: String? = null
): Unit = Row(
    (if (wide) modifier.fillMaxWidth() else modifier).heightIn(min = Tokens.touch)
        .clickable(role = Role.Button, onClick = onClick)
        .padding(start = start, end = if (wide) Tokens.listPad else 0.dp),
    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
    verticalAlignment = Alignment.CenterVertically
) {
    if (icon != null) TileworkIcon(icon, null, Tokens.iconSm, tint = palette.fgMuted)
    Text(text, style = Type.subheadline, color = palette.fgMuted)
}

/**
 * The line between two rows; [lead] starts it after the leading icon.
 *
 * @param lead Starts the line after the leading icon of the rows.
 * @sample io.github.anshuman13.tilework.samples.GroupSample
 */
@Composable
public fun Hairline(modifier: Modifier = Modifier, lead: Boolean = false): Unit = HorizontalDivider(
    modifier.padding(start = Tokens.listPad + if (lead) Tokens.leadWidth + Tokens.sp8 else 0.dp),
    color = palette.border,
    thickness = Tokens.hairline
)

/**
 * One of several choices in a list, with a check mark when it is the chosen one.
 *
 * @param title The choice.
 * @param meta A muted line under it.
 * @param checked Whether it is the chosen one.
 * @param leading Stands before the text, such as an icon.
 * @param onClick Runs after a tap; null when it cannot be picked.
 * @sample io.github.anshuman13.tilework.samples.ChoiceRowSample
 */
@Composable
public fun ChoiceRow(
    title: CharSequence,
    meta: CharSequence? = null,
    checked: Boolean,
    onClick: (() -> Unit)?,
    modifier: Modifier = Modifier,
    leading: (@Composable () -> Unit)? = null
): Unit =
    ListRow(
        title,
        meta,
        leading,
        modifier = modifier,
        onClick = onClick,
        trailing = if (checked) {
            { TileworkIcon("check", LocalStrings.current.selected, Tokens.icon, tint = palette.fg) }
        } else {
            null
        }
    )

/**
 * What shows behind a row while it is swiped: the colour, icon and name of the action. [start] puts it on the left.
 *
 * @param background The fill.
 * @param icon The name of the icon.
 * @param text The name of the action.
 * @param tint The colour of the icon and the text.
 * @param start Puts both on the left, for a swipe to the right.
 * @sample io.github.anshuman13.tilework.samples.SwipeRowSample
 */
@Composable
public fun SwipeLabel(
    background: Color,
    modifier: Modifier = Modifier,
    icon: String? = null,
    text: String = "",
    tint: Color = Color.Unspecified,
    start: Boolean = false
) {
    Box(
        modifier.fillMaxSize().background(background).padding(horizontal = Tokens.sp8),
        contentAlignment = if (start) Alignment.CenterStart else Alignment.CenterEnd
    ) {
        if (icon != null) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (start) {
                    TileworkIcon(icon, null, Tokens.icon, tint = tint)
                    Text("  $text", color = tint, style = Type.callout)
                } else {
                    Text("$text  ", color = tint, style = Type.callout)
                    TileworkIcon(icon, null, Tokens.icon, tint = tint)
                }
            }
        }
    }
}

/** The usual [ListRow] `clamp` for long titles, where a tap opens a page with the full title. */
public const val ROW_TITLE_LINES: Int = 2

// Text centres in the row's minimum height; once it wraps the row grows and the slots stay in that first band. The
// state slot is at least rowStateW wide and grows to fit its state; a row without a state gives the text all the width.
/**
 * A row of a list; [title] and [meta] wrap. A long press opens [menu] unless [onLongClick] is set, and [toggle] makes
 * the row a switch. [oneLine] keeps both texts to one line each, for names such as file paths. Use [clamp] to cut the
 * title only where a tap shows all of it, [dense] or [compact] for lower rows, and [fitState] for a [state] narrower
 * than usual.
 *
 * @param title The main text. It wraps.
 * @param meta A muted line under it. It wraps too.
 * @param leading Stands before the text, such as an icon or an [Avatar].
 * @param leadMin The least width of [leading], so the texts of all rows line up.
 * @param state One badge or word for the state, near the end.
 * @param stateSlot Whether [state] is drawn.
 * @param fitState Lets [state] be narrower than usual.
 * @param trailing Stands at the end: a [Chevron], or two icon buttons at most.
 * @param menu The items behind a [MoreButton] at the end; a long press opens them too.
 * @param menuButton Draws that button; false leaves [menu] to the long press alone, for a list where each row has one.
 * @param oneLine Keeps both texts to one line each, for names such as file paths.
 * @param clamp The most lines of the title; only where a tap shows all of it.
 * @param metaClamp The most lines of [meta]; only where a tap shows all of it.
 * @param below A line of chips or badges under the texts.
 * @param strike Strikes the title through, for something finished.
 * @param muted Greys the title.
 * @param selected Shows the row as chosen.
 * @param compact The lowest row, 48dp.
 * @param dense A row of 56dp, also with a second line.
 * @param onClick Runs after a tap.
 * @param onLongClick Runs after a long press, in place of opening [menu].
 * @param toggle Makes the row a switch.
 * @sample io.github.anshuman13.tilework.samples.ListRowSample
 */
@Composable
public fun ListRow(
    title: CharSequence,
    meta: CharSequence? = null,
    leading: (@Composable () -> Unit)? = null,
    leadMin: Dp = Tokens.leadWidth,
    state: (@Composable RowScope.() -> Unit)? = null,
    stateSlot: Boolean = state != null,
    fitState: Boolean = false,
    trailing: (@Composable RowScope.() -> Unit)? = null,
    menu: (@Composable ColumnScope.(dismiss: () -> Unit) -> Unit)? = null,
    menuButton: Boolean = true,
    oneLine: Boolean = false,
    clamp: Int = Int.MAX_VALUE,
    metaClamp: Int = Int.MAX_VALUE,
    below: (@Composable RowScope.() -> Unit)? = null,
    strike: Boolean = false,
    muted: Boolean = false,
    selected: Boolean = false,
    compact: Boolean = false,
    dense: Boolean = false,
    modifier: Modifier = Modifier,
    onClick: (() -> Unit)? = null,
    onLongClick: (() -> Unit)? = null,
    toggle: Toggle? = null,
) {
    val menuOpen = remember { mutableStateOf(false) }
    val longClick = onLongClick ?: menu?.let { { menuOpen.value = true } }
    val click = when {
        toggle != null && onClick == null -> Modifier.toggleable(
            toggle.checked,
            enabled = toggle.enabled,
            role = Role.Switch,
            onValueChange = toggle.onChange
        )
        onClick != null || longClick != null -> Modifier.combinedClickable(onClick = {
            onClick?.invoke()
        }, onLongClick = longClick)
        else -> Modifier
    }
    val merge = (if (onClick == null) Modifier.semantics(mergeDescendants = true) {} else Modifier).chosen(selected)
        .swipeActions()
    val minH = if (compact) Tokens.touch else if (dense || meta.isNullOrEmpty()) Tokens.rowOne else Tokens.rowTwo
    val pad = if (compact || dense) Tokens.sp2 else Tokens.sp6
    // The band a one-line row fills. Short text centres the row as before; once the title or meta wraps, the row
    // aligns to its top and the slots stay centred in this first band.
    val band = Modifier.heightIn(min = minH - pad * 2)
    var titleLines by remember { mutableIntStateOf(1) }
    var metaLines by remember { mutableIntStateOf(1) }
    val wrapped = titleLines > 1 || metaLines > 1
    Row(
        modifier.fillMaxWidth().background(
            if (selected) palette.selected else Color.Transparent
        ).heightIn(min = minH).then(click).then(merge)
            .padding(start = Tokens.listPad, end = Tokens.listPad, top = pad, bottom = pad),
        verticalAlignment = if (wrapped) Alignment.Top else Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp8),
    ) {
        if (leading != null) {
            Box(band.widthIn(min = leadMin), contentAlignment = Alignment.Center) {
                CompositionLocalProvider(LocalContentColor provides palette.fgMuted) { leading() }
            }
        }
        Column(band.weight(1f), verticalArrangement = Arrangement.Center) {
            val color = if (strike || muted) palette.fgMuted else palette.fg
            val deco = if (strike) TextDecoration.LineThrough else null
            val metaColor = if (selected) palette.fgMutedSelected else palette.metaFg
            if (oneLine) {
                val inRow = onClick != null || longClick != null || toggle != null
                OneLine(title, style = Type.body, color = color, deco = deco, inRow = inRow, popup = longClick == null)
                if (!meta.isNullOrEmpty()) {
                    OneLine(meta, style = Type.meta, color = metaColor, inRow = inRow, popup = longClick == null)
                }
            } else {
                Text(
                    title.toAnnotated(),
                    style = Type.body,
                    color = color,
                    maxLines = clamp,
                    overflow = TextOverflow.Ellipsis,
                    textDecoration = deco,
                    onTextLayout = { r: TextLayoutResult -> titleLines = r.lineCount }
                )
                if (!meta.isNullOrEmpty()) {
                    Text(
                        meta.toAnnotated(),
                        style = Type.meta,
                        color = metaColor,
                        maxLines = metaClamp,
                        overflow = TextOverflow.Ellipsis,
                        onTextLayout = { metaLines = it.lineCount }
                    )
                }
            }
            if (below != null) {
                BelowTitle(below)
            }
            // It takes no room here, and opens under the texts.
            if (menu != null && !menuButton) {
                Menu(menuOpen.value, { menuOpen.value = false }) { menu { menuOpen.value = false } }
            }
        }
        if (stateSlot && state != null) {
            Row(
                if (fitState) band else band.widthIn(min = Tokens.rowStateW),
                horizontalArrangement = Arrangement.End,
                verticalAlignment = Alignment.CenterVertically
            ) {
                CompositionLocalProvider(LocalContentColor provides palette.fgMuted) { state?.invoke(this) }
            }
        }
        if (trailing != null) {
            Row(
                band,
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
            ) {
                CompositionLocalProvider(
                    LocalContentColor provides palette.fgMuted,
                    LocalRowEnd provides true
                ) { trailing() }
            }
        }
        if (toggle != null) {
            Box(band, contentAlignment = Alignment.Center) {
                Switch(
                    toggle.checked,
                    toggle.onChange.takeIf { onClick != null },
                    Modifier.semantics { if (onClick != null) contentDescription = title.toString() },
                    enabled = toggle.enabled,
                    colors = switchColors()
                )
            }
        }
        if (menu != null && menuButton) {
            Box(band, contentAlignment = Alignment.Center) {
                CompositionLocalProvider(LocalRowEnd provides true) { MoreButton(expanded = menuOpen, content = menu) }
            }
        }
    }
}

// What does not fit goes on the next line.
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun BelowTitle(content: @Composable RowScope.() -> Unit) = FlowRow(
    Modifier.fillMaxWidth().padding(top = Tokens.sp4),
    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
    itemVerticalAlignment = Alignment.CenterVertically
) { CompositionLocalProvider(LocalContentColor provides palette.fgMuted) { content() } }

// True inside a ListRow's trailing and menu slots. There a 48dp icon box (IconBtn, MoreButton, Chevron) reaches
// 8dp into the row's 16dp end margin, so every trailing glyph sits on one line while text, badges and buttons keep
// the margin.
internal val LocalRowEnd = staticCompositionLocalOf { false }

@Composable
internal fun rowEndShift(): Modifier = if (LocalRowEnd.current) Modifier.offset(x = Tokens.sp4) else Modifier

private fun CharSequence.toAnnotated() = this as? AnnotatedString ?: AnnotatedString(toString())

/**
 * Text that must stay on one line, such as a tab, a chip or a chart label. A cut text opens to wrap on tap and folds on
 * a second tap. In a clickable row ([inRow]) the row keeps its tap and a long press shows the full text in a popup; set
 * [popup] to false where the long press opens a menu. [lines] is how many show before the text is cut.
 *
 * @param style The style of the text.
 * @param color The colour of the text.
 * @param deco A line under or through the text.
 * @param inRow Leaves the tap to the row around it.
 * @param popup Shows the full text after a long press.
 * @param lines The most lines before it is cut.
 * @param align Where the text sits in its width.
 * @sample io.github.anshuman13.tilework.samples.OneLineSample
 */
@Composable
public fun OneLine(
    text: CharSequence,
    modifier: Modifier = Modifier,
    style: TextStyle = Type.body,
    color: Color = palette.fg,
    deco: TextDecoration? = null,
    inRow: Boolean = false,
    popup: Boolean = inRow,
    lines: Int = 1,
    align: TextAlign? = null,
): Unit = CutText(text, modifier, Modifier, style, color, deco, inRow, popup, lines, align)

// [textModifier] goes on the text itself, so TalkBack reads what it says together with the text.
@Composable
private fun CutText(
    text: CharSequence,
    modifier: Modifier = Modifier,
    textModifier: Modifier = Modifier,
    style: TextStyle = Type.body,
    color: Color = palette.fg,
    deco: TextDecoration? = null,
    inRow: Boolean = false,
    popup: Boolean = inRow,
    lines: Int = 1,
    align: TextAlign? = null
) {
    val full = text.toAnnotated()
    var cut by remember(full) { mutableStateOf(false) }
    var open by remember(full) { mutableStateOf(false) }
    var shown by remember(full) { mutableStateOf(false) }
    val label = LocalStrings.current.let { if (open) it.fold else it.showAll }
    val act = if (inRow) {
        Modifier.showsAll(full, popup && cut) { shown = true }
    } else {
        Modifier.unfolds(label, cut || open) { open = !open }
    }
    Box(modifier) {
        Text(
            full,
            textModifier.then(act),
            style = style,
            color = color,
            maxLines = if (open) Int.MAX_VALUE else lines,
            overflow = TextOverflow.Ellipsis,
            textDecoration = deco,
            onTextLayout = { if (!open) cut = it.isCut() },
            textAlign = align,
        )
        FullTextPopup(shown, full, style) { shown = false }
    }
}

private fun TextLayoutResult.isCut() = hasVisualOverflow || isLineEllipsized(lineCount - 1)

private fun Modifier.showsAll(text: AnnotatedString, on: Boolean, onHold: () -> Unit) =
    if (on) pointerInput(text) { onLongPressOnly(onHold) } else this

private fun Modifier.unfolds(label: String, on: Boolean, onTap: () -> Unit) =
    if (on) clickable(onClickLabel = label, onClick = onTap) else this

@Composable
private fun FullTextPopup(shown: Boolean, text: AnnotatedString, style: TextStyle, onDismiss: () -> Unit) {
    if (!shown) return
    Popup(onDismissRequest = onDismiss, properties = PopupProperties(focusable = true)) {
        Text(
            text,
            Modifier.widthIn(max = Tokens.sidebarW).background(palette.raised, RoundedCornerShape(Tokens.radiusSm))
                .border(Tokens.hairline, palette.border, RoundedCornerShape(Tokens.radiusSm)).padding(Tokens.sp8),
            style = style,
            color = palette.fg,
        )
    }
}

// Sees a long-press without taking a short tap from the row underneath; after a long-press it takes the rest of
// the gesture, so the row does not also count it as a tap.
private suspend fun PointerInputScope.onLongPressOnly(onLong: () -> Unit) = awaitEachGesture {
    awaitFirstDown(requireUnconsumed = false)
    val up = withTimeoutOrNull(viewConfiguration.longPressTimeoutMillis) { waitForUpOrCancellation() }
    if (up != null) return@awaitEachGesture
    onLong()
    do {
        val e = awaitPointerEvent()
        e.changes.forEach { it.consume() }
    } while (e.changes.any { it.pressed })
}

/**
 * A short word in the state or trailing slot of a [ListRow].
 *
 * @param color The colour of the text.
 * @sample io.github.anshuman13.tilework.samples.RowLabelSample
 */
@Composable
public fun RowLabel(text: String, modifier: Modifier = Modifier, color: Color = palette.fgMuted): Unit =
    Text(text, modifier, style = Type.label, color = color, maxLines = 1)

/**
 * A time at the start or the end of a [ListRow]. Its place is as wide as a clock time and grows with the text size, so
 * the titles beside a column of times stay in line.
 *
 * @param text A short time, such as "9:05" or "2 h".
 * @param color The colour of the text.
 * @sample io.github.anshuman13.tilework.samples.RowTimeSample
 */
@Composable
public fun RowTime(text: String, modifier: Modifier = Modifier, color: Color = palette.fgMuted) {
    val scale = LocalDensity.current.fontScale.coerceAtLeast(1f)
    Text(
        text,
        modifier.widthIn(min = Tokens.controlMd * scale),
        style = Type.meta.copy(fontFeatureSettings = "tnum"),
        color = color,
        textAlign = TextAlign.End,
        maxLines = 1,
        softWrap = false
    )
}

/**
 * A mark at the start of a [ListRow] that can be tapped by itself, such as a ring that finishes a task. Its touch area
 * is 48dp, and it takes no more room than an icon.
 *
 * @param label What a tap does. TalkBack reads it.
 * @param mark The mark, such as a [TileworkIcon].
 * @sample io.github.anshuman13.tilework.samples.MarkButtonSample
 */
@Composable
public fun MarkButton(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    mark: @Composable () -> Unit
): Unit = Box(modifier.size(Tokens.leadWidth), contentAlignment = Alignment.Center) {
    Box(
        Modifier.requiredSize(Tokens.touch).clickable(
            interactionSource = remember { MutableInteractionSource() },
            indication = ripple(bounded = false, radius = Tokens.controlMd / 2),
            onClickLabel = label,
            role = Role.Button,
            onClick = onClick
        ).semantics { contentDescription = label },
        contentAlignment = Alignment.Center
    ) { mark() }
}

/** A muted line that starts with a state in its [color], for the `meta` of a [ListRow]: "Late · 2 days". */
public fun stateLine(state: String, color: Color, rest: String = ""): AnnotatedString = buildAnnotatedString {
    withStyle(SpanStyle(color = color)) { append(state) }
    if (rest.isNotEmpty()) append(" · $rest")
}

/**
 * A spinner with a line of text, in the place of a page or list that is still loading.
 *
 * @param text What is loading, such as "Loading notes".
 * @param small Fits it in a list; false fills a page, with the spinner where [EmptyState] has its text.
 * @sample io.github.anshuman13.tilework.samples.LoadingSample
 */
@Composable
public fun Loading(text: String, modifier: Modifier = Modifier, small: Boolean = true) {
    Column(
        if (small) {
            modifier.fillMaxWidth().padding(horizontal = Tokens.sp8, vertical = Tokens.sp24)
        } else {
            modifier.thirdDown()
        },
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(Tokens.sp6)
    ) {
        Spinner()
        Text(text, style = Type.subheadline, color = palette.fgMuted, textAlign = TextAlign.Center)
    }
}

/**
 * What a list or page shows when it has nothing; [small] = false fills a whole page.
 *
 * @param title What is missing, such as "No notes yet".
 * @param hint What will show here, or what to do.
 * @param icon The name of an icon above the title.
 * @param small Fits it in a list; false fills a page.
 * @param action One button.
 * @sample io.github.anshuman13.tilework.samples.EmptyStateSample
 */
@Composable
public fun EmptyState(
    title: String,
    modifier: Modifier = Modifier,
    hint: String? = null,
    icon: String? = null,
    small: Boolean = true,
    action: (@Composable () -> Unit)? = null
) {
    Column(
        if (small) {
            modifier.fillMaxWidth().padding(horizontal = Tokens.sp8, vertical = Tokens.sp12)
        } else {
            modifier.thirdDown()
        },
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(Tokens.sp2),
    ) {
        if (icon != null) {
            TileworkIcon(
                icon,
                null,
                if (small) Tokens.iconLg else Tokens.iconXl,
                Modifier.padding(bottom = Tokens.sp2),
                palette.fgMuted
            )
        }
        Text(
            title,
            Modifier.widthIn(max = Tokens.emptyHint),
            style = Type.body,
            color = palette.fg,
            textAlign = TextAlign.Center
        )
        if (hint != null) {
            Text(
                hint,
                Modifier.widthIn(max = Tokens.emptyHint),
                style = Type.subheadline,
                color = palette.fgMuted,
                textAlign = TextAlign.Center
            )
        }
        if (action != null) {
            Spacer(Modifier.height(Tokens.sp4))
            action()
        }
    }
}

// The line of a page starts a third down the window, below the header, so it is in one place on every page.
@Composable
private fun Modifier.thirdDown(): Modifier {
    val window = with(LocalDensity.current) { LocalWindowInfo.current.containerSize.height.toDp() }
    val third = (window / PAGE_THIRD - Tokens.tabbarH).coerceAtLeast(Tokens.sp12)
    return fillMaxSize().padding(horizontal = Tokens.listPad).padding(bottom = Tokens.sp12).downBy(third)
}

// Moves the content down, but less when it then would not fit.
private fun Modifier.downBy(most: Dp) = layout { content, room ->
    val shown = content.measure(room.copy(minHeight = 0))
    val free = if (room.hasBoundedHeight) maxOf(0, room.maxHeight - shown.height) else Int.MAX_VALUE
    val top = minOf(most.roundToPx(), free)
    layout(shown.width, maxOf(shown.height + top, room.minHeight)) { shown.place(0, top) }
}

/**
 * A card with an outline and padding for content that is not a list of rows.
 *
 * @sample io.github.anshuman13.tilework.samples.PanelSample
 */
@Composable
public fun Panel(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    val shape = RoundedCornerShape(Tokens.radiusLg)
    Column(
        modifier.fillMaxWidth().clip(
            shape
        ).background(palette.groupCard).border(BorderStroke(Tokens.hairline, palette.border), shape)
            .padding(Tokens.sp8),
        verticalArrangement = Arrangement.spacedBy(Tokens.sp6),
        content = content
    )
}

/** The fill and outline of a box for raw output or code; pass [palette]. */
public fun Modifier.well(c: TileworkColors): Modifier {
    val shape = RoundedCornerShape(Tokens.radiusSm)
    return fillMaxWidth().clip(
        shape
    ).background(c.containerLowest).border(BorderStroke(Tokens.hairline, c.border), shape)
}
