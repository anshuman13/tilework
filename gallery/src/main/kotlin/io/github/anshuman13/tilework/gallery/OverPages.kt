package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.ConfirmDialog
import io.github.anshuman13.tilework.DateDialog
import io.github.anshuman13.tilework.DateRangeDialog
import io.github.anshuman13.tilework.Dialog
import io.github.anshuman13.tilework.DialogTone
import io.github.anshuman13.tilework.FormSheet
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
import io.github.anshuman13.tilework.SnackState
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextDialog
import io.github.anshuman13.tilework.TextField
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TimeDialog
import io.github.anshuman13.tilework.Toast
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.Tooltip
import io.github.anshuman13.tilework.label
import io.github.anshuman13.tilework.rememberShowSnack
import kotlinx.coroutines.launch

val overPages = listOf(
    Page("Sheet") {
        Opener("Sheet with a list") { close ->
            Sheet(close, "Move to", padded = false, full = false, count = "3") {
                listOf("Home", "Trips", "Garden").forEach { ListRow(it, onClick = close) }
            }
        }
        Opener("Sheet with a back arrow and an action") { close ->
            Sheet(close, "Colour", onBack = close, action = { Button("Done", close, variant = ButtonVariant.Plain) }) {
                Text("A detail of the sheet before it.")
            }
        }
    },
    Page("PageSheet") {
        Opener("Page of one thing") { close ->
            PageSheet(
                close,
                menu = { dismiss -> MenuItem("Delete", "trash", dismiss, danger = true) },
                buttons = {
                    Button("Share", {}, Modifier.weight(1f))
                    Button("Done", close, Modifier.weight(1f), variant = ButtonVariant.Filled)
                }
            ) {
                Heading("Garden plan", Modifier.padding(horizontal = Tokens.listPad))
                SettingsRow("Shared with", value = "Noor", onClick = {})
                SettingsRow("Changed", value = "Today")
            }
        }
    },
    Page("FormSheet") {
        Opener("Form sheet") { close ->
            var name by held("Garden plan")
            FormSheet("New note", "Save", name.isNotBlank(), name != "Garden plan", close, close, padded = true) {
                TextField(name, { name = it }, label = "Title", singleLine = true)
                TextField("", {}, label = "Text", minLines = 4)
            }
        }
        Opener("Not ready yet") { close ->
            FormSheet("New note", "Save", ready = false, changed = false, close, close, padded = true) {
                TextField(
                    "",
                    {},
                    label = "Title",
                    error = "Give it a title",
                    singleLine = true
                )
            }
        }
    },
    Page("Dialog") {
        Opener("Plain") { close ->
            Dialog("Share this note?", close, detail = "Anyone with the link can read it.", icon = "share", actions = {
                Button("Not now", close)
                Button("Share", close, variant = ButtonVariant.Filled)
            })
        }
        Opener("With a warning and content") { close ->
            Dialog("Leave the list?", close, icon = "warning", tone = DialogTone.Warn, actions = {
                Button("Stay", close)
                Button("Leave", close, variant = ButtonVariant.Danger)
            }) { Text("The other 3 people keep it.") }
        }
    },
    Page("ConfirmDialog") {
        Opener("Danger") { close ->
            ConfirmDialog("Delete this note?", "It cannot be brought back.", "Delete", close, onDismiss = close)
        }
        Opener("Nothing is lost") { close ->
            ConfirmDialog(
                "Archive 12 notes?",
                "You find them under Archive.",
                "Archive",
                close,
                danger = false,
                onDismiss = close
            )
        }
    },
    Page("TextDialog") {
        Opener("Rename") { close ->
            TextDialog("Rename note", "Garden plan", "Save", { close() }, close, detail = "Others see it too.")
        }
    },
    Page("Menu", "MenuItem", "MenuLabel", "MenuSeparator", "MenuEntries") {
        Opener("From a list", modal = false) { close ->
            val names = listOf("Rename", "Share", "Copy", "Move", "Print", "Archive", "Export")
            Menu(true, close) {
                MenuEntries(names.map { MenuEntry(it) {} } + MenuEntry("Delete", danger = true) {}, close)
            }
        }
        Opener("Menu", modal = false) { close ->
            Menu(true, close) {
                MenuLabel("Sort by")
                MenuItem("Name", "", close, checked = true)
                MenuItem("Date", "", close, value = "Newest")
                MenuSeparator()
                MenuItem("Share", "share", close, enabled = false)
                MenuItem("Delete", "trash", close, danger = true)
            }
        }
    },
    Page("MoreButton") {
        Sample("In a row", wide = true) {
            ListRow("Garden plan", trailing = {
                MoreButton { close ->
                    MenuItem("Rename", "edit", close)
                    MenuItem("Delete", "trash", close, danger = true)
                }
            }, onClick = {})
        }
        Sample("Alone") {
            MoreButton(Modifier.testTag(OPENER)) { close -> MenuItem("Rename", "edit", close) }
        }
    },
    Page("Popover") {
        Opener("About this number", modal = false) { close ->
            Popover(true, close) {
                Text("Steps")
                Text("Counted by the phone in your pocket.", role = TextRole.Meta)
            }
        }
    },
    Page("Tooltip") {
        Sample("Hold the button") {
            Tooltip("Add to favourites") { IconBtn("star-empty", "Add to favourites", {}, Modifier.testTag(HOLDER)) }
        }
    },
    Page("Toast", "SnackHost") {
        val state = remember { SnackState() }
        val show = rememberShowSnack(state)
        val scope = rememberCoroutineScope()
        Sample("Shows for five seconds") {
            Button("Delete", { scope.launch { show("Note deleted", "Undo", SNACK_MS) } }, Modifier.testTag(OPENER))
        }
        Toast(state)
        Sample("A host of its own") { SnackHost(remember { SnackState() }) }
    },
    Page("DateDialog") {
        Opener("Day") { close -> DateDialog(DAY, "Set", "No date", { close() }, close, close) }
    },
    Page("DateRangeDialog") {
        Opener("Period") { close -> DateRangeDialog(DAY..DAY.plusDays(9), "Set", "Cancel", { close() }, close, close) }
    },
    Page("TimeDialog") {
        Opener("Time") { close -> TimeDialog("Start", 9, 30, "Set", "Cancel", { _, _ -> close() }, close, close) }
    },
)
