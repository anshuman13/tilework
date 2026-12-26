package io.github.anshuman13.tilework

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp

private const val TITLE_WIDTH = 0.6f
private const val META_WIDTH = 0.4f

private fun Status.icon() = when (this) {
    Status.Ok -> "pass"
    Status.Warn -> "warning"
    Status.Err -> "error"
    Status.Neutral, Status.Run, Status.Info -> "info"
}

/**
 * A message that stays in the page until its cause is gone, such as being offline; for news that passes use a toast.
 * With [onDismiss] it gets a close button.
 *
 * @param text What is going on, and what to do about it.
 * @param title A short line above the text.
 * @param status What it reports, which sets the icon and the colours.
 * @param action The text of its button; null for none.
 * @param onAction Runs after a tap on that button.
 * @param onDismiss Adds a close button, and runs after a tap on it.
 * @sample io.github.anshuman13.tilework.samples.BannerSample
 */
@Composable
public fun Banner(
    text: String,
    modifier: Modifier = Modifier,
    title: String? = null,
    status: Status = Status.Info,
    action: String? = null,
    onAction: () -> Unit = {},
    onDismiss: (() -> Unit)? = null,
) {
    val ink = status.onContainer()
    val shape = RoundedCornerShape(Tokens.radius)
    // The icon and the cross stand beside the first line.
    val line = with(LocalDensity.current) { Type.subheadline.lineHeight.toDp() }
    val band = maxOf(Tokens.touch, line + Tokens.sp6 * 2)
    Row(
        modifier.fillMaxWidth().clip(shape).background(status.container())
            .padding(start = Tokens.sp6, end = if (onDismiss == null) Tokens.sp6 else Tokens.gapXs),
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
    ) {
        Box(Modifier.height(band), contentAlignment = Alignment.Center) {
            TileworkIcon(status.icon(), null, Tokens.icon, tint = ink)
        }
        Column(
            Modifier.weight(1f).heightIn(min = Tokens.touch).padding(top = Tokens.sp6),
            verticalArrangement = Arrangement.Center
        ) {
            Column(
                Modifier.padding(bottom = if (action == null) Tokens.sp6 else Tokens.sp1)
                    .semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite }
            ) {
                if (title != null) Text(title, style = Type.callout, color = ink, fontWeight = FontWeight.SemiBold)
                Text(text, style = Type.subheadline, color = ink)
            }
            if (action != null) {
                Text(
                    action,
                    Modifier.clip(shape).clickable(role = Role.Button, onClick = onAction)
                        .heightIn(min = Tokens.touch).wrapContentHeight(),
                    style = Type.callout,
                    color = ink,
                    textDecoration = TextDecoration.Underline
                )
            }
        }
        if (onDismiss != null) {
            Box(Modifier.height(band), contentAlignment = Alignment.Center) {
                IconBtn("close", LocalStrings.current.dismiss, onDismiss, tint = ink)
            }
        }
    }
}

/**
 * What a list or page shows when it could not load; [detail] says why, and [onRetry] adds a button.
 *
 * @param title What failed, such as "The notes did not load".
 * @param detail Why, when it helps.
 * @param small Fits it in a list; false fills a page.
 * @param raw The message of the system, which shows after a tap on "Show details" and can be selected.
 * @param action The text of the button, when the way on is another one than "Try again".
 * @param onRetry Adds a button to try again.
 * @sample io.github.anshuman13.tilework.samples.ErrorStateSample
 */
@Composable
public fun ErrorState(
    title: String,
    modifier: Modifier = Modifier,
    detail: String? = null,
    small: Boolean = true,
    raw: String? = null,
    action: String = LocalStrings.current.tryAgain,
    onRetry: (() -> Unit)? = null
): Unit = EmptyState(
    title,
    modifier.semantics { liveRegion = LiveRegionMode.Polite },
    hint = detail,
    icon = "error",
    small = small,
    action = if (onRetry == null && raw.isNullOrBlank()) {
        null
    } else {
        {
            if (onRetry != null) Button(action, onRetry)
            if (!raw.isNullOrBlank()) RawError(raw)
        }
    }
)

@Composable
private fun RawError(text: String) {
    var open by remember(text) { mutableStateOf(false) }
    val s = LocalStrings.current
    MoreRow(if (open) s.hideDetails else s.showDetails, { open = !open }, start = 0.dp, wide = false)
    if (open) SelectionContainer { Text(text, role = TextRole.Meta) }
}

/**
 * A grey block in the place of something that loads; give it the size of what comes. TalkBack skips it.
 *
 * @sample io.github.anshuman13.tilework.samples.SkeletonSample
 */
@Composable
public fun Skeleton(modifier: Modifier = Modifier): Unit = Box(
    modifier.clearAndSetSemantics {}.heightIn(min = Tokens.sp6).clip(RoundedCornerShape(Tokens.radiusSm))
        .background(palette.hover)
)

/**
 * Grey rows in the place of a list that loads; [leading] adds the round shape of an icon or an [Avatar].
 *
 * @param count How many rows to show.
 * @param leading Adds a round shape before each row.
 * @sample io.github.anshuman13.tilework.samples.SkeletonRowsSample
 */
@Composable
public fun SkeletonRows(count: Int, modifier: Modifier = Modifier, leading: Boolean = false) {
    val loading = LocalStrings.current.loading
    Column(modifier.fillMaxWidth().clearAndSetSemantics { contentDescription = loading }) {
        repeat(count) {
            Row(
                Modifier.fillMaxWidth().heightIn(min = Tokens.rowTwo).padding(horizontal = Tokens.listPad),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(Tokens.sp8)
            ) {
                if (leading) Skeleton(Modifier.size(Tokens.controlMd).clip(CircleShape))
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
                    Skeleton(Modifier.fillMaxWidth(TITLE_WIDTH))
                    Skeleton(Modifier.fillMaxWidth(META_WIDTH))
                }
            }
        }
    }
}
