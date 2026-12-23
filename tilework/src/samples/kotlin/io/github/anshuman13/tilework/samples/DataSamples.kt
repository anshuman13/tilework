package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ColumnAlign
import io.github.anshuman13.tilework.KeyValueItem
import io.github.anshuman13.tilework.KeyValueList
import io.github.anshuman13.tilework.Meter
import io.github.anshuman13.tilework.Progress
import io.github.anshuman13.tilework.RailRow
import io.github.anshuman13.tilework.StatTile
import io.github.anshuman13.tilework.Step
import io.github.anshuman13.tilework.StepState
import io.github.anshuman13.tilework.Steps
import io.github.anshuman13.tilework.Table
import io.github.anshuman13.tilework.TableColumn
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TimelineRow
import io.github.anshuman13.tilework.palette
import io.github.anshuman13.tilework.statChange

@Composable
internal fun TableSample() {
    Table(
        columns = listOf(TableColumn("Seed", weight = 2f), TableColumn("Packs", align = ColumnAlign.End)),
        rows = listOf(listOf("Beans", "3"), listOf("Dill", "1"))
    )
}

@PreviewLightDark
@Composable
private fun TablePreview() = Framed { TableSample() }

@Composable
internal fun ProgressSample() {
    Progress(value = 3f, max = 8f)
}

@PreviewLightDark
@Composable
private fun ProgressPreview() = Framed { ProgressSample() }

@Composable
internal fun MeterSample() {
    Meter("Storage", value = 82.0, amount = "8.2 of 10 GB")
}

@PreviewLightDark
@Composable
private fun MeterPreview() = Framed { MeterSample() }

@Composable
internal fun StatTileSample() {
    StatTile("Steps", "8,420", change = statChange(value = 8420.0, base = 7600.0), note = "since last week")
}

@PreviewLightDark
@Composable
private fun StatTilePreview() = Framed { StatTileSample() }

@Composable
internal fun KeyValueListSample() {
    KeyValueList(listOf(KeyValueItem("Leaves", "9:12"), KeyValueItem("Seats", "41 and 42")))
}

@PreviewLightDark
@Composable
private fun KeyValueListPreview() = Framed { KeyValueListSample() }

@Composable
internal fun TimelineRowSample() {
    Column {
        TimelineRow("9:12", "Train leaves", icon = "rocket")
        TimelineRow("12:40", "Lunch by the sea", meta = "Table for four", last = true)
    }
}

@PreviewLightDark
@Composable
private fun TimelineRowPreview() = Framed { TimelineRowSample() }

@Composable
internal fun RailRowSample() {
    Column {
        RailRow(palette.ok, ring = null, label = "Done") { Text("Photos copied") }
        RailRow(palette.hueSky, ring = palette.hueSky, label = "Running") { Text("Making the album") }
    }
}

@PreviewLightDark
@Composable
private fun RailRowPreview() = Framed { RailRowSample() }

@Composable
internal fun StepsSample() {
    Steps(
        listOf(
            Step("Pick a bed", StepState.Done),
            Step("Order the seeds", StepState.Current, meta = "Two shops have them") { Button("Order", onClick = {}) },
            Step("Plant them")
        )
    )
}

@PreviewLightDark
@Composable
private fun StepsPreview() = Framed { StepsSample() }
