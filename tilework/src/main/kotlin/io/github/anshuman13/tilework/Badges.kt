package io.github.anshuman13.tilework

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.preferredFrameRate
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight

private const val PULSE_MIN_ALPHA = 0.6f

/** What a [Tag] reports, which sets its colours. */
public enum class Status { Neutral, Ok, Warn, Err, Run, Info }

/** The colour of a status for an icon or text on the page. */
@Composable
public fun Status.color(): Color = when (this) {
    Status.Neutral -> palette.fgMuted
    Status.Ok -> palette.ok
    Status.Warn -> palette.warn
    Status.Err -> palette.err
    Status.Run -> palette.hueSky
    Status.Info -> palette.info
}

/** The fill of a status; put [onContainer] text on it. */
@Composable
public fun Status.container(): Color = when (this) {
    Status.Neutral -> palette.sunken
    Status.Ok -> palette.okContainer
    Status.Warn -> palette.warnContainer
    Status.Err -> palette.errContainer
    Status.Run -> palette.infoContainer
    Status.Info -> palette.infoContainer
}

/** The text colour on [container]. */
@Composable
public fun Status.onContainer(): Color = when (this) {
    Status.Neutral -> palette.fg
    Status.Ok -> palette.onOkContainer
    Status.Warn -> palette.onWarnContainer
    Status.Err -> palette.onErrContainer
    Status.Run -> palette.onInfoContainer
    Status.Info -> palette.onInfoContainer
}

/**
 * A word on a coloured fill that says what something is; it cannot be tapped, use [Chip] for that.
 *
 * @param status What it reports, which sets the colours.
 * @sample io.github.anshuman13.tilework.samples.TagSample
 */
@Composable
public fun Tag(text: String, status: Status = Status.Neutral, modifier: Modifier = Modifier) {
    Text(
        text,
        modifier.clip(
            RoundedCornerShape(Tokens.radiusSm)
        ).background(status.container()).padding(horizontal = Tokens.sp4, vertical = Tokens.sp1),
        style = Type.footnote.copy(lineHeight = Tokens.lineSm),
        color = status.onContainer(),
        maxLines = 1,
    )
}

/** What a badge says; [Quiet] for a count that needs no attention. */
public enum class BadgeTone { Default, Quiet, Waiting, Done, Failed, New, Running }

// The same 48dp box as an IconBtn, so it lines up with the menus of the rows around it.
/**
 * The arrow at the end of a row that opens a page, with an optional [count] or value before it.
 *
 * @param count A number or value before the arrow.
 * @sample io.github.anshuman13.tilework.samples.ChevronSample
 */
@Composable
public fun Chevron(modifier: Modifier = Modifier, count: String? = null) {
    if (count != null) Text(count, Modifier.atMost(VALUE_SHARE), style = Type.body.asValue(), color = palette.fgMuted)
    val place = if (count == null) {
        Modifier.width(Tokens.touch)
    } else {
        Modifier.padding(end = (Tokens.touch - Tokens.iconSm) / 2)
    }
    Box(modifier.then(rowEndShift()).then(place), contentAlignment = Alignment.Center) {
        TileworkIcon("chevron-right", null, Tokens.iconSm, Modifier.turned(), tint = palette.fgMuted)
    }
}

/**
 * A small pill with a count or a status word.
 *
 * @param text A count or one short word.
 * @param tone What it says, which sets the colours.
 * @sample io.github.anshuman13.tilework.samples.BadgeSample
 */
@Composable
public fun Badge(text: String, tone: BadgeTone = BadgeTone.Default, modifier: Modifier = Modifier) {
    val c = palette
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
            style = Type.label.copy(fontWeight = FontWeight.SemiBold, lineHeight = Tokens.lineXs).asValue(),
            color = fg,
            maxLines = 1
        )
    }
}

/** What a [StatusDot] shows; [Idle] is an empty ring. */
public enum class DotState { Faint, Ok, Bad, Warn, Busy, Running, Unread, Idle }

/** The word TalkBack reads for a dot, from [Strings]; null when the dot says nothing. */
@Composable
public fun dotWord(state: DotState): String? = when (state) {
    DotState.Faint -> LocalStrings.current.notStarted
    DotState.Ok -> LocalStrings.current.done
    DotState.Bad -> LocalStrings.current.failed
    DotState.Warn -> LocalStrings.current.needsAttention
    DotState.Busy -> LocalStrings.current.pending
    DotState.Running -> LocalStrings.current.running
    DotState.Unread -> LocalStrings.current.unread
    DotState.Idle -> null
}

/**
 * A dot for the state of a row where a word would be too much; running and busy dim every other second.
 *
 * @param state What it shows, which sets the colour.
 * @param desc What TalkBack reads; null when text beside it says the same.
 * @sample io.github.anshuman13.tilework.samples.StatusDotSample
 */
@Composable
public fun StatusDot(state: DotState, modifier: Modifier = Modifier, desc: String? = dotWord(state)) {
    val c = palette
    val color = when (state) {
        DotState.Faint -> c.fgFaint
        DotState.Ok -> c.ok
        DotState.Bad -> c.err
        DotState.Warn -> c.warn
        DotState.Busy, DotState.Running -> c.hueSky
        DotState.Unread -> c.info
        DotState.Idle -> Color.Transparent
    }
    val beat = rememberBeat(state == DotState.Busy || state == DotState.Running)
    val ring = if (state == DotState.Idle) c.fgFaint else null
    val named = if (desc != null) Modifier.semantics { contentDescription = desc } else Modifier
    Box(
        modifier.then(
            named
        ).size(
            Tokens.dot
        ).graphicsLayer { alpha = if (beat() % 2 == 0) 1f else PULSE_MIN_ALPHA }.clip(
            CircleShape
        ).background(color).then(if (ring != null) Modifier.border(Tokens.stroke, ring, CircleShape) else Modifier)
    )
}

/** Where the work behind a row stands, for [StateIcon]; [Needs] waits for the user. */
public enum class RowState { Needs, Failed, Running, Done }

/** The word for a state, from [Strings]. */
@Composable
public fun RowState.label(): String = when (this) {
    RowState.Needs -> LocalStrings.current.needsYou
    RowState.Failed -> LocalStrings.current.failed
    RowState.Running -> LocalStrings.current.running
    RowState.Done -> LocalStrings.current.done
}

/**
 * The mark of a [RowState] at the start or end of a row; null keeps its place empty, so the rows stay in line.
 *
 * @param state Where the work stands; null keeps the place empty.
 * @sample io.github.anshuman13.tilework.samples.StateIconSample
 */
@Composable
public fun StateIcon(state: RowState?, modifier: Modifier = Modifier) {
    val label = state?.label()
    val named = if (label != null) Modifier.semantics { contentDescription = label } else Modifier
    Box(modifier.then(named).size(Tokens.stateIcon), contentAlignment = Alignment.Center) {
        when (state) {
            RowState.Running -> WorkArc()
            RowState.Needs -> TileworkIcon("question", null, Tokens.stateIcon, tint = palette.accent)
            RowState.Done -> TileworkIcon("check", null, Tokens.stateIcon, tint = palette.ok)
            RowState.Failed -> TileworkIcon("error", null, Tokens.stateIcon, tint = palette.err)
            null -> Unit
        }
    }
}

/**
 * Work that goes on for an unknown time: an open ring that turns. Only its layer moves, at a low frame
 * rate where the screen has one.
 *
 * @param color The colour of the ring.
 * @sample io.github.anshuman13.tilework.samples.WorkArcSample
 */
@Composable
public fun WorkArc(modifier: Modifier = Modifier, color: Color = palette.hueSky) {
    val turn = if (motionOff()) {
        Modifier
    } else {
        val angle = rememberInfiniteTransition(label = "work").animateFloat(
            0f,
            FULL_TURN,
            infiniteRepeatable(tween(ARC_TURN_MS, easing = LinearEasing)),
            label = "turn"
        )
        Modifier.preferredFrameRate(ARC_FRAME_RATE).graphicsLayer { rotationZ = angle.value }
    }
    Canvas(modifier.size(Tokens.arc).then(turn)) {
        val w = Tokens.stroke.toPx()
        drawArc(
            color,
            ARC_START,
            ARC_SWEEP,
            false,
            topLeft = Offset(w / 2, w / 2),
            size = Size(size.width - w, size.height - w),
            style = Stroke(w)
        )
    }
}

private const val FULL_TURN = 360f
private const val ARC_START = 0f
private const val ARC_SWEEP = 270f
private const val ARC_TURN_MS = 1_200
private const val ARC_FRAME_RATE = 30f

/**
 * One share, 0 to 100, as a small ring with the number inside; say what it measures with a content description.
 *
 * @param pct The share, 0 to 100.
 * @param color The colour of the filled part.
 * @sample io.github.anshuman13.tilework.samples.PercentRingSample
 */
@Composable
public fun PercentRing(pct: Int, color: Color, modifier: Modifier = Modifier) {
    val track = palette.border
    Box(modifier.size(Tokens.controlSm), contentAlignment = Alignment.Center) {
        Canvas(Modifier.matchParentSize()) {
            val w = Tokens.strokeBold.toPx()
            val box = Size(size.width - w, size.height - w)
            val at = Offset(w / 2, w / 2)
            drawArc(track, RING_TOP, FULL_TURN, false, at, box, style = Stroke(w))
            drawArc(color, RING_TOP, FULL_TURN * pct / FULL_PCT, false, at, box, style = Stroke(w))
        }
        OneSize("$pct", palette.fgMuted, Modifier.clearAndSetSemantics {})
    }
}

private const val RING_TOP = -90f
private const val FULL_PCT = 100
