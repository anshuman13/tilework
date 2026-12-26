package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.Button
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
import io.github.anshuman13.tilework.SegmentedControl
import io.github.anshuman13.tilework.Select
import io.github.anshuman13.tilework.TextField
import io.github.anshuman13.tilework.TickMark
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.TimeField
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.Type
import io.github.anshuman13.tilework.highlight
import java.time.LocalDate
import java.time.LocalTime

@Composable
internal fun TextFieldSample() {
    var name by remember { mutableStateOf("Garden plan") }
    TextField(
        name,
        { name = it },
        label = "Name",
        hint = "Shown in the list",
        singleLine = true
    )
}

@PreviewLightDark
@Composable
private fun TextFieldPreview() = Framed { TextFieldSample() }

@Composable
internal fun TextFieldCaretSample() {
    var text by remember { mutableStateOf(TextFieldValue("Buy seeds on")) }
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        FieldLabel("Task")
        TextField(text, { text = it }, minLines = 2)
        Button("Add the day", onClick = {
            val at = text.selection.end
            val words = text.text.replaceRange(at, at, " Monday ")
            text = TextFieldValue(words, TextRange(at + " Monday ".length))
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
    var repeat by remember { mutableStateOf("week") }
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp2)) {
        FieldLabel("Repeat")
        SegmentedControl(
            items = listOf(Choice("week", "Every week"), Choice("month", "Every month")),
            selected = repeat,
            onSelect = { repeat = it }
        )
    }
}

@PreviewLightDark
@Composable
private fun FieldLabelPreview() = Framed { FieldLabelSample() }

@Composable
internal fun SelectSample() {
    val books = listOf("Home", "Garden", "Trips").map { Choice(it, it) }
    var chosen by remember { mutableStateOf<String?>("Garden") }
    Select(books, chosen, { chosen = it }, label = "Notebook")
}

@PreviewLightDark
@Composable
private fun SelectPreview() = Framed { SelectSample() }

@Composable
internal fun ComboboxSample() {
    val cities = listOf("Bergen", "Lisbon", "Oslo", "Porto", "Turku").map { Choice(it, it) }
    var chosen by remember { mutableStateOf<String?>("Lisbon") }
    Combobox(cities, chosen, { chosen = it }, label = "City")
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
    NumberField(guests, { guests = it }, label = "Guests", range = 1..12, hint = "At most 12")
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
    val july = LocalDate.of(2026, 7, 3)..LocalDate.of(2026, 7, 12)
    var trip by remember { mutableStateOf<ClosedRange<LocalDate>?>(july) }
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
    var note by remember { mutableStateOf("") }
    Column {
        InlineField(title, { title = it }, "Title", style = Type.title, singleLine = true)
        InlineField(note, { note = it }, "Note", placeholder = "Write a note")
    }
}

@PreviewLightDark
@Composable
private fun InlineFieldPreview() = Framed { InlineFieldSample() }

@Composable
internal fun HighlightSample() {
    var query by remember { mutableStateOf("plan") }
    Column {
        SearchField(query, onValueChange = { query = it }, placeholder = "Search notes")
        listOf("Garden plan", "Planting in March").forEach { ListRow(highlight(it, query)) }
    }
}

@PreviewLightDark
@Composable
private fun HighlightPreview() = Framed { HighlightSample() }

@Composable
internal fun TextFieldEndsSample() {
    var password by remember { mutableStateOf("sesame") }
    TextField(
        password,
        { password = it },
        label = "Password",
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
        leading = { TileworkIcon("lock") },
        trailing = { IconBtn("eye", label = "Show password", onClick = {}) }
    )
}

@PreviewLightDark
@Composable
private fun TextFieldEndsPreview() = Framed { TextFieldEndsSample() }

@Composable
internal fun TextFieldSizesSample() {
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        TextField("Two packs", {}, singleLine = true, size = FieldSize.Sm)
        TextField("Garden plan", {}, singleLine = true)
        TextField("What do you want to plant?", {}, singleLine = true, size = FieldSize.Lg)
    }
}

@PreviewLightDark
@Composable
private fun TextFieldSizesPreview() = Framed { TextFieldSizesSample() }

@Composable
internal fun TextFieldPillSample() {
    var message by remember { mutableStateOf("") }
    TextField(message, { message = it }, placeholder = "Write to Noor", pill = true)
}

@PreviewLightDark
@Composable
private fun TextFieldPillPreview() = Framed { TextFieldPillSample() }

@Composable
internal fun TextAreaSample() {
    var note by remember { mutableStateOf("Water the tomatoes.\nAsk Noor about the fence.") }
    TextField(note, { note = it }, label = "Notes", minLines = 3)
}

@PreviewLightDark
@Composable
private fun TextAreaPreview() = Framed { TextAreaSample() }

@Composable
internal fun TickMarkSample() {
    var on by remember { mutableStateOf(true) }
    ListRow("Print the tickets", "Two pages", leading = { TickMark(on) }, onClick = { on = !on })
}

@PreviewLightDark
@Composable
private fun TickMarkPreview() = Framed { TickMarkSample() }

@Composable
internal fun SearchFilterSample() {
    var text by remember { mutableStateOf("") }
    var filtered by remember { mutableStateOf(true) }
    SearchField(
        text,
        { text = it },
        placeholder = "Search notes",
        raised = true,
        filtered = filtered,
        onFilter = { filtered = !filtered }
    )
}

@PreviewLightDark
@Composable
private fun SearchFilterPreview() = Framed { SearchFilterSample() }
