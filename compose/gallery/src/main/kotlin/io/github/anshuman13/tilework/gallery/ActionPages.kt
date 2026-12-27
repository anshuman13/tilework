package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import io.github.anshuman13.tilework.ActionBar
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonRow
import io.github.anshuman13.tilework.ButtonSize
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.ButtonsAcross
import io.github.anshuman13.tilework.ExtendedFab
import io.github.anshuman13.tilework.Fab
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.Link
import io.github.anshuman13.tilework.Rest
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.Tokens

val actionPages = listOf(
    Page("Button", "Button", "ButtonRow", "ButtonsAcross", "Rest") {
        Samples("Variants", side = true) {
            Part("Filled") { Button(words("Save", "Filled"), {}, variant = ButtonVariant.Filled) }
            Part("Outlined") { Button(words("Share", "Outlined"), {}) }
            Part("Raised") { Button(words("Move", "Raised"), {}, variant = ButtonVariant.Raised) }
            Part("Danger") { Button(words("Delete", "Danger"), {}, variant = ButtonVariant.Danger) }
            Part("Plain") { Button(words("Skip", "Plain"), {}, variant = ButtonVariant.Plain) }
        }
        Sample("Full width", "Large, full width") {
            Button("Add an article", {}, variant = ButtonVariant.Filled, size = ButtonSize.Lg, fill = true)
        }
        Sample("Side by side", wide = true) {
            ButtonRow {
                Button("Cancel", {}, Modifier.weight(1f))
                Button("Save", {}, Modifier.weight(1f), variant = ButtonVariant.Filled)
            }
        }
        Sample("Three answers", wide = true) {
            ButtonsAcross(Modifier.padding(horizontal = Tokens.listPad)) {
                Button("No", {}, size = ButtonSize.Slim)
                Button("Always allow", {}, size = ButtonSize.Slim, opens = true)
                Button("Yes", {}, size = ButtonSize.Slim, variant = ButtonVariant.Filled)
            }
        }
        Sample("Rests after a change") {
            var step by held(1)
            Rest(step) { Button("Go on from step $step", { step++ }, variant = ButtonVariant.Filled) }
        }
        DocsOnly {
            Sample("Off") {
                Side {
                    Button("Save", {}, variant = ButtonVariant.Filled, enabled = false)
                    Button("Share", {}, enabled = false)
                    Button("Delete", {}, variant = ButtonVariant.Danger, enabled = false)
                    Button("Skip", {}, variant = ButtonVariant.Plain, enabled = false)
                }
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
    Page("Action bar", "ActionBar") {
        Sample("Two rows chosen", wide = true) {
            var count by held(0)
            Button("Choose two", { count = 2 }, Modifier.padding(horizontal = Tokens.listPad).testTag(OPENER))
            ActionBar(count, { count = 0 }) {
                IconBtn("folder", "Move", {})
                Button("Archive", { count = 0 }, variant = ButtonVariant.Filled)
            }
        }
    },
    Page("Link", "Link") {
        Samples("Roles") {
            Part("Body") { Link("Read the guide", {}) }
            Part("Caption") { Link("Privacy", {}, role = TextRole.Caption) }
        }
        Sample("Off") { Link("Read the guide", {}, enabled = false) }
    },
)
