package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.Choice
import io.github.anshuman13.tilework.CodeField
import io.github.anshuman13.tilework.Combobox
import io.github.anshuman13.tilework.DateField
import io.github.anshuman13.tilework.DateRangeField
import io.github.anshuman13.tilework.FieldLabel
import io.github.anshuman13.tilework.InlineField
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.MultiCombobox
import io.github.anshuman13.tilework.NumberField
import io.github.anshuman13.tilework.SearchField
import io.github.anshuman13.tilework.Select
import io.github.anshuman13.tilework.TextField
import io.github.anshuman13.tilework.TimeField
import io.github.anshuman13.tilework.Type
import io.github.anshuman13.tilework.highlight
import java.time.LocalDate
import java.time.LocalTime

@Composable
internal fun TextFieldSample() {
    var name by remember { mutableStateOf("") }
    TextField(name, { name = it }, label = "Name", placeholder = "Garden plan", singleLine = true)
}

@PreviewLightDark
@Composable
private fun TextFieldPreview() = Framed { TextFieldSample() }

@Composable
internal fun TextFieldCaretSample() {
    var text by remember { mutableStateOf(TextFieldValue("Buy seeds")) }
    Column {
        TextField(text, { text = it }, minLines = 2)
        Button("Add the day", onClick = {
            val at = text.selection.end
            text = TextFieldValue(text.text.replaceRange(at, at, " Monday "), TextRange(at + " Monday ".length))
        })
    }
}

@PreviewLightDark
@Composable
private fun TextFieldCaretPreview() = Framed { TextFieldCaretSample() }

@Composable
internal fun SearchFieldSample() {
    var query by remember { mutableStateOf("kale") }
    SearchField(query, { query = it }, placeholder = "Search notes")
}

@PreviewLightDark
@Composable
private fun SearchFieldPreview() = Framed { SearchFieldSample() }

@Composable
internal fun FieldLabelSample() {
    Column {
        FieldLabel("Repeat")
        SegmentedControlSample()
    }
}

@PreviewLightDark
@Composable
private fun FieldLabelPreview() = Framed { FieldLabelSample() }

@Composable
internal fun SelectSample() {
    var chosen by remember { mutableStateOf<String?>("garden") }
    Select(
        items = listOf(Choice("home", "Home"), Choice("garden", "Garden"), Choice("trips", "Trips")),
        selected = chosen,
        onSelect = { chosen = it },
        label = "Notebook"
    )
}

@PreviewLightDark
@Composable
private fun SelectPreview() = Framed { SelectSample() }

@Composable
internal fun ComboboxSample() {
    val cities = listOf("Bergen", "Lisbon", "Oslo", "Porto", "Turku").map { Choice(it, it) }
    var chosen by remember { mutableStateOf<String?>(null) }
    Combobox(cities, chosen, { chosen = it }, label = "City", placeholder = "Choose a city")
}

@PreviewLightDark
@Composable
private fun ComboboxPreview() = Framed { ComboboxSample() }

@Composable
internal fun MultiComboboxSample() {
    val tags = listOf("Bread", "Fish", "Fruit", "Soup").map { Choice(it, it) }
    var chosen by remember { mutableStateOf(setOf("Bread", "Soup")) }
    MultiCombobox(tags, chosen, { chosen = it }, label = "Tags")
}

@PreviewLightDark
@Composable
private fun MultiComboboxPreview() = Framed { MultiComboboxSample() }

@Composable
internal fun NumberFieldSample() {
    var guests by remember { mutableStateOf<Int?>(4) }
    NumberField(guests, { guests = it }, label = "Guests", range = 1..12)
}

@PreviewLightDark
@Composable
private fun NumberFieldPreview() = Framed { NumberFieldSample() }

@Composable
internal fun CodeFieldSample() {
    var code by remember { mutableStateOf("204") }
    CodeField(code, { code = it }, label = "Code from the message", onDone = { })
}

@PreviewLightDark
@Composable
private fun CodeFieldPreview() = Framed { CodeFieldSample() }

@Composable
internal fun DateFieldSample() {
    var day by remember { mutableStateOf<LocalDate?>(LocalDate.of(2026, 5, 17)) }
    DateField(day, { day = it }, label = "Due", clearable = true)
}

@PreviewLightDark
@Composable
private fun DateFieldPreview() = Framed { DateFieldSample() }

@Composable
internal fun DateRangeFieldSample() {
    var trip by remember {
        mutableStateOf<ClosedRange<LocalDate>?>(LocalDate.of(2026, 7, 3)..LocalDate.of(2026, 7, 12))
    }
    DateRangeField(trip, { trip = it }, label = "Trip")
}

@PreviewLightDark
@Composable
private fun DateRangeFieldPreview() = Framed { DateRangeFieldSample() }

@Composable
internal fun TimeFieldSample() {
    var time by remember { mutableStateOf<LocalTime?>(LocalTime.of(7, 30)) }
    TimeField(time, { time = it }, label = "Wake up")
}

@PreviewLightDark
@Composable
private fun TimeFieldPreview() = Framed { TimeFieldSample() }

@Composable
internal fun InlineFieldSample() {
    var title by remember { mutableStateOf("Garden plan") }
    InlineField(title, onValueChange = { title = it }, label = "Title", style = Type.title, singleLine = true)
}

@PreviewLightDark
@Composable
private fun InlineFieldPreview() = Framed { InlineFieldSample() }

@Composable
internal fun HighlightSample() {
    var query by remember { mutableStateOf("plan") }
    Column {
        SearchField(query, onValueChange = { query = it }, placeholder = "Search notes")
        ListRow(highlight("Garden plan", query))
    }
}

@PreviewLightDark
@Composable
private fun HighlightPreview() = Framed { HighlightSample() }
