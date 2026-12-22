package io.github.anshuman13.tilework

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight

/** What a badge says; [Quiet] for a count that needs no attention. */
public enum class BadgeTone { Default, Quiet, Waiting, Done, Failed, New, Running }

/** A small pill with a count or a status word. */
@Composable
public fun Badge(text: String, tone: BadgeTone = BadgeTone.Default, modifier: Modifier = Modifier) {
    val c = av
    val (bg, fg) = when (tone) {
        BadgeTone.Default -> c.sunken to c.fg
        BadgeTone.Quiet -> c.sunken to c.fgMuted
        BadgeTone.Waiting -> c.warnContainer to c.onWarnContainer
        BadgeTone.Done -> c.okContainer to c.onOkContainer
        BadgeTone.Failed -> c.errContainer to c.onErrContainer
        BadgeTone.New -> c.infoContainer to c.onInfoContainer
        BadgeTone.Running -> c.infoContainer to c.onInfoContainer
    }
    Box(
        modifier.defaultMinSize(
            minWidth = Tokens.size2xs,
            minHeight = Tokens.size2xs
        ).clip(RoundedCornerShape(Tokens.radiusPill)).background(bg).padding(horizontal = Tokens.sp2),
        contentAlignment = Alignment.Center
    ) {
        Text(
            text,
            style = Type.label.copy(fontWeight = FontWeight.SemiBold, lineHeight = Tokens.lineXs),
            color = fg,
            maxLines = 1
        )
    }
}
