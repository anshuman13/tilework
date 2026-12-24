package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import io.github.anshuman13.tilework.Badge
import io.github.anshuman13.tilework.BadgeTone
import io.github.anshuman13.tilework.BadgedIcon
import io.github.anshuman13.tilework.Banner
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.DotState
import io.github.anshuman13.tilework.EmptyState
import io.github.anshuman13.tilework.ErrorState
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.Loading
import io.github.anshuman13.tilework.PercentRing
import io.github.anshuman13.tilework.Progress
import io.github.anshuman13.tilework.ProgressTone
import io.github.anshuman13.tilework.RowState
import io.github.anshuman13.tilework.SNACK_MS
import io.github.anshuman13.tilework.Skeleton
import io.github.anshuman13.tilework.SkeletonRows
import io.github.anshuman13.tilework.SnackHost
import io.github.anshuman13.tilework.SnackState
import io.github.anshuman13.tilework.Spinner
import io.github.anshuman13.tilework.StateIcon
import io.github.anshuman13.tilework.Status
import io.github.anshuman13.tilework.StatusDot
import io.github.anshuman13.tilework.Step
import io.github.anshuman13.tilework.StepState
import io.github.anshuman13.tilework.Steps
import io.github.anshuman13.tilework.Tag
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Toast
import io.github.anshuman13.tilework.ToastCard
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.WorkArc
import io.github.anshuman13.tilework.dotWord
import io.github.anshuman13.tilework.palette
import io.github.anshuman13.tilework.rememberShowSnack
import kotlinx.coroutines.launch

private val PAGE_HEIGHT = 340.dp

val feedbackPages = listOf(
    Page("Toast", "Toast", "ToastCard", "SnackHost") {
        Sample("Shows for five seconds") {
            val state = remember { SnackState() }
            ToastButton("Delete", "Note deleted", "Undo", state)
            Toast(state)
        }
        Samples("With and without an action") {
            Part("Stays in the page") { ToastCard("Note saved") }
            DocsOnly { ToastCard("Note deleted", action = "Undo") }
        }
        Sample("Without an action") {
            val state = remember { SnackState() }
            ToastButton("Save", "Note saved", null, state)
            SnackHost(state)
        }
    },
    Page("Banner", "Banner") {
        Samples("Statuses") {
            BANNERS.forEach { (status, text) -> Part(status.name) { Banner(text, status = status) } }
        }
        Samples("With a title, an action and a way to close") {
            Part("With a title, an action and a way to close") {
                Banner(
                    "Changes are kept on this phone until you are back.",
                    title = "You are offline",
                    status = Status.Warn,
                    action = "Try again",
                    onDismiss = {}
                )
            }
            DocsOnly { Banner("A new version is ready.", action = "Update", onDismiss = {}) }
        }
    },
    Page("Empty state", "EmptyState") {
        Sample("In a list") { EmptyState("No notes yet") }
        Sample("On a page") {
            EmptyState(
                "No notes yet",
                Modifier.height(PAGE_HEIGHT),
                hint = "What you write down shows here, newest first.",
                icon = "note",
                small = false,
                action = { Button("Add note", {}, variant = ButtonVariant.Filled) }
            )
        }
    },
    Page("Error state", "ErrorState") {
        Sample("In a list") { ErrorState("The notes did not load", onRetry = {}) }
        Sample("With the raw message") {
            ErrorState("The notes did not load", raw = "timeout after 30000 ms", onRetry = {})
        }
        Sample("On a page") {
            ErrorState(
                "The notes did not load",
                Modifier.height(PAGE_HEIGHT),
                detail = "The phone is offline.",
                small = false,
                onRetry = {}
            )
        }
    },
    Page("Spinner", "Spinner", "Loading") {
        Sample("Short load") { Spinner() }
        Sample("With its text") { Loading("Loading notes") }
    },
    Page("Skeleton", "Skeleton", "SkeletonRows") {
        Sample("One block") { Skeleton(Modifier.fillMaxWidth().height(Tokens.buttonLg)) }
        Samples("Rows", wide = true) {
            Part("Rows") { SkeletonRows(2) }
            Part("Rows with a picture") { SkeletonRows(2, leading = true) }
        }
    },
    Page("Progress", "Progress", "PercentRing") {
        Samples("Tones", gap = Tokens.sp6) {
            Part("Part of the way") { Named("Uploading") { Progress(0.35f) } }
            Part("Done") { Named("Saved") { Progress(1f, tone = ProgressTone.Ok) } }
            Part("Neutral") { Named("Paused") { Progress(3f, max = 8f, tone = ProgressTone.Neutral) } }
            Part("Small") { Named("Copying") { Progress(0.6f, small = true) } }
            DocsOnly { Named("Waiting") { Progress(0f) } }
        }
        Samples("Empty to full", side = true) {
            DocsOnly { PercentRing(0, palette.ok) }
            Part("Ring") { PercentRing(35, palette.ok) }
            DocsOnly {
                PercentRing(80, palette.warn)
                PercentRing(100, palette.err)
            }
        }
    },
    Page("Steps", "Steps") {
        Sample("States", "Done, failed, current and to do", wide = true) {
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
    Page("Badge", "Badge", "BadgedIcon") {
        Samples("Tones", side = true) {
            BADGES.forEach { (tone, text) -> Part(tone.name) { Badge(text, tone) } }
            DocsOnly { Badge("Running", BadgeTone.Running) }
        }
        Samples("Counts", side = true) {
            DocsOnly {
                Badge("3")
                Badge("128", BadgeTone.Quiet)
            }
            Part("On an icon") {
                BadgedIcon({ Badge("3", BadgeTone.New) }) { TileworkIcon("bell", size = Tokens.iconMd) }
            }
        }
    },
    Page("Tag", "Tag") {
        Samples("Statuses", side = true) {
            TAGS.forEach { (status, text) ->
                Part(status.name) { Tag(text, status) }
            }
        }
    },
    Page("Status dot", "StatusDot", "StateIcon", "WorkArc") {
        Samples("States") {
            DotState.entries.forEach {
                if (it == DotState.Running) DocsOnly { Dot(it) } else Part(it.name) { Dot(it) }
            }
        }
        Samples("States, and none", wide = true) {
            ROWS.forEach { (state, title) ->
                Part("In a row: ${state.name}") {
                    ListRow(title, leading = { StateIcon(state) })
                }
            }
            DocsOnly { ListRow("No state", leading = { StateIcon(null) }) }
        }
        Sample("Long work") { WorkArc() }
    },
)

private val BADGES = listOf(
    BadgeTone.Default to "3",
    BadgeTone.Quiet to "128",
    BadgeTone.Waiting to "Your turn",
    BadgeTone.Done to "Paid",
    BadgeTone.Failed to "Not sent",
    BadgeTone.New to "2 new",
)

private val BANNERS = listOf(
    Status.Neutral to "The garden is closed in winter.",
    Status.Ok to "All notes are saved.",
    Status.Warn to "The storage is nearly full.",
    Status.Err to "The backup failed.",
    Status.Info to "A new version is ready.",
)

private val TAGS = listOf(
    Status.Neutral to "Draft",
    Status.Ok to "Paid",
    Status.Warn to "Due today",
    Status.Err to "Not sent",
    Status.Info to "Shared",
)

private val ROWS = listOf(
    RowState.Needs to "Pick a colour",
    RowState.Failed to "Send the invitations",
    RowState.Running to "Copy the photos",
    RowState.Done to "Book the train",
)

@Composable
private fun Named(word: String, bar: @Composable () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp2)) {
        DocsOnly { Text(word, role = TextRole.Meta) }
        bar()
    }
}

@Composable
private fun Dot(state: DotState) = Row(
    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
    verticalAlignment = Alignment.CenterVertically
) {
    StatusDot(state)
    DocsOnly { Text(dotWord(state) ?: "Nothing new") }
}

@Composable
private fun ToastButton(name: String, text: String, action: String?, state: SnackState) {
    val show = rememberShowSnack(state)
    val scope = rememberCoroutineScope()
    Button(name, { scope.launch { show(text, action, SNACK_MS) } }, Modifier.testTag(OPENER))
}
