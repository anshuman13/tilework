package io.github.anshuman13.tilework

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.LayoutDirection
import java.time.LocalDate
import java.time.LocalTime
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle

private const val DISABLED_ALPHA = 0.5f

// The box of a TextField for a value that is picked, not typed.
@Composable
private fun PickBox(
    label: String,
    value: String?,
    placeholder: String,
    icon: String,
    enabled: Boolean,
    error: String?,
    role: Role,
    onClick: () -> Unit
) {
    val c = palette
    val interaction = remember { MutableInteractionSource() }
    val focused by interaction.collectIsFocusedAsState()
    val shape = RoundedCornerShape(Tokens.radius)
    Row(
        Modifier.fillMaxWidth().heightIn(min = Tokens.touch).clip(shape).background(c.sunken)
            .border(Tokens.hairline, fieldBorder(focused, error != null, c), shape)
            .clickable(interaction, ripple(), enabled = enabled, role = role, onClick = onClick)
            .semantics {
                contentDescription = label
                stateDescription = value ?: placeholder
                if (error != null) error(error)
            }.padding(horizontal = Tokens.sp6, vertical = Tokens.sp4),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
    ) {
        Text(value ?: placeholder, Modifier.weight(1f), color = if (value == null) c.fgMuted else c.fg)
        TileworkIcon(icon, null, Tokens.icon, tint = c.fgMuted)
    }
}

/**
 * One pick out of a list that opens as a menu; use [Combobox] when the list is long enough to search.
 *
 * @param items The choices, in the order they show.
 * @param selected The `id` of the chosen one; null for none.
 * @param onSelect Gets the `id` of the choice that was tapped.
 * @sample io.github.anshuman13.tilework.samples.SelectSample
 */
@Composable
public fun Select(
    items: List<Choice>,
    selected: String?,
    onSelect: (String) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    placeholder: String = LocalStrings.current.choose,
    hint: String? = null,
    error: String? = null,
    enabled: Boolean = true,
) {
    var open by remember { mutableStateOf(false) }
    FieldColumn(label, hint, error, modifier, enabled, readLabel = false) {
        Box {
            val value = items.find { it.id == selected }?.label
            PickBox(label, value, placeholder, "chevron-down", enabled, error, Role.DropdownList) { open = true }
            Menu(open, { open = false }) {
                items.forEach { item ->
                    val on = item.id == selected
                    MenuItem(
                        item.label,
                        "",
                        {
                            open = false
                            onSelect(item.id)
                        },
                        Modifier.semantics { this.selected = on },
                        enabled = item.enabled,
                        checked = on
                    )
                }
            }
        }
    }
}

internal fun matching(items: List<Choice>, query: String): List<Choice> = query.trim().let { q ->
    items.filter { it.label.contains(q, ignoreCase = true) || it.hint?.contains(q, ignoreCase = true) == true }
}

@Composable
private fun PickSheet(
    label: String,
    items: List<Choice>,
    onDismiss: () -> Unit,
    action: (@Composable () -> Unit)? = null,
    row: @Composable (Choice) -> Unit
) {
    var query by remember { mutableStateOf("") }
    val shown = remember(items, query) { matching(items, query) }
    Sheet(onDismiss, label, padded = false, action = action) {
        SearchField(query, { query = it }, LocalStrings.current.search)
        if (shown.isEmpty()) EmptyState(LocalStrings.current.noMatches)
        LazyColumn(Modifier.fillMaxWidth().heightIn(max = Tokens.scrollMax).keepScrollInside()) {
            items(shown, key = { it.id }) { row(it) }
        }
    }
}

/**
 * One pick out of a long list, in a sheet with a search field.
 *
 * @param items The choices, in the order they show.
 * @param selected The `id` of the chosen one; null for none.
 * @param onSelect Gets the `id` of the choice that was tapped.
 * @sample io.github.anshuman13.tilework.samples.ComboboxSample
 */
@Composable
public fun Combobox(
    items: List<Choice>,
    selected: String?,
    onSelect: (String) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    placeholder: String = LocalStrings.current.choose,
    hint: String? = null,
    error: String? = null,
    enabled: Boolean = true,
) {
    var open by remember { mutableStateOf(false) }
    FieldColumn(label, hint, error, modifier, enabled, readLabel = false) {
        val value = items.find { it.id == selected }?.label
        PickBox(label, value, placeholder, "chevron-down", enabled, error, Role.DropdownList) { open = true }
    }
    if (open) {
        PickSheet(label, items, { open = false }) { item ->
            val pick = {
                open = false
                onSelect(item.id)
            }
            ChoiceRow(
                item.label,
                item.hint,
                item.id == selected,
                pick.takeIf { item.enabled },
                if (item.enabled) Modifier else Modifier.alpha(DISABLED_ALPHA).semantics { disabled() }
            )
        }
    }
}

/**
 * Several picks out of a long list, in a sheet with a search field; each tap applies at once.
 *
 * @param items The choices, in the order they show.
 * @param selected The `id` of every chosen one.
 * @param onSelect Gets the new set after each tap.
 * @sample io.github.anshuman13.tilework.samples.MultiComboboxSample
 */
@Composable
public fun MultiCombobox(
    items: List<Choice>,
    selected: Set<String>,
    onSelect: (Set<String>) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    placeholder: String = LocalStrings.current.choose,
    hint: String? = null,
    error: String? = null,
    enabled: Boolean = true,
) {
    var open by remember { mutableStateOf(false) }
    val s = LocalStrings.current
    FieldColumn(label, hint, error, modifier, enabled, readLabel = false) {
        val value = when (selected.size) {
            0 -> null
            1 -> items.find { it.id in selected }?.label
            else -> s.chosenCount.replace("%s", "${selected.size}")
        }
        PickBox(label, value, placeholder, "chevron-down", enabled, error, Role.DropdownList) { open = true }
    }
    if (open) {
        PickSheet(
            label,
            items,
            { open = false },
            { Button(s.done, { open = false }) }
        ) { item ->
            Checkbox(
                item.id in selected,
                { onSelect(if (it) selected + item.id else selected - item.id) },
                item.label,
                Modifier.padding(horizontal = Tokens.listPad),
                hint = item.hint,
                enabled = item.enabled
            )
        }
    }
}

// A number outside the range counts as the nearest end, so the caller never gets a value it has to refuse.
internal fun numberIn(text: String, range: IntRange): Int? =
    text.toBigIntegerOrNull()?.coerceIn(range.first.toBigInteger(), range.last.toBigInteger())?.toInt()

/**
 * A whole number with buttons for one [step] less or more; what is typed is kept inside [range].
 *
 * @param value The number; null while the box is empty.
 * @param onValueChange Gets the number, already inside [range]; null when the box is emptied.
 * @param range The lowest and the highest number.
 * @param step How much one tap on a button adds or takes away.
 * @sample io.github.anshuman13.tilework.samples.NumberFieldSample
 */
@Composable
public fun NumberField(
    value: Int?,
    onValueChange: (Int?) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    range: IntRange = 0..Int.MAX_VALUE,
    step: Int = 1,
    placeholder: String = "",
    hint: String? = null,
    error: String? = null,
    enabled: Boolean = true,
) {
    var typed by remember { mutableStateOf(value?.toString().orEmpty()) }
    val shown = if (numberIn(typed, range) == value) typed else value?.toString().orEmpty()
    val s = LocalStrings.current

    fun move(by: Int) {
        val next = value?.let { it.toLong() + by } ?: 0L
        val number = next.coerceIn(range.first.toLong(), range.last.toLong()).toInt()
        typed = "$number"
        onValueChange(number)
    }
    TextField(
        shown,
        { text ->
            if (text.withIndex().all { (i, ch) -> ch in '0'..'9' || (ch == '-' && i == 0 && range.first < 0) }) {
                typed = text
                onValueChange(numberIn(text, range))
            }
        },
        modifier.onFocusChanged { if (!it.hasFocus) typed = value?.toString().orEmpty() },
        placeholder = placeholder,
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
        trailing = {
            Row {
                val less = value == null || value > range.first
                val more = value == null || value < range.last
                IconBtn("remove", s.decrease, { move(-step) }, enabled = enabled && less)
                IconBtn("add", s.increase, { move(step) }, enabled = enabled && more)
            }
        },
        enabled = enabled,
        label = label,
        hint = hint,
        error = error
    )
}

/**
 * A one-time code of [length] digits, one box for each; [onDone] gets the code when the last digit is in.
 *
 * @param value The digits so far.
 * @param onValueChange Gets the digits after every change.
 * @param length How many digits the code has.
 * @param onDone Gets the code when the last digit is in.
 * @sample io.github.anshuman13.tilework.samples.CodeFieldSample
 */
@Composable
public fun CodeField(
    value: String,
    onValueChange: (String) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    length: Int = 6,
    onDone: ((String) -> Unit)? = null,
    hint: String? = null,
    error: String? = null,
    enabled: Boolean = true,
) {
    val c = palette
    val interaction = remember { MutableInteractionSource() }
    val focused by interaction.collectIsFocusedAsState()
    val side = if (LocalLayoutDirection.current == LayoutDirection.Ltr) Alignment.Start else Alignment.End
    FieldColumn(label, hint, error, modifier, enabled, readLabel = false) {
        BasicTextField(
            TextFieldValue(value, TextRange(value.length)),
            { typed ->
                val code = typed.text.filter { it in '0'..'9' }.take(length)
                if (code != value) {
                    onValueChange(code)
                    if (code.length == length) onDone?.invoke(code)
                }
            },
            Modifier.fillMaxWidth().semantics { contentDescription = label },
            enabled = enabled,
            singleLine = true,
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.NumberPassword),
            interactionSource = interaction,
            decorationBox = {
                // A code reads from the left in every language, but stands on the side of its label.
                CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
                    Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(Tokens.sp4, side)) {
                        repeat(length) { i ->
                            val shape = RoundedCornerShape(Tokens.radius)
                            val here = focused && i == value.length.coerceAtMost(length - 1)
                            Box(
                                Modifier.weight(1f, fill = false).widthIn(max = Tokens.touch).fillMaxWidth()
                                    .heightIn(min = Tokens.touch).clip(shape).background(c.sunken)
                                    .border(Tokens.hairline, fieldBorder(here, error != null, c), shape),
                                contentAlignment = Alignment.Center
                            ) { Text(value.getOrNull(i)?.toString().orEmpty(), style = Type.headline) }
                        }
                    }
                }
            }
        )
    }
}

internal fun mediumDate(day: LocalDate): String =
    day.format(DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM))

private fun shortTime(time: LocalTime): String = time.format(DateTimeFormatter.ofPattern("HH:mm"))

/**
 * A day, picked in a [DateDialog]; with [clearable] the dialog can also take the day away.
 *
 * @param value The day; null for none.
 * @param onValueChange Gets the picked day, or null when it is cleared.
 * @param format Writes the day in the box.
 * @param clearable Gives the dialog a Clear button in place of Cancel.
 * @sample io.github.anshuman13.tilework.samples.DateFieldSample
 */
@Composable
public fun DateField(
    value: LocalDate?,
    onValueChange: (LocalDate?) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    placeholder: String = LocalStrings.current.choose,
    format: (LocalDate) -> String = ::mediumDate,
    clearable: Boolean = false,
    hint: String? = null,
    error: String? = null,
    enabled: Boolean = true,
) {
    var open by remember { mutableStateOf(false) }
    val s = LocalStrings.current
    FieldColumn(label, hint, error, modifier, enabled, readLabel = false) {
        PickBox(label, value?.let(format), placeholder, "calendar", enabled, error, Role.Button) { open = true }
    }
    if (open) {
        DateDialog(
            value ?: LocalDate.now(),
            s.ok,
            if (clearable) s.clear else s.cancel,
            {
                open = false
                if (it != null) onValueChange(it)
            },
            {
                open = false
                if (clearable) onValueChange(null)
            },
            { open = false }
        )
    }
}

/**
 * A period from one day to another, picked in a [DateRangeDialog]; [clearable] is as in [DateField].
 *
 * @param value The first and the last day; null for none.
 * @param onValueChange Gets the picked period, or null when it is cleared.
 * @param format Writes each of the two days in the box.
 * @param clearable Gives the dialog a Clear button in place of Cancel.
 * @sample io.github.anshuman13.tilework.samples.DateRangeFieldSample
 */
@Composable
public fun DateRangeField(
    value: ClosedRange<LocalDate>?,
    onValueChange: (ClosedRange<LocalDate>?) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    placeholder: String = LocalStrings.current.choose,
    format: (LocalDate) -> String = ::mediumDate,
    clearable: Boolean = false,
    hint: String? = null,
    error: String? = null,
    enabled: Boolean = true,
) {
    var open by remember { mutableStateOf(false) }
    val s = LocalStrings.current
    FieldColumn(label, hint, error, modifier, enabled, readLabel = false) {
        val words = value?.let { "${format(it.start)} - ${format(it.endInclusive)}" }
        PickBox(label, words, placeholder, "calendar", enabled, error, Role.Button) { open = true }
    }
    if (open) {
        DateRangeDialog(
            value,
            s.ok,
            if (clearable) s.clear else s.cancel,
            {
                open = false
                onValueChange(it)
            },
            {
                open = false
                if (clearable) onValueChange(null)
            },
            { open = false }
        )
    }
}

/**
 * A time of day on a 24-hour clock, picked in a [TimeDialog].
 *
 * @param value The time; null for none.
 * @param onValueChange Gets the picked time.
 * @sample io.github.anshuman13.tilework.samples.TimeFieldSample
 */
@Composable
public fun TimeField(
    value: LocalTime?,
    onValueChange: (LocalTime) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    placeholder: String = LocalStrings.current.choose,
    hint: String? = null,
    error: String? = null,
    enabled: Boolean = true,
) {
    var open by remember { mutableStateOf(false) }
    val s = LocalStrings.current
    FieldColumn(label, hint, error, modifier, enabled, readLabel = false) {
        PickBox(label, value?.let(::shortTime), placeholder, "clock", enabled, error, Role.Button) { open = true }
    }
    if (open) {
        val from = value ?: LocalTime.now()
        TimeDialog(
            label,
            from.hour,
            from.minute,
            s.ok,
            s.cancel,
            { h, m ->
                open = false
                onValueChange(LocalTime.of(h, m))
            },
            { open = false },
            { open = false }
        )
    }
}
