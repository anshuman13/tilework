package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.Banner
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.EmptyState
import io.github.anshuman13.tilework.ErrorState
import io.github.anshuman13.tilework.Loading
import io.github.anshuman13.tilework.Skeleton
import io.github.anshuman13.tilework.SkeletonRows
import io.github.anshuman13.tilework.Status
import io.github.anshuman13.tilework.Tokens

@Composable
internal fun BannerSample() {
    var shown by remember { mutableStateOf(true) }
    if (shown) {
        Banner(
            "Changes are sent when you are back online.",
            title = "Offline",
            status = Status.Warn,
            action = "Try again",
            onAction = {},
            onDismiss = { shown = false }
        )
    }
}

@PreviewLightDark
@Composable
private fun BannerPreview() = Framed { BannerSample() }

@Composable
internal fun EmptyStateSample() {
    EmptyState("No notes yet", hint = "Write one and it shows up here.", icon = "note") {
        Button("New note", onClick = {})
    }
}

@PreviewLightDark
@Composable
private fun EmptyStatePreview() = Framed { EmptyStateSample() }

@Composable
internal fun ErrorStateSample() {
    ErrorState("Notes could not load", detail = "There is no connection.", onRetry = {})
}

@PreviewLightDark
@Composable
private fun ErrorStatePreview() = Framed { ErrorStateSample() }

@Composable
internal fun LoadingSample() {
    Loading("Loading notes")
}

@PreviewLightDark
@Composable
private fun LoadingPreview() = Framed { LoadingSample() }

@Composable
internal fun SkeletonSample() {
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        Skeleton(Modifier.fillMaxWidth().height(Tokens.scrollShort))
        Skeleton(Modifier.fillMaxWidth(0.6f).height(Tokens.sp8))
    }
}

@PreviewLightDark
@Composable
private fun SkeletonPreview() = Framed { SkeletonSample() }

@Composable
internal fun SkeletonRowsSample() {
    SkeletonRows(count = 3, leading = true)
}

@PreviewLightDark
@Composable
private fun SkeletonRowsPreview() = Framed { SkeletonRowsSample() }
