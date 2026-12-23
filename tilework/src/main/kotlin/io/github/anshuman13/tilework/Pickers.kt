package io.github.anshuman13.tilework

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.DisableSelection
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.DateRangePicker
import androidx.compose.material3.DateRangePickerDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Text
import androidx.compose.material3.TimePicker
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.material3.rememberDateRangePickerState
import androidx.compose.material3.rememberTimePickerState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneOffset

private fun LocalDate.utcMillis() = atStartOfDay().toInstant(ZoneOffset.UTC).toEpochMilli()

private fun utcDay(millis: Long): LocalDate = Instant.ofEpochMilli(millis).atZone(ZoneOffset.UTC).toLocalDate()

// DatePicker counts in UTC midnights, so the day goes in and comes out as a LocalDate.
/**
 * Asks for a day; [onDismissButton] is the second button, so it can also mean "No date".
 *
 * @param initial The day that is chosen at first.
 * @param confirm The text of the main button.
 * @param dismiss The text of the second button.
 * @param onConfirm Gets the day; close the dialog here.
 * @param onDismissButton Runs after a tap on the second button.
 * @sample io.github.anshuman13.tilework.samples.DateDialogSample
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
public fun DateDialog(
    initial: LocalDate,
    confirm: String,
    dismiss: String,
    onConfirm: (LocalDate?) -> Unit,
    onDismissButton: () -> Unit,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier
) {
    val picker =
        rememberDatePickerState(
            initialSelectedDateMillis = initial.utcMillis()
        )
    DatePickerDialog(
        onDismissRequest = onDismiss,
        modifier = modifier,
        confirmButton = {
            DisableSelection {
                Button(confirm, {
                    onConfirm(
                        picker.selectedDateMillis?.let(::utcDay)
                    )
                }, variant = ButtonVariant.Plain, size = ButtonSize.Sm)
            }
        },
        dismissButton = {
            DisableSelection { Button(dismiss, onDismissButton, variant = ButtonVariant.Plain, size = ButtonSize.Sm) }
        },
    ) { DisableSelection { DatePicker(picker) } }
}

/**
 * Asks for a period; the button stays off until both ends are picked. [onDismissButton] is the second button.
 *
 * @param initial The period that is chosen at first; null for none.
 * @param confirm The text of the main button.
 * @param dismiss The text of the second button.
 * @param onConfirm Gets the period; close the dialog here.
 * @param onDismissButton Runs after a tap on the second button.
 * @sample io.github.anshuman13.tilework.samples.DateRangeDialogSample
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
public fun DateRangeDialog(
    initial: ClosedRange<LocalDate>?,
    confirm: String,
    dismiss: String,
    onConfirm: (ClosedRange<LocalDate>) -> Unit,
    onDismissButton: () -> Unit,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier
) {
    val picker = rememberDateRangePickerState(
        initialSelectedStartDateMillis = initial?.start?.utcMillis(),
        initialSelectedEndDateMillis = initial?.endInclusive?.utcMillis()
    )
    val start = picker.selectedStartDateMillis?.let(::utcDay)
    val end = picker.selectedEndDateMillis?.let(::utcDay)
    DatePickerDialog(
        onDismissRequest = onDismiss,
        modifier = modifier,
        confirmButton = {
            DisableSelection {
                Button(
                    confirm,
                    { if (start != null && end != null) onConfirm(start..end) },
                    variant = ButtonVariant.Plain,
                    size = ButtonSize.Sm,
                    enabled = start != null && end != null
                )
            }
        },
        dismissButton = {
            DisableSelection { Button(dismiss, onDismissButton, variant = ButtonVariant.Plain, size = ButtonSize.Sm) }
        },
    ) {
        DisableSelection {
            // Material's own heading is too wide for two dates with a year.
            DateRangePicker(
                picker,
                title = {
                    DateRangePickerDefaults.DateRangePickerTitle(
                        picker.displayMode,
                        Modifier.padding(start = Tokens.sp12, top = Tokens.sp8)
                    )
                },
                headline = {
                    val days = listOfNotNull(start, end).joinToString(" - ", transform = ::mediumDate)
                    Text(
                        days.ifEmpty { LocalStrings.current.choose },
                        Modifier.padding(start = Tokens.sp12, bottom = Tokens.sp6),
                        style = Type.headline
                    )
                }
            )
        }
    }
}

/**
 * Asks for a time on a 24-hour clock; [onDismissButton] is the second button.
 *
 * @param title What the time is for.
 * @param hour The hour that is chosen at first, 0 to 23.
 * @param minute The minute that is chosen at first.
 * @param confirm The text of the main button.
 * @param dismiss The text of the second button.
 * @param onConfirm Gets the hour and the minute; close the dialog here.
 * @param onDismissButton Runs after a tap on the second button.
 * @sample io.github.anshuman13.tilework.samples.TimeDialogSample
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
public fun TimeDialog(
    title: String,
    hour: Int,
    minute: Int,
    confirm: String,
    dismiss: String,
    onConfirm: (Int, Int) -> Unit,
    onDismissButton: () -> Unit,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier
) {
    val time = rememberTimePickerState(initialHour = hour, initialMinute = minute, is24Hour = true)
    AlertDialog(
        onDismissRequest = onDismiss,
        modifier = modifier,
        containerColor = palette.raised,
        shape = RoundedCornerShape(Tokens.radiusLg),
        title = { DisableSelection { Text(title, style = Type.headline, color = palette.fg) } },
        text = { DisableSelection { TimePicker(time) } },
        confirmButton = {
            DisableSelection {
                Button(
                    confirm,
                    { onConfirm(time.hour, time.minute) },
                    variant = ButtonVariant.Plain,
                    size = ButtonSize.Sm
                )
            }
        },
        dismissButton = {
            DisableSelection { Button(dismiss, onDismissButton, variant = ButtonVariant.Plain, size = ButtonSize.Sm) }
        },
    )
}
