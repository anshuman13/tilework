package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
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
import io.github.anshuman13.tilework.PercentRing
import io.github.anshuman13.tilework.RowState
import io.github.anshuman13.tilework.SlotText
import io.github.anshuman13.tilework.Spinner
import io.github.anshuman13.tilework.StateIcon
import io.github.anshuman13.tilework.Status
import io.github.anshuman13.tilework.StatusDot
import io.github.anshuman13.tilework.Tag
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.WorkArc
import io.github.anshuman13.tilework.palette

@Composable
internal fun BadgeSample() {
    Badge("3", BadgeTone.New)
}

@PreviewLightDark
@Composable
private fun BadgePreview() = Framed { BadgeSample() }

@Composable
internal fun BadgedIconSample() {
    BadgedIcon(badge = { Badge("3", BadgeTone.New) }) { TileworkIcon("bell", desc = "3 new messages") }
}

@PreviewLightDark
@Composable
private fun BadgedIconPreview() = Framed { BadgedIconSample() }

@Composable
internal fun TagSample() {
    Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        Tag("Draft")
        Tag("Paid", Status.Ok)
    }
}

@PreviewLightDark
@Composable
private fun TagPreview() = Framed { TagSample() }

@Composable
internal fun StatusDotSample() {
    ListRow("Backup", state = { StatusDot(DotState.Ok, desc = "Up to date") })
}

@PreviewLightDark
@Composable
private fun StatusDotPreview() = Framed { StatusDotSample() }

@Composable
internal fun StateIconSample() {
    Column {
        ListRow("Upload photos", leading = { StateIcon(RowState.Running) })
        ListRow("Print tickets", leading = { StateIcon(RowState.Done) })
    }
}

@PreviewLightDark
@Composable
private fun StateIconPreview() = Framed { StateIconSample() }

@Composable
internal fun WorkArcSample() {
    ListRow("Upload photos", state = { WorkArc() })
}

@PreviewLightDark
@Composable
private fun WorkArcPreview() = Framed { WorkArcSample() }

@Composable
internal fun SpinnerSample() {
    Spinner()
}

@PreviewLightDark
@Composable
private fun SpinnerPreview() = Framed { SpinnerSample() }

@Composable
internal fun PercentRingSample() {
    PercentRing(35, palette.ok, Modifier.semantics { contentDescription = "Storage: 35 percent used" })
}

@PreviewLightDark
@Composable
private fun PercentRingPreview() = Framed { PercentRingSample() }

@Composable
internal fun AvatarSample() {
    Avatar("Noor Lind")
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
