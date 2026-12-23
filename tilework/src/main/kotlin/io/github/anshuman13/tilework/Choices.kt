package io.github.anshuman13.tilework

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.triStateToggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CheckboxDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.RadioButton
import androidx.compose.material3.RadioButtonDefaults
import androidx.compose.material3.SliderDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.MeasurePolicy
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.offset
import kotlin.math.roundToInt
import androidx.compose.material3.RangeSlider as M3RangeSlider
import androidx.compose.material3.Slider as M3Slider
import androidx.compose.material3.TriStateCheckbox as M3TriStateCheckbox

private const val DISABLED_ALPHA = 0.5f
private const val PERCENT = 100

/** One pick in a [RadioGroup], [SegmentedControl], [Select] or [Combobox]. */
@Immutable
public data class Choice(
    /** What `onSelect` gets when this is picked. */
    public val id: String,
    /** The name that shows. */
    public val label: String,
    /** A second line; only where the choices are a list. */
    public val hint: String? = null,
    /** Whether it can be picked. */
    public val enabled: Boolean = true
)

/**
 * One pick out of a few that all stay in view; use [Select] for more than about five.
 *
 * @param items The choices, in the order they show.
 * @param selected The `id` of the chosen one; null for none.
 * @param onSelect Gets the `id` of the choice that was tapped.
 * @sample io.github.anshuman13.tilework.samples.RadioGroupSample
 */
@Composable
public fun RadioGroup(
    items: List<Choice>,
    selected: String?,
    onSelect: (String) -> Unit,
    modifier: Modifier = Modifier,
    label: String? = null,
    hint: String? = null,
    error: String? = null,
    enabled: Boolean = true,
): Unit = FieldColumn(label, hint, error, modifier, enabled) {
    Column(Modifier.selectableGroup()) {
        for (item in items) {
            key(item.id) {
                val on = item.id == selected
                val can = enabled && item.enabled
                ChoiceLine(
                    item.label,
                    item.hint,
                    null,
                    ChoiceSize.Md,
                    // The whole group is already faded when it is off.
                    item.enabled || !enabled,
                    Modifier,
                    Modifier.selectable(on, enabled = can, role = Role.RadioButton, onClick = { onSelect(item.id) }),
                    trailing = false
                ) {
                    RadioButton(
                        on,
                        null,
                        enabled = can,
                        colors = RadioButtonDefaults.colors(
                            selectedColor = palette.primary,
                            unselectedColor = palette.borderStrong,
                            disabledSelectedColor = palette.primary,
                            disabledUnselectedColor = palette.borderStrong
                        )
                    )
                }
            }
        }
    }
}

/**
 * The checkbox above a list of checkboxes; [checked] is null when only some of them are on.
 *
 * @param checked On, off, or null for some.
 * @sample io.github.anshuman13.tilework.samples.TriStateCheckboxSample
 */
@Composable
public fun TriStateCheckbox(
    checked: Boolean?,
    onClick: () -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    hint: String? = null,
    enabled: Boolean = true,
) {
    val state = if (checked == null) ToggleableState.Indeterminate else ToggleableState(checked)
    ChoiceLine(
        label,
        hint,
        null,
        ChoiceSize.Md,
        enabled,
        modifier,
        Modifier.triStateToggleable(state, enabled = enabled, role = Role.Checkbox, onClick = onClick),
        trailing = false
    ) {
        M3TriStateCheckbox(
            state,
            null,
            enabled = enabled,
            colors = CheckboxDefaults.colors(
                checkedColor = palette.primary,
                uncheckedColor = palette.borderStrong,
                checkmarkColor = palette.onPrimary,
                disabledCheckedColor = palette.primary,
                disabledUncheckedColor = palette.borderStrong,
                disabledIndeterminateColor = palette.primary
            )
        )
    }
}

/**
 * Two to four short picks side by side that change what shows below; use [Tabs] for the views of a page.
 *
 * @param items Two to four choices.
 * @param selected The `id` of the chosen one; null for none.
 * @param onSelect Gets the `id` of the choice that was tapped.
 * @sample io.github.anshuman13.tilework.samples.SegmentedControlSample
 */
@Composable
public fun SegmentedControl(
    items: List<Choice>,
    selected: String?,
    onSelect: (String) -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    val c = palette
    val shape = RoundedCornerShape(Tokens.touch / 2 - Tokens.sp2)
    Layout(
        modifier = modifier.fillMaxWidth().alpha(if (enabled) 1f else DISABLED_ALPHA)
            .clip(RoundedCornerShape(Tokens.touch / 2)).background(c.sunken).selectableGroup(),
        measurePolicy = SegmentPolicy,
        content = {
            for (item in items) {
                val on = item.id == selected
                Box(
                    Modifier.selectable(
                        on,
                        enabled = enabled && item.enabled,
                        role = Role.RadioButton,
                        onClick = { onSelect(item.id) }
                    ).alpha(if (item.enabled || !enabled) 1f else DISABLED_ALPHA).padding(Tokens.sp2).clip(shape)
                        .background(if (on) c.surface else Color.Transparent)
                        .padding(horizontal = Tokens.sp2, vertical = Tokens.sp2),
                    contentAlignment = Alignment.Center
                ) {
                    Text(
                        item.label,
                        style = if (on) Type.callout.copy(fontWeight = FontWeight.SemiBold) else Type.callout,
                        color = if (on) c.fg else c.fgMuted,
                        textAlign = TextAlign.Center
                    )
                }
            }
        }
    )
}

// Side by side while every word fits in its share of the width, else under each other.
private val SegmentPolicy = MeasurePolicy { parts, room ->
    val wide = if (room.hasBoundedWidth) room.maxWidth else parts.sumOf { it.maxIntrinsicWidth(Constraints.Infinity) }
    val share = wide / parts.size.coerceAtLeast(1)
    val least = Tokens.touch.roundToPx()
    val beside = parts.all { it.minIntrinsicWidth(Constraints.Infinity) <= share }
    val each = if (beside) share else wide
    val heights = parts.map { it.minIntrinsicHeight(each).coerceAtLeast(least) }
    val tallest = maxOf(heights.maxOrNull() ?: 0, if (beside) room.minHeight else 0)
    val shown = parts.mapIndexed { i, it -> it.measure(Constraints.fixed(each, if (beside) tallest else heights[i])) }
    layout(wide, if (beside) tallest else heights.sum()) {
        var y = 0
        shown.forEachIndexed { i, it ->
            it.placeRelative(if (beside) wide * i / shown.size else 0, y)
            if (!beside) y += it.height
        }
    }
}

private fun percentOf(value: Float, range: ClosedFloatingPointRange<Float>): String =
    "${(progressFraction(value - range.start, range.endInclusive - range.start) * PERCENT).roundToInt()}%"

@Composable
private fun SliderFrame(
    label: String,
    value: String,
    hint: String?,
    enabled: Boolean,
    modifier: Modifier,
    slider: @Composable () -> Unit
) = FieldColumn(null, hint, null, modifier, enabled) {
    Column {
        // The slider itself says both.
        Row(Modifier.clearAndSetSemantics {}, horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
            FieldLabel(label, Modifier.weight(1f))
            Text(value, Modifier.atMost(VALUE_SHARE), style = Type.label.asValue(), color = palette.fg)
        }
        slider()
    }
}

// The thumb has room for its focus ring around it. Without this it would stop short of the label and the value.
private fun Modifier.toTheMargins() = layout { slider, constraints ->
    val ring = Tokens.sp2.roundToPx()
    val wide = slider.measure(constraints.offset(horizontal = ring * 2))
    layout(wide.width - ring * 2, wide.height) { wide.place(-ring, 0) }
}

// The two ends of the track are stops too, but a dot there looks like a chip out of the line.
private fun DrawScope.innerTick(at: Offset, color: Color) {
    val r = size.height / 2
    if (at.x > size.height && at.x < size.width - size.height) drawCircle(color, r, at)
}

@Composable
private fun SliderThumb(interaction: MutableInteractionSource) {
    val focused by interaction.collectIsFocusedAsState()
    Box(
        Modifier.size(Tokens.sp12)
            .border(Tokens.strokeBold, if (focused) palette.fg else Color.Transparent, CircleShape)
            .padding(Tokens.sp2).clip(CircleShape).background(palette.primary)
    )
}

@Composable
private fun sliderColors() = SliderDefaults.colors(
    activeTrackColor = palette.primary,
    inactiveTrackColor = palette.hover,
    activeTickColor = palette.onPrimary,
    inactiveTickColor = palette.fgMuted,
    disabledActiveTrackColor = palette.primary,
    disabledInactiveTrackColor = palette.hover,
    disabledActiveTickColor = palette.onPrimary,
    disabledInactiveTickColor = palette.fgMuted
)

/**
 * A value in a range, for when the exact number matters little; use [NumberField] when it does. [format] writes the
 * value (a percentage of the range by default), [steps] is how many stops lie between the ends, and [onDone] runs when
 * the finger lifts.
 *
 * @param value The value, inside [range].
 * @param onValueChange Gets the value while the finger moves.
 * @param range The lowest and the highest value.
 * @param steps How many stops lie between the two ends; 0 for none.
 * @param format Writes the value beside the label; a percentage of the range by default.
 * @param onDone Runs when the finger lifts.
 * @sample io.github.anshuman13.tilework.samples.SliderSample
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
public fun Slider(
    value: Float,
    onValueChange: (Float) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    range: ClosedFloatingPointRange<Float> = 0f..1f,
    steps: Int = 0,
    format: (Float) -> String = { percentOf(it, range) },
    onDone: (() -> Unit)? = null,
    hint: String? = null,
    enabled: Boolean = true,
) {
    val interaction = remember { MutableInteractionSource() }
    val colors = sliderColors()
    val words = format(value)
    SliderFrame(label, words, hint, enabled, modifier) {
        M3Slider(
            value,
            onValueChange,
            Modifier.toTheMargins().semantics {
                contentDescription = label
                stateDescription = words
            },
            enabled = enabled,
            onValueChangeFinished = onDone,
            interactionSource = interaction,
            steps = steps,
            valueRange = range,
            thumb = { SliderThumb(interaction) },
            track = {
                SliderDefaults.Track(
                    it,
                    Modifier.height(Tokens.sp2),
                    enabled = enabled,
                    colors = colors,
                    drawStopIndicator = null,
                    drawTick = { at, color -> innerTick(at, color) },
                    thumbTrackGapSize = 0.dp,
                    trackInsideCornerSize = 0.dp
                )
            }
        )
    }
}

/**
 * A lowest and a highest value in a range, such as a price filter; the parameters are those of [Slider].
 *
 * @param value The lowest and the highest value that are chosen.
 * @param onValueChange Gets both values while a finger moves.
 * @param range The lowest and the highest value there are.
 * @param steps How many stops lie between the two ends; 0 for none.
 * @param format Writes a value beside the label; a percentage of the range by default.
 * @param onDone Runs when the finger lifts.
 * @sample io.github.anshuman13.tilework.samples.RangeSliderSample
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
public fun RangeSlider(
    value: ClosedFloatingPointRange<Float>,
    onValueChange: (ClosedFloatingPointRange<Float>) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    range: ClosedFloatingPointRange<Float> = 0f..1f,
    steps: Int = 0,
    format: (Float) -> String = { percentOf(it, range) },
    onDone: (() -> Unit)? = null,
    hint: String? = null,
    enabled: Boolean = true,
) {
    val low = remember { MutableInteractionSource() }
    val high = remember { MutableInteractionSource() }
    val colors = sliderColors()
    val words = "${format(value.start)} - ${format(value.endInclusive)}"
    SliderFrame(label, words, hint, enabled, modifier) {
        M3RangeSlider(
            value,
            onValueChange,
            Modifier.toTheMargins().semantics {
                contentDescription = label
                stateDescription = words
            },
            enabled = enabled,
            valueRange = range,
            onValueChangeFinished = onDone,
            startInteractionSource = low,
            endInteractionSource = high,
            steps = steps,
            startThumb = { SliderThumb(low) },
            endThumb = { SliderThumb(high) },
            track = {
                SliderDefaults.Track(
                    it,
                    Modifier.height(Tokens.sp2),
                    enabled = enabled,
                    colors = colors,
                    drawStopIndicator = null,
                    drawTick = { at, color -> innerTick(at, color) },
                    thumbTrackGapSize = 0.dp,
                    trackInsideCornerSize = 0.dp
                )
            }
        )
    }
}
