package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ColumnAlign
import io.github.anshuman13.tilework.KeyValueItem
import io.github.anshuman13.tilework.KeyValueList
import io.github.anshuman13.tilework.KeyValueTone
import io.github.anshuman13.tilework.Meter
import io.github.anshuman13.tilework.Progress
import io.github.anshuman13.tilework.ProgressTone
import io.github.anshuman13.tilework.RailRow
import io.github.anshuman13.tilework.StatTile
import io.github.anshuman13.tilework.StatTone
import io.github.anshuman13.tilework.Step
import io.github.anshuman13.tilework.StepState
import io.github.anshuman13.tilework.Steps
import io.github.anshuman13.tilework.Table
import io.github.anshuman13.tilework.TableColumn
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TimelineRow
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.palette
import io.github.anshuman13.tilework.railRowH
import io.github.anshuman13.tilework.statChange

val dataPages = listOf(
    Page("Table") {
        val columns = listOf(
            TableColumn("Plant", 2f),
            TableColumn("Bed"),
            TableColumn("Count", align = ColumnAlign.End)
        )
        Sample("Rows") {
            Table(
                columns,
                listOf(listOf("Tomato", "A", "12"), listOf("Sweet pea, climbing", "B", "8"), listOf("Kale", "A", "104"))
            )
        }
        Sample("Empty") { Table(columns, emptyList(), empty = "Nothing planted") }
    },
    Page("Progress") {
        Sample("Tones") {
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp6)) {
                Progress(0.35f)
                Progress(1f, tone = ProgressTone.Ok)
                Progress(3f, max = 8f, tone = ProgressTone.Neutral)
                Progress(0.6f, small = true)
                Progress(0f)
            }
        }
    },
    Page("Meter") {
        Sample("Below, near and at the limit") {
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp8)) {
                Meter("Storage", 42.0, meta = "4.2 of 10 GB")
                Meter("Photos", 86.0, mark = 60.0)
                Meter("Budget", 520.0, limit = 500.0, amount = "520 kr")
            }
        }
    },
    Page("StatTile") {
        Sample("Changes") {
            Side(Alignment.Top) {
                StatTile("Steps", "8 214", change = statChange(8214.0, 7600.0))
                StatTile("Sleep", "6 h 10 min", change = statChange(370.0, 430.0))
                StatTile("Water", "1.5 l", note = "Goal 2 l")
                StatTile("Balance", "+320 kr", tone = StatTone.Gain)
            }
        }
    },
    Page("KeyValueList") {
        Sample("Facts", wide = true) {
            KeyValueList(
                listOf(
                    KeyValueItem("Created", "12 March 2026"),
                    KeyValueItem("Saved this month", "+320 kr", KeyValueTone.Gain),
                    KeyValueItem("Spent more on food", "-140 kr", KeyValueTone.Loss),
                    KeyValueItem("Place", "None", KeyValueTone.Muted),
                    KeyValueItem("Address", "The yellow house behind the old school, second door on the left")
                )
            )
        }
    },
    Page("TimelineRow") {
        Sample("A day", wide = true) {
            TimelineRow("09:00", "Breakfast", icon = "home")
            TimelineRow("11:30", "Walk to the lighthouse", meta = "Bring water", selected = true, onClick = {})
            TimelineRow("16:00", "Train home", last = true)
        }
    },
    Page("Steps") {
        Sample("States", wide = true) {
            Steps(
                listOf(
                    Step("Pick a bed", StepState.Done),
                    Step("Dig it over", StepState.Failed, meta = "The ground is frozen"),
                    Step("Order the seeds", StepState.Current, meta = "Two shops have them") {
                        Button("Order", {})
                    },
                    Step("Plant them")
                )
            )
        }
    },
    Page("RailRow") {
        Sample("Steps") {
            RailRow(palette.ok, null, "Done") { RailText("Picked the colours") }
            RailRow(palette.hueSky, palette.hueSky, "Running") {
                RailText("Painting the fence")
                Text("Two boards left", role = TextRole.Meta)
            }
            RailRow(palette.borderStrong, null, "Not started") { RailText("Clean the brushes") }
        }
    },
)

@Composable
private fun RailText(text: String) = Box(Modifier.height(railRowH), Alignment.CenterStart) { Text(text) }
