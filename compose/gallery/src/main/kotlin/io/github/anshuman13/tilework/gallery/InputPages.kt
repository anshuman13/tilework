package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.text.input.KeyboardType
import io.github.anshuman13.tilework.Checkbox
import io.github.anshuman13.tilework.Chip
import io.github.anshuman13.tilework.ChipRow
import io.github.anshuman13.tilework.ChipTone
import io.github.anshuman13.tilework.Choice
import io.github.anshuman13.tilework.ChoiceRow
import io.github.anshuman13.tilework.ChoiceSize
import io.github.anshuman13.tilework.CodeField
import io.github.anshuman13.tilework.Combobox
import io.github.anshuman13.tilework.DateDialog
import io.github.anshuman13.tilework.DateField
import io.github.anshuman13.tilework.DateRangeDialog
import io.github.anshuman13.tilework.DateRangeField
import io.github.anshuman13.tilework.FieldLabel
import io.github.anshuman13.tilework.FieldSize
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.InlineField
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.MultiCombobox
import io.github.anshuman13.tilework.NumberField
import io.github.anshuman13.tilework.RadioGroup
import io.github.anshuman13.tilework.RadioMark
import io.github.anshuman13.tilework.RangeSlider
import io.github.anshuman13.tilework.SearchField
import io.github.anshuman13.tilework.SegmentedControl
import io.github.anshuman13.tilework.Select
import io.github.anshuman13.tilework.Slider
import io.github.anshuman13.tilework.Switch
import io.github.anshuman13.tilework.TextField
import io.github.anshuman13.tilework.TickMark
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.TimeDialog
import io.github.anshuman13.tilework.TimeField
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.TriStateCheckbox
import io.github.anshuman13.tilework.Type
import io.github.anshuman13.tilework.highlight
import io.github.anshuman13.tilework.label
import java.time.LocalDate
import java.time.LocalTime

val COLOURS = listOf("Red", "Orange", "Yellow", "Green", "Blue", "Violet", "Brown", "Grey").map { Choice(it, it) }
val DAY: LocalDate = LocalDate.of(2026, 3, 12)

private val SIZES = listOf(Choice("s", "Small"), Choice("m", "Medium"), Choice("l", "Large"))

val inputPages = listOf(
    Page("Text field", "TextField") {
        Fields("Empty, filled, off") {
            var name by held("Garden plan")
            Part("Empty") { TextField("", {}, label = "Title", placeholder = "Give it a name", singleLine = true) }
            Part("Filled, with a hint") {
                TextField(name, { name = it }, label = "Title", hint = "Shown in the list", singleLine = true)
            }
            Part("Off") { TextField("Locked", {}, label = "Title", enabled = false, singleLine = true) }
        }
        Sample("With an error") {
            TextField("sam@", {}, label = "Email", error = "This address is not complete", singleLine = true)
        }
        Sample("Something at the ends") {
            var secret by held("sesame")
            TextField(
                secret,
                { secret = it },
                label = "Password",
                singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
                leading = { TileworkIcon("lock") },
                trailing = { IconBtn("eye", "Show password", {}) }
            )
        }
        Samples("Sizes and a round one") {
            Part("Small") { TextField("Garden plan", {}, singleLine = true, size = FieldSize.Sm) }
            Part("Large") { TextField("Garden plan", {}, singleLine = true, size = FieldSize.Lg) }
            Part("Round") { TextField("", {}, placeholder = "Write a message", pill = true) }
        }
    },
    Page("Text area", "FieldLabel") {
        Sample("Several lines, with a label of its own") {
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp2)) {
                FieldLabel("Notes")
                TextField("Water the tomatoes.\nAsk Noor about the fence.", {}, minLines = 3)
            }
        }
        Fields("States") {
            Part("With a hint") {
                TextField("Water the tomatoes.", {}, label = "Notes", hint = "Noor sees them too", minLines = 2)
            }
            Part("With an error") {
                TextField("", {}, label = "Message", error = "Write what it is about", minLines = 2)
            }
            Part("Off") {
                TextField("Paint for the hall.", {}, label = "Notes of last year", enabled = false, minLines = 2)
            }
        }
    },
    Page("Inline field", "InlineField") {
        Samples("A title and a note") {
            var title by held("Garden plan")
            Part("A title") { InlineField(title, { title = it }, "Title", style = Type.title, singleLine = true) }
            Part("An empty note") { InlineField("", {}, "Note", placeholder = "Write a note") }
        }
    },
    Page("Number field", "NumberField") {
        Fields("States") {
            var count by held<Int?>(4)
            Part("Filled, with a hint") {
                NumberField(count, { count = it }, "Guests", range = 1..12, hint = "At most 12")
            }
            Part("Empty") { NumberField(null, {}, "Tables", placeholder = "0") }
            Part("With an error") { NumberField(0, {}, "Chairs", error = "Set at least one") }
            Part("Off") { NumberField(2, {}, "Lamps", enabled = false) }
        }
    },
    Page("Search field", "SearchField") {
        Samples("Empty and filled", wide = true) {
            var query by held("tomato")
            Part("Empty") { SearchField("", {}, "Search notes") }
            Part("Filled") { SearchField(query, { query = it }, "Search notes") }
        }
        Sample("Raised and filtered", wide = true) {
            var on by held(true)
            SearchField("", {}, "Search notes", raised = true, filtered = on, onFilter = { on = !on })
        }
        Sample("Found words", wide = true) {
            ListRow(highlight("Garden plan", "plan gar"))
            ListRow(highlight("Planting in March", "plan gar"))
        }
    },
    Page("One-time code", "CodeField") {
        Fields("States") {
            var code by held("482")
            Part("Half filled") { CodeField(code, { code = it }, "Code from the message") }
            Part("With an error") {
                CodeField("482913", {}, "Code from the message", error = "This code is too old")
            }
            Part("Four digits, off") {
                CodeField("1234", {}, "Code from the door", length = 4, enabled = false)
            }
        }
    },
    Page("Checkbox", "Checkbox", "TriStateCheckbox", "TickMark") {
        Samples("States") {
            var on by held(true)
            Part("Chosen") { Checkbox(on, { on = it }, "Remind me") }
            Part("With a hint") {
                Checkbox(false, {}, "Repeat every week", hint = "Starts on the first day you pick")
            }
            Part("With an error") { Checkbox(false, {}, "I have read the rules", error = "Tick this to go on") }
            Part("Off") { Checkbox(true, {}, "Share with Noor", enabled = false) }
        }
        Sample("Small") { Checkbox(false, {}, "Print it too", size = ChoiceSize.Sm) }
        Sample("In a row of your own", wide = true) {
            var on by held(true)
            ListRow("Print the tickets", "Two pages", leading = { TickMark(on) }, onClick = { on = !on })
        }
        Samples("Three states") {
            Part("Some of them") { TriStateCheckbox(null, {}, "All lists", hint = "2 of 5") }
        }
    },
    Page("Radio group", "RadioGroup", "ChoiceRow", "RadioMark") {
        Sample("With a label", "With a label and a hint") {
            var pick by held("m")
            RadioGroup(SIZES, pick, { pick = it }, label = "Size", hint = "You can change this later")
        }
        Sample("With an error") { RadioGroup(SIZES, null, {}, label = "Size", error = "Pick a size") }
        Samples("One off, all off") {
            Part("One off") {
                RadioGroup(
                    listOf(Choice("a", "Post", "Two days"), Choice("b", "Courier", "Not on Sunday", enabled = false)),
                    "a",
                    {}
                )
            }
            Part("All off") { RadioGroup(SIZES.take(2), "s", {}, enabled = false) }
        }
        Sample("In a list", wide = true) {
            var pick by held("English")
            listOf("English", "Norwegian", "Hindi").forEach { name ->
                ChoiceRow(name, checked = name == pick, onClick = { pick = name })
            }
            ChoiceRow("System", "Follows the phone", checked = false, onClick = {})
        }
        Sample("In rows with more text", wide = true) {
            ListRow("Fast train", "2 h 10 min", leading = { RadioMark(true) }, onClick = {})
            ListRow("Night train", "7 h", leading = { RadioMark(false) }, onClick = {})
        }
    },
    Page("Switch", "Switch") {
        Samples("States") {
            var on by held(true)
            Part("On") { Switch(on, { on = it }, "Notifications") }
            Part("With a hint") { Switch(false, {}, "Quiet hours", hint = "From 22:00 to 07:00") }
            Part("Off limits") {
                Switch(true, {}, "Backup", hint = "Set by the owner of the phone", enabled = false)
            }
            DocsOnly { Switch(false, {}, "Location", hint = "Turned off for all apps", enabled = false) }
        }
        Sample("Small") { Switch(true, {}, "Sounds", size = ChoiceSize.Sm) }
    },
    Page("Segmented control", "SegmentedControl") {
        Samples("Two, three and four", side = true) {
            var pick by held("m")
            Part("Two") { SegmentedControl(listOf(Choice("a", "List"), Choice("b", "Board")), "a", {}) }
            Part("Three") { SegmentedControl(SIZES, pick, { pick = it }) }
            Part("Four") {
                SegmentedControl(listOf("Day", "Week", "Month", "Year").map { Choice(it, it) }, "Week", {})
            }
        }
        Sample("Off") { SegmentedControl(SIZES, "s", {}, enabled = false) }
    },
    Page("Chip", "Chip", "ChipRow") {
        Sample("Filters", wide = true) {
            var picked by held("All")
            ChipRow {
                listOf("All", "Open", "Done", "Shared with me", "Archived").forEach { name ->
                    Chip(name, { picked = name }, on = name == picked)
                }
            }
        }
        Samples("Facts", side = true) {
            Part("With an icon") { Chip("Tomorrow", {}, icon = "calendar") }
            Part("Late") { Chip("Yesterday", {}, late = true, icon = "calendar") }
            Part("Warning") { Chip("Today", {}, warn = true, icon = "calendar") }
            Part("Quiet") { Chip("No date", {}, quiet = true, icon = "calendar") }
            Part("Not tappable") { Chip("Shared", null) }
        }
        Samples("Tones and a mark at the end", side = true) {
            Part("Blue") { Chip("Home", {}, tone = ChipTone.Blue) }
            Part("Violet") { Chip("Garden", {}, tone = ChipTone.Violet) }
            Part("Can be removed") {
                Chip("Alex", {}, on = true, trailingIcon = "close", trailingLabel = "Remove Alex")
            }
        }
    },
    Page("Select", "Select") {
        Fields("States") {
            var pick by held<String?>("Green")
            Part("Picked, with a hint") {
                Select(COLOURS, pick, { pick = it }, "Colour", hint = "Used in the calendar")
            }
            Part("Empty") { Select(COLOURS, null, {}, "Colour") }
            Part("With an error") { Select(COLOURS, null, {}, "Colour", error = "Pick a colour") }
            Part("Off") { Select(COLOURS, "Blue", {}, "Colour", enabled = false) }
        }
    },
    Page("Combobox", "Combobox", "MultiCombobox") {
        Fields("One pick") {
            var pick by held<String?>("Blue")
            Part("One pick") { Combobox(COLOURS, pick, { pick = it }, "Colour") }
            Part("With an error") { Combobox(COLOURS, null, {}, "Colour", error = "Pick a colour") }
            Part("Off") { Combobox(COLOURS, null, {}, "Colour", enabled = false) }
        }
        DocsOnly { Sample("Open list") { Combobox(COLOURS, "Blue", {}, "Colour") } }
        Fields("Several picks") {
            var picks by held(setOf("Red", "Green", "Blue"))
            Part("Several picks") { MultiCombobox(COLOURS, picks, { picks = it }, "Colours") }
            Part("Several picks, empty") {
                MultiCombobox(COLOURS, emptySet(), {}, "Colours", hint = "As many as you like")
            }
        }
    },
    Page("Slider", "Slider", "RangeSlider") {
        Sample("Plain") {
            var value by held(0.4f)
            Slider(value, { value = it }, "Volume")
        }
        Sample("With stops") {
            var value by held(3f)
            Slider(value, { value = it }, "People", range = 1f..6f, steps = 4, format = { "${it.toInt()}" })
        }
        Fields("Ends and off") {
            Part("At the start, with a hint") { Slider(0f, {}, "Light", hint = "Nothing yet") }
            DocsOnly { Slider(1f, {}, "Volume") }
            Part("Off") { Slider(0.6f, {}, "Heat", enabled = false) }
        }
        Sample("A range") {
            var value by held(200f..650f)
            RangeSlider(value, { value = it }, "Price", range = 0f..1000f, format = { "${it.toInt()} kr" })
        }
    },
    Page("Date field", "DateField", "DateRangeField", "DateDialog", "DateRangeDialog") {
        Fields("States") {
            var day by held<LocalDate?>(DAY)
            Part("A day") { DateField(day, { day = it }, "Day", clearable = true) }
            Part("With an error") { DateField(null, {}, "Day", error = "Pick a day") }
            Part("Off") { DateField(DAY, {}, "Day", enabled = false) }
        }
        Fields("Periods") {
            var days by held<ClosedRange<LocalDate>?>(DAY..DAY.plusDays(9))
            Part("A period") { DateRangeField(days, { days = it }, "Holiday", clearable = true) }
            Part("Empty, with a hint") { DateRangeField(null, {}, "Holiday", hint = "Both days count") }
            DocsOnly { DateRangeField(DAY..DAY.plusDays(2), {}, "Holiday", enabled = false) }
        }
        Opener("Day", "The dialog for a day") { close -> DateDialog(DAY, "Set", "No date", { close() }, close, close) }
        Opener("Period", "The dialog for a period") { close ->
            DateRangeDialog(DAY..DAY.plusDays(9), "Set", "Cancel", { close() }, close, close)
        }
    },
    Page("Time field", "TimeField", "TimeDialog") {
        Fields("States") {
            var time by held<LocalTime?>(LocalTime.of(9, 30))
            Part("Filled") { TimeField(time, { time = it }, "Start") }
            Part("With an error") { TimeField(null, {}, "End", error = "Pick a time") }
            Part("Off") { TimeField(LocalTime.NOON, {}, "Lunch", enabled = false) }
        }
        Opener("Time", "The dialog") { close ->
            TimeDialog("Start", 9, 30, "Set", "Cancel", { _, _ -> close() }, close, close)
        }
    },
)
