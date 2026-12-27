package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonRow
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.CloseHeader
import io.github.anshuman13.tilework.ConfirmDialog
import io.github.anshuman13.tilework.Dialog
import io.github.anshuman13.tilework.DialogTone
import io.github.anshuman13.tilework.FilterItem
import io.github.anshuman13.tilework.FilterSheet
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
import io.github.anshuman13.tilework.PickItem
import io.github.anshuman13.tilework.Picker
import io.github.anshuman13.tilework.Popover
import io.github.anshuman13.tilework.SettingsRow
import io.github.anshuman13.tilework.Sheet
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextDialog
import io.github.anshuman13.tilework.TextField
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.Tooltip
import io.github.anshuman13.tilework.label

private const val FOOT_ROWS = 20

val overlayPages = listOf(
    Page("Dialog", "Dialog", "FullPage") {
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
        Opener("Full page") { close ->
            FullPage(close) {
                CloseHeader("Use another phone", close, title = true)
                Text("Your notes move to the new phone.", Modifier.padding(Tokens.listPad))
            }
        }
    },
    Page("Confirm dialog", "ConfirmDialog") {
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
        Opener("Cannot be undone") { close ->
            ConfirmDialog(
                "Delete the account?",
                "All notes go too.",
                "Delete",
                close,
                forGood = true,
                onDismiss = close
            )
        }
    },
    Page("Text dialog", "TextDialog") {
        Opener("Rename") { close ->
            TextDialog("Rename note", "Garden plan", "Save", { close() }, close, detail = "Others see it too.")
        }
    },
    Page("Sheet", "Sheet") {
        Opener("Sheet with a list", "With a list") { close ->
            Sheet(close, "Move to", padded = false, full = false, count = "3") {
                listOf("Home", "Trips", "Garden").forEach { ListRow(it, onClick = close) }
            }
        }
        Opener("Sheet with a back arrow and an action", "With a back arrow and an action") { close ->
            Sheet(close, "Colour", onBack = close, action = { Button("Done", close, variant = ButtonVariant.Plain) }) {
                Text("A detail of the sheet before it.")
            }
        }
        Opener("Sheet with a fixed foot", "With a fixed foot") { close ->
            Sheet(close, "Packing list", padded = false, foot = {
                ButtonRow(Modifier.padding(vertical = Tokens.sp6)) { Button("Done", close, Modifier.weight(1f)) }
            }) { repeat(FOOT_ROWS) { ListRow("Thing ${it + 1}") } }
        }
        Opener("Sheet without a title", "Without a title") { close ->
            Sheet(close, null, padded = false) { listOf("Copy", "Share").forEach { ListRow(it, onClick = close) } }
        }
    },
    Page("Page sheet", "PageSheet") {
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
    Page("Form sheet", "FormSheet") {
        Opener("Form sheet", "Ready to save") { close ->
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
    Page("Menu", "Menu", "MenuItem", "MenuLabel", "MenuSeparator", "MenuEntries", "MoreButton") {
        Opener("Menu", "With a label, a tick and a line", modal = false) { close ->
            Menu(true, close) {
                MenuLabel("Sort by")
                MenuItem("Name", "", close, checked = true)
                MenuItem("Date", "", close, value = "Newest")
                MenuSeparator()
                MenuItem("Share", "share", close, enabled = false)
                MenuItem("Delete", "trash", close, danger = true)
            }
        }
        Opener("From a list", "From a long list", modal = false) { close ->
            val names = listOf("Rename", "Share", "Copy", "Move", "Print", "Archive", "Export")
            Menu(true, close) {
                MenuEntries(names.map { MenuEntry(it) {} } + MenuEntry("Delete", danger = true) {}, close)
            }
        }
        Sample("In a row", wide = true) {
            ListRow("Garden plan", trailing = {
                MoreButton { close ->
                    MenuItem("Rename", "edit", close)
                    MenuItem("Delete", "trash", close, danger = true)
                }
            }, onClick = {})
        }
    },
    Page("Picker", "Picker") {
        val trips = listOf("Lofoten", "Copenhagen", "Visby", "Tallinn").map { PickItem(it, it, "hexagon") }
        Opener("One value") { close -> Picker("Trip", trips, setOf("Visby"), { close() }, close) }
        Opener("Several with a search field", "Several, with a search field") { close ->
            var on by held(setOf("Visby", "Tallinn"))
            Picker(
                "Trips",
                trips,
                on,
                { on = if (it in on) on - it else on + it },
                close,
                several = true,
                search = true
            )
        }
    },
    Page("Filter sheet", "FilterSheet") {
        Opener("One filter on") { close ->
            FilterSheet(
                listOf(FilterItem("Trip", "hexagon", "Visby") {}, FilterItem("Day", "calendar") {}),
                close,
                onClear = close
            )
        }
    },
    Page("Popover", "Popover") {
        Opener("About this number", modal = false) { close ->
            Popover(true, close) {
                Text("Steps")
                Text("Counted by the phone in your pocket.", role = TextRole.Meta)
            }
        }
    },
    Page("Tooltip", "Tooltip") {
        Sample("Hold the button") {
            Tooltip("Add to favourites") { IconBtn("star-empty", "Add to favourites", {}, Modifier.testTag(HOLDER)) }
        }
    },
)
