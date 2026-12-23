package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonRow
import io.github.anshuman13.tilework.ButtonSize
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.ExtendedFab
import io.github.anshuman13.tilework.Fab
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.Link
import io.github.anshuman13.tilework.TextRole

val actionPages = listOf(
    Page("Button", "Button", "ButtonRow") {
        Samples("Variants", side = true) {
            Part("Filled") { Button(words("Save", "Filled"), {}, variant = ButtonVariant.Filled) }
            Part("Outlined") { Button(words("Share", "Outlined"), {}) }
            Part("Danger") { Button(words("Delete", "Danger"), {}, variant = ButtonVariant.Danger) }
            Part("Plain") { Button(words("Skip", "Plain"), {}, variant = ButtonVariant.Plain) }
        }
        Sample("Full width", "Large, full width") {
            Button("Add an article", {}, variant = ButtonVariant.Filled, size = ButtonSize.Lg, fill = true)
        }
        Sample("Side by side", wide = true) {
            ButtonRow(if (LocalPictured.current == null) Modifier.width(IntrinsicSize.Max) else Modifier) {
                Button("Cancel", {}, Modifier.weight(1f))
                Button("Save", {}, Modifier.weight(1f), variant = ButtonVariant.Filled)
            }
        }
        DocsOnly {
            Sample("Sizes") { Side { ButtonSize.entries.forEach { Button(it.name, {}, size = it) } } }
            Sample("With an icon") {
                Side {
                    Button("Add note", {}, icon = "add", variant = ButtonVariant.Filled)
                    Button("Delete", {}, icon = "trash", variant = ButtonVariant.Danger)
                }
            }
            Sample("Off") {
                Side { ButtonVariant.entries.forEach { Button(it.name, {}, variant = it, enabled = false) } }
            }
        }
    },
    Page("Icon button", "IconBtn") {
        Samples("Plain, chosen, off", side = true) {
            var on by held(true)
            Part("Plain") { IconBtn("edit", "Edit", {}) }
            Part("Chosen") { IconBtn("star-full", "Favourite", { on = !on }, on = on) }
            Part("Off") { IconBtn("trash", "Delete", {}, enabled = false) }
        }
    },
    Page("Floating button", "Fab", "ExtendedFab") {
        Sample("Icon alone") { Fab("add", "Add note", {}) }
        Samples("With words", side = true) {
            Part("With an icon and words") { ExtendedFab("New note", {}, icon = "add") }
            Part("With words") { ExtendedFab("New note", {}) }
        }
    },
    Page("Link", "Link") {
        Samples("Roles") {
            Part("Body") { Link("Read the guide", {}) }
            Part("Caption") { Link("Privacy", {}, role = TextRole.Caption) }
            Part("Off") { Link("Not yet", {}, enabled = false) }
        }
    },
)
