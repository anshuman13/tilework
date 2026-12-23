package io.github.anshuman13.tilework.gallery

import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonRow
import io.github.anshuman13.tilework.ButtonSize
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.Checkbox
import io.github.anshuman13.tilework.Chip
import io.github.anshuman13.tilework.ChipRow
import io.github.anshuman13.tilework.ChipTone
import io.github.anshuman13.tilework.Choice
import io.github.anshuman13.tilework.ChoiceRow
import io.github.anshuman13.tilework.ChoiceSize
import io.github.anshuman13.tilework.ExtendedFab
import io.github.anshuman13.tilework.Fab
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.Link
import io.github.anshuman13.tilework.RadioGroup
import io.github.anshuman13.tilework.RangeSlider
import io.github.anshuman13.tilework.SegmentedControl
import io.github.anshuman13.tilework.Slider
import io.github.anshuman13.tilework.Switch
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TriStateCheckbox

private val SIZES = listOf(Choice("s", "Small"), Choice("m", "Medium"), Choice("l", "Large"))

val controlPages = listOf(
    Page("Button", "ButtonRow") {
        Sample("Variants") { Side { ButtonVariant.entries.forEach { Button(it.name, {}, variant = it) } } }
        Sample("Sizes") {
            Side { ButtonSize.entries.forEach { Button(it.name, {}, size = it) } }
        }
        Sample("With an icon") {
            Side {
                Button("Add note", {}, icon = "add", variant = ButtonVariant.Filled)
                Button("Delete", {}, icon = "trash", variant = ButtonVariant.Danger)
            }
        }
        Sample("Off") {
            Side { ButtonVariant.entries.forEach { Button(it.name, {}, variant = it, enabled = false) } }
        }
        Sample("Full width") {
            Button("Save", {}, variant = ButtonVariant.Filled, size = ButtonSize.Lg, fill = true)
        }
        Sample("Side by side", wide = true) {
            ButtonRow {
                Button("Not now", {}, Modifier.weight(1f))
                Button("Save", {}, Modifier.weight(1f), variant = ButtonVariant.Filled)
            }
        }
    },
    Page("IconBtn") {
        Sample("Plain, chosen, off") {
            var on by held(true)
            Side {
                IconBtn("edit", "Edit", {})
                IconBtn("star-full", "Favourite", { on = !on }, on = on)
                IconBtn("trash", "Delete", {}, enabled = false)
            }
        }
    },
    Page("Fab", "ExtendedFab") {
        Sample("Icon alone") { Fab("add", "Add note", {}) }
        Sample("With words") {
            Side {
                ExtendedFab("New note", {}, icon = "add")
                ExtendedFab("New note", {})
            }
        }
    },
    Page("Link") {
        Sample("Roles") {
            Link("Read the guide", {})
            Link("Privacy", {}, role = TextRole.Caption)
            Link("Not yet", {}, enabled = false)
        }
    },
    Page("Chip", "ChipRow") {
        Sample("Filters", wide = true) {
            var picked by held("All")
            ChipRow {
                listOf("All", "Open", "Done", "Shared with me", "Archived").forEach { name ->
                    Chip(name, { picked = name }, on = name == picked)
                }
            }
        }
        Sample("Facts") {
            Side {
                Chip("Tomorrow", {}, icon = "calendar")
                Chip("Yesterday", {}, late = true, icon = "calendar")
                Chip("Today", {}, warn = true, icon = "calendar")
                Chip("No date", {}, quiet = true, icon = "calendar")
                Chip("Not tappable", null)
            }
        }
        Sample("Tones and a mark at the end") {
            Side {
                Chip("Home", {}, tone = ChipTone.Blue)
                Chip("Garden", {}, tone = ChipTone.Violet)
                Chip("Alex", {}, on = true, trailingIcon = "close", trailingLabel = "Remove Alex")
            }
        }
    },
    Page("Checkbox", "TriStateCheckbox") {
        Sample("States") {
            var on by held(true)
            Checkbox(on, { on = it }, "Remind me")
            Checkbox(false, {}, "Repeat every week", hint = "Starts on the first day you pick")
            Checkbox(false, {}, "I have read the rules", error = "Tick this to go on")
            Checkbox(true, {}, "Off and chosen", enabled = false)
            Checkbox(false, {}, "Small", size = ChoiceSize.Sm)
        }
        Sample("Three states") {
            TriStateCheckbox(true, {}, "All lists")
            TriStateCheckbox(null, {}, "Some lists", hint = "2 of 5")
            TriStateCheckbox(false, {}, "No lists")
            TriStateCheckbox(null, {}, "Off", enabled = false)
        }
    },
    Page("RadioGroup") {
        Sample("With a label") {
            var pick by held("m")
            RadioGroup(SIZES, pick, { pick = it }, label = "Size", hint = "You can change this later")
        }
        Sample("With an error") { RadioGroup(SIZES, null, {}, label = "Size", error = "Pick a size") }
        Sample("One off, all off") {
            RadioGroup(
                listOf(Choice("a", "Post", "Two days"), Choice("b", "Courier", "Not on Sunday", enabled = false)),
                "a",
                {}
            )
            RadioGroup(SIZES.take(2), "s", {}, enabled = false)
        }
    },
    Page("ChoiceRow") {
        Sample("In a list", wide = true) {
            var pick by held("English")
            listOf("English", "Norwegian", "Hindi").forEach { name ->
                ChoiceRow(name, checked = name == pick, onClick = { pick = name })
            }
            ChoiceRow("System", "Follows the phone", checked = false, onClick = {})
        }
    },
    Page("Switch") {
        Sample("States") {
            var on by held(true)
            Switch(on, { on = it }, "Notifications")
            Switch(false, {}, "Quiet hours", hint = "From 22:00 to 07:00")
            Switch(true, {}, "Small", size = ChoiceSize.Sm)
            Switch(true, {}, "On and off limits", enabled = false)
            Switch(false, {}, "Off limits", enabled = false)
        }
    },
    Page("SegmentedControl") {
        Sample("Two, three and four") {
            var pick by held("m")
            Side {
                SegmentedControl(listOf(Choice("a", "List"), Choice("b", "Board")), "a", {})
                SegmentedControl(SIZES, pick, { pick = it })
                SegmentedControl(listOf("Day", "Week", "Month", "Year").map { Choice(it, it) }, "Week", {})
            }
        }
        Sample("Off") { SegmentedControl(SIZES, "s", {}, enabled = false) }
    },
    Page("Slider") {
        Sample("Plain") {
            var value by held(0.4f)
            Slider(value, { value = it }, "Volume")
        }
        Sample("With stops") {
            var value by held(3f)
            Slider(value, { value = it }, "People", range = 1f..6f, steps = 4, format = { "${it.toInt()}" })
        }
        Fields("Ends and off") {
            Slider(0f, {}, "Empty", hint = "Nothing yet")
            Slider(1f, {}, "Full")
            Slider(0.6f, {}, "Off", enabled = false)
        }
    },
    Page("RangeSlider") {
        Sample("Plain") {
            var value by held(200f..650f)
            RangeSlider(value, { value = it }, "Price", range = 0f..1000f, format = { "${it.toInt()} kr" })
        }
        Sample("With stops and off") {
            RangeSlider(2f..5f, {}, "Rooms", range = 1f..6f, steps = 4, format = { "${it.toInt()}" })
            RangeSlider(0.2f..0.8f, {}, "Off", enabled = false)
        }
    },
)
