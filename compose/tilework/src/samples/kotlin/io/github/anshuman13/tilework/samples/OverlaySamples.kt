package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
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
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.ConfirmDialog
import io.github.anshuman13.tilework.DateDialog
import io.github.anshuman13.tilework.DateRangeDialog
import io.github.anshuman13.tilework.Dialog
import io.github.anshuman13.tilework.FormSheet
import io.github.anshuman13.tilework.Heading
import io.github.anshuman13.tilework.IconBtn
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
    var open by remember { mutableStateOf(true) }
    Button("Show the note", onClick = { open = true })
    if (open) {
        Sheet(onDismiss = { open = false }, title = "Seeds to order", full = false) {
            Text("Beans, dill and two kinds of kale.")
        }
    }
}

@PreviewLightDark
@Composable
private fun SheetPreview() = Framed { SheetSample() }

@Composable
internal fun FormSheetSample() {
    var open by remember { mutableStateOf(true) }
    var title by remember { mutableStateOf("") }
    var tried by remember { mutableStateOf(false) }
    Button("New note", onClick = { open = true })
    if (open) {
        FormSheet(
            title = "New note",
            action = "Save",
            ready = true,
            changed = title.isNotEmpty(),
            onAction = { if (title.isBlank()) tried = true else open = false },
            onDismiss = { open = false },
            padded = true
        ) {
            val error = "Give the note a title".takeIf { tried && title.isBlank() }
            TextField(title, { title = it }, label = "Title", singleLine = true, error = error)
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
    MoreButton { dismiss ->
        MenuItem("Rename", "edit", onClick = dismiss)
        MenuItem("Delete", "trash", onClick = dismiss, danger = true)
    }
}

@PreviewLightDark
@Composable
private fun MoreButtonPreview() = Framed { MoreButtonSample() }

@Composable
internal fun PopoverSample() {
    var open by remember { mutableStateOf(true) }
    Box {
        Button("Why is this empty?", onClick = { open = true })
        Popover(open, onDismiss = { open = false }) {
            Text("Notes show up here once you pin them.")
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
    var trip by remember { mutableStateOf<ClosedRange<LocalDate>?>(null) }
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
    Box(Modifier.fillMaxWidth()) {
        Button("Delete", onClick = {
            scope.launch {
                val result = show("Note deleted", "Undo", SNACK_MS)
                if (result == SnackResult.ActionPerformed) show("Note is back", null, SNACK_MS)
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
    MoreButton { dismiss ->
        MenuEntries(
            listOf(
                MenuEntry("Rename", "edit", onClick = {}),
                MenuEntry("Share", "share", onClick = {}),
                MenuEntry("Delete", "trash", danger = true, onClick = {})
            ),
            dismiss
        )
    }
}

@PreviewLightDark
@Composable
private fun MenuEntriesPreview() = Framed { MenuEntriesSample() }

@Composable
internal fun PageSheetSample() {
    var open by remember { mutableStateOf(true) }
    Button("Open the note", onClick = { open = true })
    if (open) {
        PageSheet(
            onDismiss = { open = false },
            menu = { dismiss -> MenuItem("Delete", "trash", onClick = dismiss, danger = true) },
            buttons = { Button("Share", onClick = {}, Modifier.weight(1f)) }
        ) {
            Heading("Garden plan", Modifier.padding(horizontal = Tokens.listPad))
            SettingsRow("Shared with", value = "Noor", onClick = {})
        }
    }
}

@PreviewLightDark
@Composable
private fun PageSheetPreview() = Framed { PageSheetSample() }
