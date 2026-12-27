package io.github.anshuman13.tilework

import android.os.Build
import android.view.WindowManager
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.DialogWindowProvider
import androidx.compose.ui.window.Dialog as WindowDialog

/** One value of a [Picker]. */
@Immutable
public class PickItem(
    /** What `onPick` gets when this is tapped. */
    public val id: String,
    /** The name that shows. */
    public val label: String,
    /** The name of an icon before it. */
    public val icon: String? = null,
    /** The colour of the icon, such as that of a state. */
    public val tint: Color? = null,
    /** A muted line under the name. */
    public val hint: String? = null,
    /** A heading over it, for a list of unlike things. */
    public val heading: String? = null
)

/**
 * Picks the value of one property, such as a state or a project, in a card over the page. A tap picks, and the page
 * shows it at once. For a field in a form use [Select] or [Combobox].
 *
 * @param title The name of the property.
 * @param items The values, in the order they show.
 * @param selected The `id`s of the values it has now.
 * @param onPick Gets the `id` of the value that was tapped. Close the picker here, unless it can have [several].
 * @param onDismiss Runs when it is closed without a pick.
 * @param several Several can be on together: a tap turns one on or off, and the card stays.
 * @param search Puts a search field over the values, for a list that does not fit on the screen.
 * @sample io.github.anshuman13.tilework.samples.PickerSample
 */
@Composable
public fun Picker(
    title: String,
    items: List<PickItem>,
    selected: Set<String>,
    onPick: (String) -> Unit,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    several: Boolean = false,
    search: Boolean = false
) {
    var query by remember { mutableStateOf("") }
    val shown = remember(items, query) { items.filter { it.label.contains(query.trim(), ignoreCase = true) } }
    val look = themeShape.picker
    val c = palette
    WindowDialog(onDismiss, DialogProperties(usePlatformDefaultWidth = false)) {
        Behind(look)
        Surface(
            modifier.safeDrawingPadding().padding(look.margin).widthIn(max = look.maxWidth ?: Dp.Unspecified)
                .fillMaxWidth(),
            shape = RoundedCornerShape(look.corner),
            color = look.fill(c),
            contentColor = c.fg,
            shadowElevation = Tokens.elev3
        ) {
            Column(Modifier.padding(bottom = Tokens.sp4)) {
                PickHead(title, look, onDismiss)
                if (search) SearchField(query, { query = it }, LocalStrings.current.search, raised = true)
                if (shown.isEmpty()) EmptyState(LocalStrings.current.noMatches)
                LazyColumn(Modifier.fillMaxWidth().heightIn(max = Tokens.scrollMax)) {
                    items(shown, key = { it.id }) { item ->
                        Column {
                            item.heading?.let { PickHeading(it, look.side) }
                            PickRow(item, item.id in selected, several, look) { onPick(item.id) }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun PickHead(title: String, look: PickerShape, onDismiss: () -> Unit) = Row(
    Modifier.fillMaxWidth()
        .padding(start = look.side, top = look.headTop, end = look.headEnd, bottom = look.headBottom),
    verticalAlignment = Alignment.CenterVertically
) {
    Text(
        title,
        Modifier.weight(1f).semantics { heading() },
        color = look.titleInk(palette),
        style = Type.headline
    )
    val close = LocalStrings.current.close
    when (look.close) {
        CloseLook.Plain -> IconBtn("close", close, onDismiss)
        CloseLook.Round -> RoundBtn("close", close, onDismiss, filled = true)
    }
}

@Composable
private fun PickHeading(text: String, side: Dp) = Text(
    text,
    Modifier.padding(start = side, top = Tokens.sp12, end = side, bottom = Tokens.sp4).semantics { heading() },
    style = Type.callout.copy(fontWeight = FontWeight.SemiBold),
    color = palette.fgQuiet
)

// The page behind is dimmed, and blurred where the phone can.
@Composable
private fun Behind(look: PickerShape) {
    val window = (LocalView.current.parent as? DialogWindowProvider)?.window ?: return
    val blur = with(LocalDensity.current) { look.blur.roundToPx() }
    SideEffect {
        look.dim?.let { window.setDimAmount(it) }
        if (blur > 0 && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            window.addFlags(WindowManager.LayoutParams.FLAG_BLUR_BEHIND)
            window.attributes = window.attributes.apply { blurBehindRadius = blur }
        }
    }
}

@Composable
private fun PickRow(item: PickItem, on: Boolean, several: Boolean, look: PickerShape, onClick: () -> Unit) {
    val lead: (@Composable () -> Unit)? =
        item.icon?.let { { TileworkIcon(it, null, Tokens.icon, tint = item.tint ?: palette.fgMuted) } }
    when {
        look.rows == PickRows.Plain -> PlainRow(item, on, several, look, lead, onClick)
        several -> ListRow(
            item.label,
            item.hint,
            lead,
            trailing = { TickMark(on) },
            selected = false,
            onClick = onClick,
            modifier = Modifier.semantics { toggleableState = ToggleableState(on) }
        )
        else -> ChoiceRow(item.label, item.hint, on, onClick, leading = lead)
    }
}

@Composable
private fun PlainRow(
    item: PickItem,
    on: Boolean,
    several: Boolean,
    look: PickerShape,
    lead: (@Composable () -> Unit)?,
    onClick: () -> Unit
) {
    val act = if (several) {
        Modifier.toggleable(on, role = Role.Checkbox) { onClick() }
    } else {
        Modifier.selectable(on, role = Role.RadioButton, onClick = onClick)
    }
    Row(
        act.fillMaxWidth().heightIn(min = look.rowHeight).padding(horizontal = look.side, vertical = Tokens.sp2),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
    ) {
        lead?.invoke()
        Column(Modifier.weight(1f)) {
            Text(item.label, style = Type.body)
            if (item.hint != null) Text(item.hint, style = Type.subheadline, color = palette.fgMuted)
        }
        if (on) TileworkIcon("check", null, Tokens.icon, tint = palette.fgStrong)
    }
}

/** One thing a list can be filtered by, in a [FilterSheet]. */
@Immutable
public class FilterItem(
    /** The name of the property. */
    public val label: String,
    /** The name of an icon before it. */
    public val icon: String? = null,
    /** The values it is filtered by now, as text; null while it is off. */
    public val value: String? = null,
    /** Opens the [Picker] with its values. */
    public val onClick: () -> Unit
)

/**
 * All that a list can be filtered by, with what is on now. A tap on one opens a [Picker] with its values. Open it from
 * the filter button of [Tabs] or of a [SearchField].
 *
 * @param filters The properties, the most used first.
 * @param onDismiss Runs when the sheet is closed.
 * @param onClear Takes all filters away; null while none is on.
 * @param search Puts a search field over them, for more than fit on the screen.
 * @sample io.github.anshuman13.tilework.samples.FilterSheetSample
 */
@Composable
public fun FilterSheet(
    filters: List<FilterItem>,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    onClear: (() -> Unit)? = null,
    search: Boolean = false
) {
    var query by remember { mutableStateOf("") }
    val shown = filters.filter { it.label.contains(query.trim(), ignoreCase = true) }
    val s = LocalStrings.current
    Sheet(
        onDismiss,
        s.filters,
        modifier,
        padded = false,
        full = search,
        action = onClear?.let { { Button(s.clearAll, it, variant = ButtonVariant.Plain) } }
    ) {
        if (search) SearchField(query, { query = it }, s.search)
        if (shown.isEmpty()) EmptyState(s.noMatches)
        shown.forEach { f ->
            ListRow(
                f.label,
                leading = f.icon?.let { { TileworkIcon(it, null, Tokens.icon) } },
                meta = f.value,
                trailing = { Chevron() },
                onClick = f.onClick
            )
        }
    }
}
