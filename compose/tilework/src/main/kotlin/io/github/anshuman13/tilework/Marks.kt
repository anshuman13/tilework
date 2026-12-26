package io.github.anshuman13.tilework

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.material3.VerticalDivider as M3VerticalDivider

private const val DISABLED_ALPHA = 0.5f
private const val INITIALS = 2

/** How large an [Avatar] is; [Sm] fits in a line of text, [Lg] is for the top of a page. */
public enum class AvatarSize(internal val box: Dp, internal val text: TextStyle) {
    Sm(Tokens.sp12, Type.label), Md(Tokens.controlMd, Type.callout), Lg(Tokens.buttonLg, Type.headline)
}

// The first letter of the first and of the last word. Letters outside the basic plane take two chars.
internal fun initials(name: String): String {
    val words = name.trim().split(Regex("\\s+")).filter { it.isNotEmpty() }
    return listOfNotNull(words.firstOrNull(), words.drop(1).lastOrNull()).take(INITIALS)
        .joinToString("") { String(Character.toChars(it.codePointAt(0))) }.uppercase()
}

// The letters keep the size of the circle, whatever the font scale.
@Composable
private fun AvatarText(text: String, size: AvatarSize) {
    val scale = LocalDensity.current.fontScale.coerceAtLeast(1f)
    Text(
        text,
        style = size.text.copy(fontSize = size.text.fontSize / scale, lineHeight = size.text.lineHeight / scale)
            .asValue(),
        color = palette.fgMuted,
        maxLines = 1,
        softWrap = false
    )
}

/**
 * A person or a group as a round picture, or as initials when there is no [image]; TalkBack reads [name].
 *
 * @param name The person or group. TalkBack reads it, and the initials come from it.
 * @param image The picture; null shows the initials.
 * @param size How large it is.
 * @sample io.github.anshuman13.tilework.samples.AvatarSample
 */
@Composable
public fun Avatar(
    name: String,
    modifier: Modifier = Modifier,
    image: Painter? = null,
    size: AvatarSize = AvatarSize.Md
) {
    Box(
        modifier.size(size.box).clip(CircleShape).background(palette.hover)
            .clearAndSetSemantics { contentDescription = name },
        contentAlignment = Alignment.Center
    ) {
        if (image == null) {
            AvatarText(initials(name), size)
        } else {
            Image(image, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
        }
    }
}

/**
 * Overlapping avatars of a few people; beyond [max] the last circle counts the rest.
 *
 * @param names The people, in the order they show.
 * @param max The most circles, with the one that counts the rest.
 * @param size How large each circle is.
 * @param image The picture for a name; null shows the initials.
 * @sample io.github.anshuman13.tilework.samples.AvatarGroupSample
 */
@Composable
public fun AvatarGroup(
    names: List<String>,
    modifier: Modifier = Modifier,
    max: Int = 4,
    size: AvatarSize = AvatarSize.Md,
    image: @Composable (String) -> Painter? = { null }
) {
    val shown = if (names.size > max) names.take(max - 1) else names
    Row(
        modifier.clearAndSetSemantics { contentDescription = names.joinToString() },
        horizontalArrangement = Arrangement.spacedBy(-Tokens.sp4)
    ) {
        val ring = Modifier.clip(CircleShape).background(palette.bg).padding(Tokens.gapXs)
        shown.forEach { Avatar(it, ring, image(it), size) }
        if (names.size > shown.size) {
            Box(ring.size(size.box).clip(CircleShape).background(palette.hover), contentAlignment = Alignment.Center) {
                AvatarText("+${names.size - shown.size}", size)
            }
        }
    }
}

/**
 * A [Panel] that opens or picks something as a whole; do not put other buttons in it.
 *
 * @param selected Shows it as chosen.
 * @sample io.github.anshuman13.tilework.samples.CardSample
 */
@Composable
public fun Card(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    selected: Boolean = false,
    enabled: Boolean = true,
    content: @Composable ColumnScope.() -> Unit
) {
    Surface(
        onClick,
        modifier.fillMaxWidth().alpha(if (enabled) 1f else DISABLED_ALPHA).semantics {
            role = Role.Button
            this.selected = selected
        },
        enabled = enabled,
        shape = RoundedCornerShape(Tokens.radiusLg),
        color = if (selected) palette.selected else palette.groupCard,
        contentColor = palette.fg,
        border = BorderStroke(Tokens.hairline, if (selected) palette.borderStrong else palette.border)
    ) {
        Column(
            Modifier.padding(Tokens.sp8),
            verticalArrangement = Arrangement.spacedBy(Tokens.sp6),
            content = content
        )
    }
}

private const val COVER_RATIO = 1.6f

/**
 * A card with a picture on top and a name under it, for things people know by how they look, such as trips or drawings.
 * Put several in a [CardGrid].
 *
 * @param title The name. It wraps.
 * @param meta A muted line under it.
 * @param selected Shows it as chosen.
 * @param menu The items behind a [MoreButton] beside the name.
 * @param onLongClick Runs on a long press, such as to open a menu of your own.
 * @param cover The picture, drawn 16 to 10 over the full width.
 * @sample io.github.anshuman13.tilework.samples.CoverCardSample
 */
@Composable
public fun CoverCard(
    title: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    meta: String? = null,
    selected: Boolean = false,
    menu: (@Composable ColumnScope.(dismiss: () -> Unit) -> Unit)? = null,
    onLongClick: (() -> Unit)? = null,
    cover: @Composable BoxScope.() -> Unit
) {
    val shape = RoundedCornerShape(Tokens.radiusLg)
    Column(
        modifier.fillMaxWidth().clip(shape).background(if (selected) palette.selected else palette.groupCard)
            .border(Tokens.hairline, if (selected) palette.borderStrong else palette.border, shape)
            .combinedClickable(role = Role.Button, onLongClick = onLongClick, onClick = onClick)
            .semantics { this.selected = selected }
    ) {
        Box(Modifier.fillMaxWidth().aspectRatio(COVER_RATIO).background(palette.fill), content = cover)
        Divider()
        Row(verticalAlignment = Alignment.CenterVertically) {
            CoverText(title, meta.orEmpty(), selected, Modifier.weight(1f))
            if (menu != null) MoreButton(content = menu)
        }
    }
}

@Composable
private fun CoverText(title: String, meta: String, selected: Boolean, modifier: Modifier = Modifier) =
    Column(modifier.padding(Tokens.sp6), verticalArrangement = Arrangement.spacedBy(Tokens.gapXs)) {
        Text(title, style = Type.body, color = palette.fg)
        val ink = if (selected) palette.fgMutedSelected else palette.metaFg
        if (meta.isNotEmpty()) Text(meta, style = Type.meta, color = ink)
    }

// As many cards of at least [Tokens.cardW] as fit side by side, and one on a phone held upright.
internal fun cardColumns(width: Dp): Int =
    if (width <= Tokens.phoneW) 1 else ((width + Tokens.sp6) / (Tokens.cardW + Tokens.sp6)).toInt().coerceAtLeast(1)

/**
 * Cards in even columns: one on a phone, and as many as fit on a wider screen.
 *
 * @param items What the cards are about.
 * @param card Draws one card, such as a [CoverCard].
 * @sample io.github.anshuman13.tilework.samples.CardGridSample
 */
@Composable
public fun <T> CardGrid(items: List<T>, modifier: Modifier = Modifier, card: @Composable (T) -> Unit) {
    BoxWithConstraints(modifier.fillMaxWidth()) {
        val columns = cardColumns(maxWidth)
        Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp6)) {
            items.chunked(columns).forEach { row ->
                Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp6)) {
                    row.forEach { Box(Modifier.weight(1f)) { card(it) } }
                    repeat(columns - row.size) { Spacer(Modifier.weight(1f)) }
                }
            }
        }
    }
}

/**
 * A line between two things side by side; the row around it needs a height, such as `IntrinsicSize.Min`.
 *
 * @param color The colour of the line.
 * @sample io.github.anshuman13.tilework.samples.VerticalDividerSample
 */
@Composable
public fun VerticalDivider(
    modifier: Modifier = Modifier,
    color: Color = palette.border
): Unit = M3VerticalDivider(modifier, Tokens.hairline, color)

/** One part of a [PartBar]. */
public class BarPart(
    /** The colour of the part. */
    public val color: Color,
    /** Its size, compared with the other parts. */
    public val share: Float
)

// A small part still shows as a sliver.
private const val LEAST_PART = 0.005f

/**
 * The parts of a whole side by side in one thin bar, without words. TalkBack skips it, so name the parts in the rows
 * under it; [ShareBar] brings its own names.
 *
 * @param parts The parts, the largest first.
 * @sample io.github.anshuman13.tilework.samples.PartBarSample
 */
@Composable
public fun PartBar(parts: List<BarPart>, modifier: Modifier = Modifier): Unit = Row(
    modifier.fillMaxWidth().height(Tokens.sp4).clip(RoundedCornerShape(Tokens.radiusPill)),
    horizontalArrangement = Arrangement.spacedBy(Tokens.gapXs)
) {
    parts.forEach { p ->
        Box(Modifier.weight(p.share.coerceAtLeast(LEAST_PART)).fillMaxHeight().background(p.color))
    }
}
