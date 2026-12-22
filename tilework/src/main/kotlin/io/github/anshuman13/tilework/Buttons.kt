package io.github.anshuman13.tilework

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.Text
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp

private const val DISABLED_ALPHA = 0.38f

// Line icons are drawn on a 24 unit grid with most ink inside 3 to 21. Drawing the middle 22 units across the box gives
// them the same visible size as a codicon glyph of the same box size.
private const val ICON_VIEW = 22f
private const val ICON_INSET = 1f

/** How strong a button looks; one [Filled] on a screen, [Danger] for an action that deletes. */
public enum class ButtonVariant { Filled, Tinted, Gray, Plain, Danger }

/** How large a button is; [Lg] for the one action at the bottom of a page. */
public enum class ButtonSize { Sm, Md, Lg }

/** An action with its name on it; use [IconBtn] when only an icon fits. */
@Composable
public fun Button(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    variant: ButtonVariant = ButtonVariant.Gray,
    size: ButtonSize = ButtonSize.Md,
    icon: String? = null,
    enabled: Boolean = true,
    fill: Boolean = false,
) {
    val c = av
    val (bg, fg) = when (variant) {
        ButtonVariant.Filled -> c.primary to c.onPrimary
        ButtonVariant.Tinted -> c.accentSoft to c.onSecondaryContainer
        ButtonVariant.Gray -> c.sunken to c.accentText
        ButtonVariant.Plain -> Color.Transparent to c.accentText
        ButtonVariant.Danger -> c.errContainer to c.onErrContainer
    }
    val (h, pad, style) = when (size) {
        ButtonSize.Sm -> Triple(Tokens.controlSm, Tokens.sp6, Type.callout)
        ButtonSize.Md -> Triple(Tokens.buttonMd, Tokens.sp8, Type.body.copy(fontWeight = FontWeight.Medium))
        ButtonSize.Lg -> Triple(Tokens.buttonLg, Tokens.sp12, Type.body.copy(fontWeight = FontWeight.SemiBold))
    }
    val gap = when (size) { ButtonSize.Sm -> Tokens.sp2
        ButtonSize.Md -> Tokens.sp4
        ButtonSize.Lg -> Tokens.sp4 }
    val shape = if (size == ButtonSize.Lg) RoundedCornerShape(Tokens.radiusLg) else RoundedCornerShape(Tokens.radius)
    Row(
        modifier.minimumInteractiveComponentSize().then(
            if (fill) Modifier.fillMaxWidth() else Modifier
        ).height(h).alpha(if (enabled) 1f else DISABLED_ALPHA).clip(shape).background(bg)
            .clickable(enabled = enabled, onClick = onClick).padding(horizontal = pad),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(gap, Alignment.CenterHorizontally),
    ) {
        if (icon != null) AvIcon(icon, null, Tokens.iconSm, tint = fg)
        Text(text, style = style, color = fg, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

// Drawn at a fixed size that ignores the font scale.
/** An icon by its codicon name; give [desc] only when no text beside it says the same. */
@Composable
public fun AvIcon(
    name: String,
    desc: String? = null,
    size: Dp = Tokens.icon,
    modifier: Modifier = Modifier,
    tint: Color = LocalContentColor.current
) {
    Codicons.lines[name]?.let { (d, fill) -> return LineIcon(d, fill, desc, size, modifier, tint) }
    val code = Codicons.codepoints[name] ?: return
    val px = with(LocalDensity.current) { size.toSp() }
    Box(
        modifier.size(
            size
        ).then(
            if (desc != null) Modifier.semantics { contentDescription = desc } else Modifier.clearAndSetSemantics {}
        ),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            String(Character.toChars(code)),
            style = TextStyle(fontFamily = CodiconFont, fontSize = px, lineHeight = px, color = tint),
            maxLines = 1,
            softWrap = false
        )
    }
}

private val CodiconFont = FontFamily(Font(R.font.tilework_codicon))

// A thin outline glyph: path data in a 24 x 24 box, stroked with Tokens.stroke.
@Composable
private fun LineIcon(d: String, fill: Boolean, desc: String?, size: Dp, modifier: Modifier, tint: Color) {
    val path = remember(d) { PathParser().parsePathString(d).toPath() }
    val stroke = with(LocalDensity.current) { Tokens.stroke.toPx() }
    Canvas(
        modifier.size(
            size
        ).then(if (desc != null) Modifier.semantics { contentDescription = desc } else Modifier.clearAndSetSemantics {})
    ) {
        val k = this.size.minDimension / ICON_VIEW
        scale(k, pivot = Offset.Zero) {
            translate(-ICON_INSET, -ICON_INSET) {
                if (fill) {
                    drawPath(path, tint)
                } else {
                    drawPath(
                        path,
                        tint,
                        style = Stroke(width = stroke / k, cap = StrokeCap.Round, join = StrokeJoin.Round)
                    )
                }
            }
        }
    }
}

/** An action shown as an icon; [label] is what TalkBack reads. */
@Composable
public fun IconBtn(
    icon: String,
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    on: Boolean = false,
    enabled: Boolean = true,
    tint: Color? = null,
    iconSize: Dp = Tokens.iconLg
) {
    Box(
        modifier.then(rowEndShift()).size(
            Tokens.touch
        ).clickable(
            interactionSource = remember { MutableInteractionSource() },
            indication = ripple(bounded = false, radius = Tokens.controlMd / 2),
            enabled = enabled,
            onClickLabel = label,
            onClick = onClick
        ).alpha(if (enabled) 1f else DISABLED_ALPHA),
        contentAlignment = Alignment.Center,
    ) { AvIcon(icon, label, iconSize, tint = tint ?: if (on) av.accentText else av.fgMuted) }
}
