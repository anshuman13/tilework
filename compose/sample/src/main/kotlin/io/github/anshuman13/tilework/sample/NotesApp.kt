package io.github.anshuman13.tilework.sample

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import io.github.anshuman13.tilework.AppScaffold
import io.github.anshuman13.tilework.BarChart
import io.github.anshuman13.tilework.BarRow
import io.github.anshuman13.tilework.Choice
import io.github.anshuman13.tilework.EmptyState
import io.github.anshuman13.tilework.Fab
import io.github.anshuman13.tilework.FormSheet
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.NavBar
import io.github.anshuman13.tilework.PageHeader
import io.github.anshuman13.tilework.Panel
import io.github.anshuman13.tilework.RailItem
import io.github.anshuman13.tilework.RowLabel
import io.github.anshuman13.tilework.SNACK_MS
import io.github.anshuman13.tilework.SearchField
import io.github.anshuman13.tilework.SectionHeader
import io.github.anshuman13.tilework.Select
import io.github.anshuman13.tilework.Sheet
import io.github.anshuman13.tilework.SnackFloor
import io.github.anshuman13.tilework.SnackResult
import io.github.anshuman13.tilework.SnackState
import io.github.anshuman13.tilework.SwipeAction
import io.github.anshuman13.tilework.SwipeLabel
import io.github.anshuman13.tilework.SwipeRow
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextField
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.aboveSnacks
import io.github.anshuman13.tilework.lazyGroup
import io.github.anshuman13.tilework.palette
import io.github.anshuman13.tilework.plural
import io.github.anshuman13.tilework.rememberShowSnack
import io.github.anshuman13.tilework.rowFill
import kotlinx.coroutines.launch
import java.time.LocalDate
import java.time.format.TextStyle
import java.util.Locale

@Composable
fun NotesApp(today: LocalDate = LocalDate.now()) {
    val notes = remember { Notes(today) }
    val snacks = remember { SnackState() }
    val floor = remember { SnackFloor() }
    val show = rememberShowSnack(snacks)
    val scope = rememberCoroutineScope()
    var week by remember { mutableStateOf(false) }
    var writing by remember { mutableStateOf(false) }
    var open by remember { mutableStateOf<Note?>(null) }

    fun delete(note: Note) {
        val at = notes.all.indexOf(note)
        if (!notes.all.remove(note)) return
        scope.launch {
            if (show("Note deleted", "Undo", SNACK_MS) == SnackResult.ActionPerformed) {
                notes.all.add(at.coerceAtMost(notes.all.size), note)
            }
        }
    }

    AppScaffold(snacks, floor, bottomBar = {
        NavBar(
            listOf(
                RailItem("Notes", !week, { week = false }) { TileworkIcon("note") },
                RailItem("Week", week, { week = true }) { TileworkIcon("graph") },
            )
        )
    }) { inset ->
        Box(Modifier.fillMaxSize().padding(inset)) {
            if (week) {
                WeekPage(notes)
            } else {
                ListPage(notes, onOpen = { open = it }, onDelete = ::delete)
                Fab(
                    "add",
                    "New note",
                    { writing = true },
                    Modifier.align(Alignment.BottomEnd).padding(Tokens.listPad).aboveSnacks(floor)
                )
            }
        }
    }
    if (writing) NewNote(notes) { writing = false }
    open?.let { note ->
        Sheet({ open = null }, note.title, full = false) {
            Text(note.text)
            Text("${note.notebook}, ${note.day}", Modifier.padding(top = Tokens.sp4), role = TextRole.Meta)
        }
    }
}

@Composable
private fun ListPage(notes: Notes, onOpen: (Note) -> Unit, onDelete: (Note) -> Unit) {
    var query by remember { mutableStateOf("") }
    val found = notes.find(query)
    Column {
        PageHeader("Notes")
        SearchField(query, { query = it }, "Search notes")
        if (found.isEmpty()) {
            EmptyState("No notes here", hint = "Try another word, or write one.", icon = "note")
            return@Column
        }
        LazyColumn(Modifier.weight(1f), contentPadding = PaddingValues(bottom = Tokens.sp24 * 3)) {
            for (notebook in NOTEBOOKS) {
                val rows = found.filter { it.notebook == notebook }
                if (rows.isEmpty()) continue
                item(notebook) { SectionHeader(notebook, count = "${rows.size}") }
                lazyGroup(rows, { it.id }) { note ->
                    SwipeRow(null, SwipeAction("Delete") { onDelete(note) }, background = {
                        SwipeLabel(palette.errContainer, icon = "trash", text = "Delete", tint = palette.onErrContainer)
                    }) {
                        ListRow(
                            note.title,
                            note.text,
                            modifier = Modifier.background(rowFill()),
                            state = { RowLabel(weekday(note.day)) },
                            onClick = { onOpen(note) }
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun NewNote(notes: Notes, close: () -> Unit) {
    var title by remember { mutableStateOf("") }
    var text by remember { mutableStateOf("") }
    var notebook by remember { mutableStateOf(NOTEBOOKS.first()) }
    FormSheet(
        "New note",
        "Save",
        ready = title.isNotBlank(),
        changed = title.isNotBlank() || text.isNotBlank(),
        onAction = {
            notes.add(title.trim(), text.trim(), notebook)
            close()
        },
        onDismiss = close,
        padded = true
    ) {
        TextField(title, { title = it }, label = "Title", singleLine = true)
        Select(NOTEBOOKS.map { Choice(it, it) }, notebook, { notebook = it }, "Notebook")
        TextField(text, { text = it }, label = "Text", minLines = 5)
    }
}

@Composable
private fun WeekPage(notes: Notes) {
    val days = notes.lastWeek()
    Column {
        PageHeader("Week")
        Column(
            Modifier.fillMaxWidth().padding(horizontal = Tokens.listPad),
            verticalArrangement = Arrangement.spacedBy(Tokens.sp8)
        ) {
            Text("${plural(days.sumOf { it.second }, "note")} in seven days", role = TextRole.Meta)
            Panel(Modifier.fillMaxWidth()) {
                BarChart(
                    days.map { (day, count) -> BarRow("$day", weekday(day), count.toDouble()) },
                    { "${it.toInt()}" },
                    "Notes written on each day",
                    plain = true
                )
            }
        }
    }
}

private fun weekday(day: LocalDate) = day.dayOfWeek.getDisplayName(TextStyle.SHORT, Locale.ENGLISH)
