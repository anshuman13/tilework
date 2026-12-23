package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.text.input.KeyboardType
import io.github.anshuman13.tilework.Choice
import io.github.anshuman13.tilework.CodeField
import io.github.anshuman13.tilework.Combobox
import io.github.anshuman13.tilework.DateField
import io.github.anshuman13.tilework.DateRangeField
import io.github.anshuman13.tilework.FieldLabel
import io.github.anshuman13.tilework.FieldSize
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.InlineField
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.MultiCombobox
import io.github.anshuman13.tilework.NumberField
import io.github.anshuman13.tilework.SearchField
import io.github.anshuman13.tilework.Select
import io.github.anshuman13.tilework.TextField
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.TimeField
import io.github.anshuman13.tilework.Type
import io.github.anshuman13.tilework.highlight
import java.time.LocalDate
import java.time.LocalTime

val COLOURS = listOf("Red", "Orange", "Yellow", "Green", "Blue", "Violet", "Brown", "Grey").map { Choice(it, it) }
val DAY: LocalDate = LocalDate.of(2026, 3, 12)

val fieldPages = listOf(
    Page("InlineField") {
        Sample("A title and a note") {
            var title by held("Garden plan")
            InlineField(title, { title = it }, "Title", style = Type.title, singleLine = true)
            InlineField("", {}, "Note", placeholder = "Write a note")
        }
    },
    Page("TextField") {
        Fields("Empty, filled, off") {
            var name by held("Garden plan")
            TextField("", {}, label = "Title", placeholder = "Give it a name", singleLine = true)
            TextField(name, { name = it }, label = "Title", hint = "Shown in the list", singleLine = true)
            TextField("Locked", {}, label = "Title", enabled = false, singleLine = true)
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
        Sample("Sizes and a round one") {
            FieldSize.entries.forEach { TextField(it.name, {}, singleLine = true, size = it) }
            TextField("", {}, placeholder = "Write a message", pill = true)
        }
    },
    Page("FieldLabel") {
        Sample("Several lines, with a label of its own") {
            FieldLabel("Notes")
            TextField("Water the tomatoes.\nAsk Noor about the fence.", {}, minLines = 3)
        }
    },
    Page("SearchField") {
        Sample("Found words", wide = true) {
            ListRow(highlight("Garden plan", "plan gar"))
            ListRow(highlight("Planting in March", "plan gar"))
        }
        Sample("Empty and filled", wide = true) {
            var query by held("tomato")
            SearchField("", {}, "Search notes")
            SearchField(query, { query = it }, "Search notes")
        }
    },
    Page("NumberField") {
        Fields("States") {
            var count by held<Int?>(4)
            NumberField(count, { count = it }, "Guests", range = 1..12, hint = "At most 12")
            NumberField(null, {}, "Tables", placeholder = "0")
            NumberField(0, {}, "Chairs", error = "Set at least one")
            NumberField(2, {}, "Off", enabled = false)
        }
    },
    Page("CodeField") {
        Fields("States") {
            var code by held("482")
            CodeField(code, { code = it }, "Code from the message")
            CodeField("482913", {}, "Code from the message", error = "This code is too old")
            CodeField("1234", {}, "Off", length = 4, enabled = false)
        }
    },
    Page("Select") {
        Fields("States") {
            var pick by held<String?>("Green")
            Select(COLOURS, pick, { pick = it }, "Colour", hint = "Used in the calendar")
            Select(COLOURS, null, {}, "Colour")
            Select(COLOURS, null, {}, "Colour", error = "Pick a colour")
            Select(COLOURS, "Blue", {}, "Colour", enabled = false)
        }
    },
    Page("Combobox", "MultiCombobox") {
        Fields("One pick") {
            var pick by held<String?>("Blue")
            Combobox(COLOURS, pick, { pick = it }, "Colour")
            Combobox(COLOURS, null, {}, "Colour", error = "Pick a colour")
            Combobox(COLOURS, null, {}, "Colour", enabled = false)
        }
        Fields("Several picks") {
            var picks by held(setOf("Red", "Green", "Blue"))
            MultiCombobox(COLOURS, picks, { picks = it }, "Colours")
            MultiCombobox(COLOURS, emptySet(), {}, "Colours", hint = "As many as you like")
        }
    },
    Page("DateField") {
        Fields("States") {
            var day by held<LocalDate?>(DAY)
            DateField(day, { day = it }, "Day", clearable = true)
            DateField(null, {}, "Day", error = "Pick a day")
            DateField(DAY, {}, "Day", enabled = false)
        }
    },
    Page("DateRangeField") {
        Fields("Periods") {
            var days by held<ClosedRange<LocalDate>?>(DAY..DAY.plusDays(9))
            DateRangeField(days, { days = it }, "Holiday", clearable = true)
            DateRangeField(null, {}, "Holiday", hint = "Both days count")
            DateRangeField(DAY..DAY.plusDays(2), {}, "Holiday", enabled = false)
        }
    },
    Page("TimeField") {
        Fields("States") {
            var time by held<LocalTime?>(LocalTime.of(9, 30))
            TimeField(time, { time = it }, "Start")
            TimeField(null, {}, "End", error = "Pick a time")
            TimeField(LocalTime.NOON, {}, "Off", enabled = false)
        }
    },
)
