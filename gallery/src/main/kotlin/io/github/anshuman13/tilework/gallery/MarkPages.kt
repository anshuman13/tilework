package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Alignment
import androidx.compose.ui.graphics.painter.ColorPainter
import io.github.anshuman13.tilework.Avatar
import io.github.anshuman13.tilework.AvatarGroup
import io.github.anshuman13.tilework.AvatarSize
import io.github.anshuman13.tilework.Badge
import io.github.anshuman13.tilework.BadgeTone
import io.github.anshuman13.tilework.BadgedIcon
import io.github.anshuman13.tilework.Chevron
import io.github.anshuman13.tilework.ContentColor
import io.github.anshuman13.tilework.DotState
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.PercentRing
import io.github.anshuman13.tilework.RowState
import io.github.anshuman13.tilework.SlotText
import io.github.anshuman13.tilework.Spinner
import io.github.anshuman13.tilework.StateIcon
import io.github.anshuman13.tilework.Status
import io.github.anshuman13.tilework.StatusDot
import io.github.anshuman13.tilework.Tag
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.WorkArc
import io.github.anshuman13.tilework.label
import io.github.anshuman13.tilework.palette

val markPages = listOf(
    Page("TileworkIcon") {
        Sample("Sizes") {
            Side { listOf(Tokens.iconSm, Tokens.icon, Tokens.iconMd).forEach { TileworkIcon("calendar", size = it) } }
        }
        Sample("Some of the icons") {
            Side { ICONS.forEach { TileworkIcon(it, size = Tokens.iconMd) } }
        }
    },
    Page("Badge", "BadgedIcon") {
        Sample("Tones") { Side { BadgeTone.entries.forEach { Badge(it.name, it) } } }
        Sample("Counts") {
            Side {
                Badge("3")
                Badge("128", BadgeTone.Quiet)
                BadgedIcon({ Badge("3", BadgeTone.New) }) { TileworkIcon("bell", size = Tokens.iconMd) }
            }
        }
    },
    Page("Tag") { Sample("Statuses") { Side { Status.entries.forEach { Tag(it.name, it) } } } },
    Page("StatusDot") {
        Sample("States") {
            DotState.entries.forEach {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    StatusDot(it)
                    Text(it.name)
                }
            }
        }
    },
    Page("StateIcon") {
        Sample("States, and none", wide = true) {
            RowState.entries.forEach { ListRow(it.label(), leading = { StateIcon(it) }) }
            ListRow("No state", leading = { StateIcon(null) })
        }
    },
    Page("WorkArc", "Spinner") {
        Sample("Long work") { WorkArc() }
        Sample("Short load") { Spinner() }
    },
    Page("PercentRing") {
        Sample("Empty to full") {
            Side {
                PercentRing(0, palette.ok)
                PercentRing(35, palette.ok)
                PercentRing(80, palette.warn)
                PercentRing(100, palette.err)
            }
        }
    },
    Page("Avatar", "AvatarGroup") {
        Sample("Sizes") { Side { AvatarSize.entries.forEach { Avatar("Noor Lind", size = it) } } }
        Sample("With a picture, one name") {
            Side {
                Avatar("Sam Berg", image = ColorPainter(palette.hueTeal))
                Avatar("Sam")
            }
        }
        Sample("Groups") {
            AvatarGroup(listOf("Noor Lind", "Sam Berg", "Kai Holm"))
            AvatarGroup(listOf("Noor Lind", "Sam Berg", "Kai Holm", "Ada Vik", "Bo Dahl", "Liv Moe"))
        }
    },
    Page("Chevron") {
        Sample("With and without a count", wide = true) {
            ListRow("Garden plan", trailing = { Chevron() }, onClick = {})
            ListRow("Shopping", trailing = { Chevron(count = "4") }, onClick = {})
        }
    },
    Page("ContentColor", "SlotText") {
        Sample("Icons and text take the colour") {
            ContentColor(palette.accent) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    TileworkIcon("heart")
                    SlotText("Saved")
                }
            }
        }
    },
)

private val ICONS = listOf(
    "add", "edit", "trash", "search", "gear", "home", "calendar", "bell", "check", "close", "folder", "file", "note",
    "mail", "lock", "eye", "heart", "star-full", "star-empty", "person", "share", "cloud", "gift", "flame", "tag", "pin"
)
