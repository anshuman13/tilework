package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.Checkbox
import io.github.anshuman13.tilework.Choice
import io.github.anshuman13.tilework.ChoiceSize
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.RadioGroup
import io.github.anshuman13.tilework.RadioMark
import io.github.anshuman13.tilework.RangeSlider
import io.github.anshuman13.tilework.SegmentedControl
import io.github.anshuman13.tilework.Slider
import io.github.anshuman13.tilework.Switch
import io.github.anshuman13.tilework.TriStateCheckbox

@Composable
internal fun CheckboxSample() {
    var checked by remember { mutableStateOf(true) }
    Checkbox(checked, { checked = it }, label = "Remind me", hint = "One hour before")
}

@PreviewLightDark
@Composable
private fun CheckboxPreview() = Framed { CheckboxSample() }

@Composable
internal fun TriStateCheckboxSample() {
    val all = setOf("Beans", "Dill")
    var done by remember { mutableStateOf(setOf("Beans")) }
    Column {
        TriStateCheckbox(
            checked = if (done.isEmpty()) false else if (done == all) true else null,
            onClick = { done = if (done == all) emptySet() else all },
            label = "All seeds"
        )
        all.forEach { seed ->
            val flip = { done = if (seed in done) done - seed else done + seed }
            Checkbox(seed in done, { flip() }, label = seed)
        }
    }
}

@PreviewLightDark
@Composable
private fun TriStateCheckboxPreview() = Framed { TriStateCheckboxSample() }

@Composable
internal fun SwitchSample() {
    var on by remember { mutableStateOf(true) }
    Switch(on, { on = it }, label = "Quiet hours", hint = "From 22:00 to 7:00")
}

@PreviewLightDark
@Composable
private fun SwitchPreview() = Framed { SwitchSample() }

@Composable
internal fun RadioGroupSample() {
    var chosen by remember { mutableStateOf("week") }
    RadioGroup(
        items = listOf(
            Choice("day", "Every day"),
            Choice("week", "Every week", hint = "On Mondays"),
            Choice("never", "Never")
        ),
        selected = chosen,
        onSelect = { chosen = it },
        label = "Water the plants"
    )
}

@PreviewLightDark
@Composable
private fun RadioGroupPreview() = Framed { RadioGroupSample() }

@Composable
internal fun SegmentedControlSample() {
    val spans = listOf(Choice("day", "Day"), Choice("week", "Week"), Choice("month", "Month"))
    var chosen by remember { mutableStateOf("week") }
    SegmentedControl(spans, selected = chosen, onSelect = { chosen = it })
}

@PreviewLightDark
@Composable
private fun SegmentedControlPreview() = Framed { SegmentedControlSample() }

@Composable
internal fun SliderSample() {
    var volume by remember { mutableFloatStateOf(0.4f) }
    Slider(volume, { volume = it }, label = "Volume")
}

@PreviewLightDark
@Composable
private fun SliderPreview() = Framed { SliderSample() }

@Composable
internal fun RangeSliderSample() {
    var hours by remember { mutableStateOf(8f..18f) }
    RangeSlider(
        hours,
        { hours = it },
        label = "Open",
        range = 0f..24f,
        steps = 23,
        format = { "${it.toInt()}:00" }
    )
}

@PreviewLightDark
@Composable
private fun RangeSliderPreview() = Framed { RangeSliderSample() }

@Composable
internal fun SmallSwitchSample() {
    var sounds by remember { mutableStateOf(true) }
    Switch(sounds, { sounds = it }, label = "Sounds", size = ChoiceSize.Sm)
}

@PreviewLightDark
@Composable
private fun SmallSwitchPreview() = Framed { SmallSwitchSample() }

@Composable
internal fun SmallCheckboxSample() {
    var print by remember { mutableStateOf(true) }
    Checkbox(print, { print = it }, label = "Print it too", size = ChoiceSize.Sm)
}

@PreviewLightDark
@Composable
private fun SmallCheckboxPreview() = Framed { SmallCheckboxSample() }

@Composable
internal fun SliderStepsSample() {
    var people by remember { mutableFloatStateOf(3f) }
    Slider(
        people,
        { people = it },
        label = "People",
        range = 1f..6f,
        steps = 4,
        format = { "${it.toInt()}" }
    )
}

@PreviewLightDark
@Composable
private fun SliderStepsPreview() = Framed { SliderStepsSample() }

@Composable
internal fun RadioMarkSample() {
    var fast by remember { mutableStateOf(true) }
    Column {
        ListRow("Fast train", "2 h 10 min", leading = { RadioMark(fast) }, onClick = { fast = true })
        ListRow("Night train", "7 h", leading = { RadioMark(!fast) }, onClick = { fast = false })
    }
}

@PreviewLightDark
@Composable
private fun RadioMarkPreview() = Framed { RadioMarkSample() }
