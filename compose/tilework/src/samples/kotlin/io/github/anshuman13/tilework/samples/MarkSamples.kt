package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.Avatar
import io.github.anshuman13.tilework.AvatarGroup
import io.github.anshuman13.tilework.Badge
import io.github.anshuman13.tilework.BadgeTone
import io.github.anshuman13.tilework.BadgedIcon
import io.github.anshuman13.tilework.ContentColor
import io.github.anshuman13.tilework.DotState
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.NavBar
import io.github.anshuman13.tilework.PercentRing
import io.github.anshuman13.tilework.RailItem
import io.github.anshuman13.tilework.RowState
import io.github.anshuman13.tilework.SlotText
import io.github.anshuman13.tilework.Spinner
import io.github.anshuman13.tilework.StateIcon
import io.github.anshuman13.tilework.Status
import io.github.anshuman13.tilework.StatusDot
import io.github.anshuman13.tilework.Tag
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.WorkArc
import io.github.anshuman13.tilework.palette

@Composable
internal fun BadgeSample() {
    Column {
        ListRow("Noor Lind", "On the train", state = { Badge("3", BadgeTone.New) })
        ListRow("Garden club", "Plants for free", state = { Badge("128", BadgeTone.Quiet) })
    }
}

@PreviewLightDark
@Composable
private fun BadgePreview() = Framed { BadgeSample() }

@Composable
internal fun BadgedIconSample() {
    NavBar(
        listOf(
            RailItem("Notes", selected = true, onClick = {}) { TileworkIcon("note") },
            RailItem("Messages", selected = false, onClick = {}) {
                BadgedIcon(badge = { Badge("3", BadgeTone.New) }) {
                    TileworkIcon("mail", desc = "3 new messages")
                }
            }
        )
    )
}

@PreviewLightDark
@Composable
private fun BadgedIconPreview() = Framed { BadgedIconSample() }

@Composable
internal fun TagSample() {
    Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        Tag("Draft")
        Tag("Paid", Status.Ok)
        Tag("Due soon", Status.Warn)
        Tag("Failed", Status.Err)
    }
}

@PreviewLightDark
@Composable
private fun TagPreview() = Framed { TagSample() }

@Composable
internal fun StatusDotSample() {
    Column {
        ListRow("Photos", state = { StatusDot(DotState.Ok, desc = "Up to date") })
        ListRow("Notes", state = { StatusDot(DotState.Running, desc = "Copying") })
        ListRow("Music", state = { StatusDot(DotState.Bad, desc = "Not copied") })
    }
}

@PreviewLightDark
@Composable
private fun StatusDotPreview() = Framed { StatusDotSample() }

@Composable
internal fun StateIconSample() {
    Column {
        ListRow("Pick a colour", leading = { StateIcon(RowState.Needs) })
        ListRow("Send the invitations", leading = { StateIcon(RowState.Failed) })
        ListRow("Upload the photos", leading = { StateIcon(RowState.Running) })
        ListRow("Print the tickets", leading = { StateIcon(RowState.Done) })
        ListRow("Pack the bags", leading = { StateIcon(null) })
    }
}

@PreviewLightDark
@Composable
private fun StateIconPreview() = Framed { StateIconSample() }

@Composable
internal fun WorkArcSample() {
    ListRow("Making the album", "About ten minutes left", state = { WorkArc() })
}

@PreviewLightDark
@Composable
private fun WorkArcPreview() = Framed { WorkArcSample() }

@Composable
internal fun SpinnerSample() {
    Row(
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Spinner()
        Text("Saving the note", role = TextRole.Meta)
    }
}

@PreviewLightDark
@Composable
private fun SpinnerPreview() = Framed { SpinnerSample() }

@Composable
internal fun PercentRingSample() {
    val used = Modifier.semantics { contentDescription = "35 percent used" }
    ListRow("Storage", "3.5 of 10 GB", state = { PercentRing(35, palette.ok, used) })
}

@PreviewLightDark
@Composable
private fun PercentRingPreview() = Framed { PercentRingSample() }

@Composable
internal fun AvatarSample() {
    Column {
        listOf("Noor Lind" to "Can edit", "Sam Berg" to "Can read").forEach { (name, role) ->
            ListRow(name, role, leading = { Avatar(name, Modifier.clearAndSetSemantics {}) })
        }
    }
}

@PreviewLightDark
@Composable
private fun AvatarPreview() = Framed { AvatarSample() }

@Composable
internal fun AvatarGroupSample() {
    AvatarGroup(listOf("Noor Lind", "Sam Berg", "Kai Holm", "Ada Vik", "Bo Dahl"), max = 3)
}

@PreviewLightDark
@Composable
private fun AvatarGroupPreview() = Framed { AvatarGroupSample() }

@Composable
internal fun ContentColorSample() {
    ContentColor(palette.accent) {
        Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
            TileworkIcon("heart")
            SlotText("Saved")
        }
    }
}

@PreviewLightDark
@Composable
private fun ContentColorPreview() = Framed { ContentColorSample() }
