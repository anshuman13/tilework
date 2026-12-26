package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonRow
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.CloseHeader
import io.github.anshuman13.tilework.ConfirmDialog
import io.github.anshuman13.tilework.DateDialog
import io.github.anshuman13.tilework.DateRangeDialog
import io.github.anshuman13.tilework.Dialog
import io.github.anshuman13.tilework.FormSheet
import io.github.anshuman13.tilework.FullPage
import io.github.anshuman13.tilework.Heading
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.Menu
import io.github.anshuman13.tilework.MenuEntries
import io.github.anshuman13.tilework.MenuEntry
import io.github.anshuman13.tilework.MenuItem
import io.github.anshuman13.tilework.MenuLabel
import io.github.anshuman13.tilework.MenuSeparator
import io.github.anshuman13.tilework.MoreButton
import io.github.anshuman13.tilework.PageSheet
import io.github.anshuman13.tilework.Popover
import io.github.anshuman13.tilework.SNACK_MS
import io.github.anshuman13.tilework.SettingsRow
import io.github.anshuman13.tilework.Sheet
import io.github.anshuman13.tilework.SnackHost
import io.github.anshuman13.tilework.SnackResult
import io.github.anshuman13.tilework.SnackState
import io.github.anshuman13.tilework.Switch
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextDialog
import io.github.anshuman13.tilework.TextField
import io.github.anshuman13.tilework.TimeDialog
import io.github.anshuman13.tilework.Toast
import io.github.anshuman13.tilework.ToastCard
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.Tooltip
import io.github.anshuman13.tilework.rememberShowSnack
import kotlinx.coroutines.launch
import java.time.LocalDate
import java.time.LocalTime

@Composable
internal fun SheetSample() {
    val books = listOf("Home", "Garden", "Trips")
    var open by remember { mutableStateOf(true) }
    if (open) {
        Sheet(onDismiss = { open = false }, title = "Move to", padded = false, full = false) {
            books.forEach { ListRow(it, onClick = { open = false }) }
        }
    }
}

@PreviewLightDark
@Composable
private fun SheetPreview() = Framed { SheetSample() }

@Composable
internal fun FormSheetSample() {
    var open by remember { mutableStateOf(true) }
    var title by remember { mutableStateOf("Garden plan") }
    var text by remember { mutableStateOf("Beans by the south wall.") }
    var tried by remember { mutableStateOf(false) }
    if (open) {
        FormSheet(
            title = "New note",
            action = "Save",
            ready = true,
            changed = title.isNotEmpty() || text.isNotEmpty(),
            onAction = { if (title.isBlank()) tried = true else open = false },
            onDismiss = { open = false },
            padded = true
        ) {
            val gap = "Give the note a title".takeIf { tried && title.isBlank() }
            TextField(title, { title = it }, singleLine = true, label = "Title", error = gap)
            TextField(text, { text = it }, minLines = 3, label = "Text")
        }
    }
}

@PreviewLightDark
@Composable
private fun FormSheetPreview() = Framed { FormSheetSample() }

@Composable
internal fun MenuSample() {
    var open by remember { mutableStateOf(true) }
    Box {
        IconBtn("sort-precedence", label = "Sort", onClick = { open = true })
        Menu(open, onDismiss = { open = false }) {
            MenuLabel("Sort by")
            MenuItem("Name", "text-size", onClick = { open = false }, checked = true)
            MenuItem("Date", "calendar", onClick = { open = false })
            MenuSeparator()
            MenuItem("Delete all", "trash", onClick = { open = false }, danger = true)
        }
    }
}

@PreviewLightDark
@Composable
private fun MenuPreview() = Framed { MenuSample() }

@Composable
internal fun MoreButtonSample() {
    ListRow("Garden plan", "Changed today", trailing = {
        MoreButton(label = "More for Garden plan") { dismiss ->
            MenuItem("Rename", "edit", onClick = dismiss)
            MenuItem("Share", "share", onClick = dismiss)
            MenuItem("Delete", "trash", onClick = dismiss, danger = true)
        }
    })
}

@PreviewLightDark
@Composable
private fun MoreButtonPreview() = Framed { MoreButtonSample() }

@Composable
internal fun PopoverSample() {
    var open by remember { mutableStateOf(true) }
    Box {
        Button("8,420 steps", onClick = { open = true })
        Popover(open, onDismiss = { open = false }) {
            Text("Counted by the phone in your pocket. Steps without it are missing.")
        }
    }
}

@PreviewLightDark
@Composable
private fun PopoverPreview() = Framed { PopoverSample() }

@Composable
internal fun TooltipSample() {
    Tooltip("Pin to the top") {
        IconBtn("pin", label = "Pin to the top", onClick = {})
    }
}

@PreviewLightDark
@Composable
private fun TooltipPreview() = Framed { TooltipSample() }

@Composable
internal fun DialogSample() {
    var open by remember { mutableStateOf(true) }
    if (open) {
        Dialog(
            title = "Share the list?",
            onDismiss = { open = false },
            detail = "Everyone with the link can read it.",
            icon = "share",
            actions = {
                Button("Not now", onClick = { open = false })
                Button("Share", onClick = { open = false }, variant = ButtonVariant.Filled)
            }
        )
    }
}

@PreviewLightDark
@Composable
private fun DialogPreview() = Framed { DialogSample() }

@Composable
internal fun ConfirmDialogSample() {
    var open by remember { mutableStateOf(true) }
    if (open) {
        ConfirmDialog(
            title = "Delete the list?",
            detail = "Its 12 notes are deleted too.",
            action = "Delete",
            onConfirm = { open = false },
            onDismiss = { open = false }
        )
    }
}

@PreviewLightDark
@Composable
private fun ConfirmDialogPreview() = Framed { ConfirmDialogSample() }

@Composable
internal fun TextDialogSample() {
    var name by remember { mutableStateOf("Garden") }
    var open by remember { mutableStateOf(true) }
    if (open) {
        TextDialog(
            title = "Rename notebook",
            initial = name,
            action = "Rename",
            onSave = {
                name = it
                open = false
            },
            onDismiss = { open = false }
        )
    }
}

@PreviewLightDark
@Composable
private fun TextDialogPreview() = Framed { TextDialogSample() }

@Composable
internal fun DateDialogSample() {
    var day by remember { mutableStateOf<LocalDate?>(LocalDate.of(2026, 5, 17)) }
    var open by remember { mutableStateOf(true) }
    if (open) {
        DateDialog(
            initial = day ?: LocalDate.now(),
            confirm = "Set",
            dismiss = "No date",
            onConfirm = {
                day = it
                open = false
            },
            onDismissButton = {
                day = null
                open = false
            },
            onDismiss = { open = false }
        )
    }
}

@PreviewLightDark
@Composable
private fun DateDialogPreview() = Framed { DateDialogSample() }

@Composable
internal fun DateRangeDialogSample() {
    val july = LocalDate.of(2026, 7, 3)..LocalDate.of(2026, 7, 12)
    var trip by remember { mutableStateOf<ClosedRange<LocalDate>?>(july) }
    var open by remember { mutableStateOf(true) }
    if (open) {
        DateRangeDialog(
            initial = trip,
            confirm = "Set",
            dismiss = "Cancel",
            onConfirm = {
                trip = it
                open = false
            },
            onDismissButton = { open = false },
            onDismiss = { open = false }
        )
    }
}

@PreviewLightDark
@Composable
private fun DateRangeDialogPreview() = Framed { DateRangeDialogSample() }

@Composable
internal fun TimeDialogSample() {
    var time by remember { mutableStateOf(LocalTime.of(7, 30)) }
    var open by remember { mutableStateOf(true) }
    if (open) {
        TimeDialog(
            title = "Wake up",
            hour = time.hour,
            minute = time.minute,
            confirm = "Set",
            dismiss = "Cancel",
            onConfirm = { hour, minute ->
                time = LocalTime.of(hour, minute)
                open = false
            },
            onDismissButton = { open = false },
            onDismiss = { open = false }
        )
    }
}

@PreviewLightDark
@Composable
private fun TimeDialogPreview() = Framed { TimeDialogSample() }

@Composable
internal fun ToastSample() {
    val snacks = remember { SnackState() }
    val show = rememberShowSnack(snacks)
    val scope = rememberCoroutineScope()
    Box(Modifier.fillMaxWidth().height(Tokens.scrollShort)) {
        Button("Delete the note", onClick = {
            scope.launch {
                val result = show("Note deleted", "Undo", SNACK_MS)
                val undo = result == SnackResult.ActionPerformed
                if (undo) show("Note is back", null, SNACK_MS)
            }
        })
        Toast(snacks, Modifier.align(Alignment.BottomCenter))
    }
}

@PreviewLightDark
@Composable
private fun ToastPreview() = Framed { ToastSample() }

@Composable
internal fun SnackHostSample() {
    val snacks = remember { SnackState() }
    val show = rememberShowSnack(snacks)
    LaunchedEffect(Unit) { show("Saved", null, SNACK_MS) }
    SnackHost(snacks)
}

@PreviewLightDark
@Composable
private fun SnackHostPreview() = Framed { SnackHostSample() }

@Composable
internal fun ToastCardSample() {
    ToastCard("A new version is ready", action = "Restart", onAction = {})
}

@PreviewLightDark
@Composable
private fun ToastCardPreview() = Framed { ToastCardSample() }

@Composable
internal fun MenuEntriesSample() {
    val names = listOf("Rename", "Share", "Copy", "Move", "Print", "Archive", "Export")
    ListRow("Garden plan", "Changed today", trailing = {
        MoreButton { dismiss ->
            val delete = MenuEntry("Delete", danger = true, onClick = {})
            MenuEntries(names.map { MenuEntry(it, onClick = {}) } + delete, dismiss)
        }
    })
}

@PreviewLightDark
@Composable
private fun MenuEntriesPreview() = Framed { MenuEntriesSample() }

@Composable
internal fun PageSheetSample() {
    var open by remember { mutableStateOf(true) }
    if (open) {
        PageSheet(
            onDismiss = { open = false },
            menu = { dismiss -> MenuItem("Delete", "trash", dismiss, danger = true) },
            buttons = {
                Button("Share", onClick = {}, Modifier.weight(1f))
                Button("Edit", {}, Modifier.weight(1f), variant = ButtonVariant.Filled)
            }
        ) {
            Heading("Garden plan", Modifier.padding(horizontal = Tokens.listPad))
            SettingsRow("Shared with", value = "Noor", onClick = {})
            SettingsRow("Notebook", value = "Garden", onClick = {})
            SettingsRow("Changed", value = "Today")
        }
    }
}

@PreviewLightDark
@Composable
private fun PageSheetPreview() = Framed { PageSheetSample() }

@Composable
internal fun PopoverControlSample() {
    var open by remember { mutableStateOf(true) }
    var finished by remember { mutableStateOf(true) }
    Box {
        Button("View", onClick = { open = true })
        Popover(open, onDismiss = { open = false }) {
            Switch(finished, { finished = it }, label = "Show finished")
        }
    }
}

@PreviewLightDark
@Composable
private fun PopoverControlPreview() = Framed { PopoverControlSample() }

@Composable
internal fun FullPageSample() {
    var open by remember { mutableStateOf(true) }
    if (open) {
        FullPage(onDismiss = { open = false }) {
            CloseHeader("Use another phone", onClose = { open = false }, title = true)
            Text("Your notes move to the new phone.", Modifier.weight(1f).padding(Tokens.listPad))
            ButtonRow(Modifier.padding(vertical = Tokens.sp6)) {
                Button("Move them", {}, Modifier.weight(1f), variant = ButtonVariant.Filled)
            }
        }
    }
}

@PreviewLightDark
@Composable
private fun FullPagePreview() = Framed { FullPageSample() }

@Composable
internal fun ConfirmForGoodSample() {
    var open by remember { mutableStateOf(true) }
    if (open) {
        ConfirmDialog(
            title = "Delete the account?",
            detail = "All 212 notes go with it, and nobody can bring them back.",
            action = "Delete",
            forGood = true,
            onConfirm = {},
            onDismiss = { open = false }
        )
    }
}

@PreviewLightDark
@Composable
private fun ConfirmForGoodPreview() = Framed { ConfirmForGoodSample() }

@Composable
internal fun SheetFootSample() {
    var open by remember { mutableStateOf(true) }
    if (open) {
        Sheet(onDismiss = { open = false }, title = "Packing list", padded = false, foot = {
            ButtonRow(Modifier.padding(vertical = Tokens.sp6)) {
                Button("Add a thing", {}, Modifier.weight(1f), variant = ButtonVariant.Filled)
            }
        }) {
            ListRow("Tent")
            ListRow("Two warm sweaters")
        }
    }
}

@PreviewLightDark
@Composable
private fun SheetFootPreview() = Framed { SheetFootSample() }
