package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.github.anshuman13.tilework.Banner
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.EmptyState
import io.github.anshuman13.tilework.ErrorState
import io.github.anshuman13.tilework.Loading
import io.github.anshuman13.tilework.Skeleton
import io.github.anshuman13.tilework.SkeletonRows
import io.github.anshuman13.tilework.Status
import io.github.anshuman13.tilework.ToastCard
import io.github.anshuman13.tilework.Tokens

private val PAGE_HEIGHT = 340.dp

val noticePages = listOf(
    Page("Banner") {
        Sample("Statuses") {
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
                Status.entries.forEach { Banner("This is how ${it.name} looks.", status = it) }
            }
        }
        Sample("With a title, an action and a way to close") {
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
                Banner(
                    "Changes are kept on this phone until you are back.",
                    title = "You are offline",
                    status = Status.Warn,
                    action = "Try again",
                    onDismiss = {}
                )
                Banner("A new version is ready.", action = "Update", onDismiss = {})
            }
        }
    },
    Page("EmptyState") {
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
    Page("ErrorState") {
        Sample("With the raw message") {
            ErrorState("The notes did not load", raw = "timeout after 30000 ms", onRetry = {})
        }
        Sample("In a list") { ErrorState("The notes did not load", onRetry = {}) }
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
    Page("Loading") { Sample("With its text") { Loading("Loading notes") } },
    Page("Skeleton", "SkeletonRows") {
        Sample("One block") { Skeleton(Modifier.fillMaxWidth().height(Tokens.buttonLg)) }
        Sample("Rows", wide = true) {
            SkeletonRows(2)
            SkeletonRows(2, leading = true)
        }
    },
    Page("ToastCard") {
        Sample("With and without an action") {
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
                ToastCard("Note saved")
                ToastCard("Note deleted", action = "Undo")
            }
        }
    },
)
