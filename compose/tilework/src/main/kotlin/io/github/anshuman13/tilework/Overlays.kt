package io.github.anshuman13.tilework

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.PlainTooltip
import androidx.compose.material3.Surface
import androidx.compose.material3.TooltipAnchorPosition
import androidx.compose.material3.TooltipBox
import androidx.compose.material3.TooltipDefaults
import androidx.compose.material3.rememberTooltipState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.DialogWindowProvider
import androidx.core.view.WindowCompat
import androidx.compose.ui.window.Dialog as WindowDialog

/**
 * A few words that a long press on [content] shows, such as the name of an [IconBtn].
 *
 * @param content The element that is held, such as an [IconBtn].
 * @sample io.github.anshuman13.tilework.samples.TooltipSample
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
public fun Tooltip(text: String, modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    TooltipBox(
        positionProvider = TooltipDefaults.rememberTooltipPositionProvider(TooltipAnchorPosition.Above),
        tooltip = {
            PlainTooltip(
                shape = RoundedCornerShape(Tokens.radiusSm),
                containerColor = palette.inverseSurface,
                contentColor = palette.inverseOnSurface
            ) { SlotText(text) }
        },
        state = rememberTooltipState(),
        modifier = modifier,
        content = content
    )
}

/**
 * A small card at the element it opens from, for a few lines or controls; put both in one `Box`. For a list of actions
 * use [Menu], for more than fits in the card a [Sheet].
 *
 * @param expanded Whether it is open.
 * @sample io.github.anshuman13.tilework.samples.PopoverSample
 */
@Composable
public fun Popover(
    expanded: Boolean,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit
): Unit = Menu(expanded, onDismiss) {
    Column(
        modifier.widthIn(max = Tokens.emptyHint).padding(horizontal = Tokens.sp8, vertical = Tokens.sp4),
        verticalArrangement = Arrangement.spacedBy(Tokens.sp4),
        content = content
    )
}

/**
 * A [Fab] with its action in words, for a page where the icon alone is not clear.
 *
 * @param text The action, such as "New note".
 * @param icon The name of an icon before the text.
 * @sample io.github.anshuman13.tilework.samples.ExtendedFabSample
 */
@Composable
public fun ExtendedFab(text: String, onClick: () -> Unit, modifier: Modifier = Modifier, icon: String? = null) {
    Surface(
        onClick,
        modifier.semantics { role = Role.Button },
        shape = RoundedCornerShape(Tokens.radiusPill),
        color = palette.primary,
        contentColor = palette.onPrimary,
        shadowElevation = Tokens.shadowMd
    ) {
        Row(
            Modifier.heightIn(min = Tokens.fab).padding(horizontal = Tokens.sp10, vertical = Tokens.sp4),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
        ) {
            if (icon != null) TileworkIcon(icon, null, Tokens.iconMd)
            Text(text, style = Type.callout, color = palette.onPrimary)
        }
    }
}

private const val MIDDLE = 0.5f

/**
 * A page over everything, also over a sheet that is open, for a question that takes the whole screen or for a picture.
 *
 * @param onDismiss Runs for Back; take it off the page here.
 * @param content The page. Start it with a [CloseHeader].
 * @sample io.github.anshuman13.tilework.samples.FullPageSample
 */
@Composable
public fun FullPage(
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit
): Unit = WindowDialog(onDismiss, WHOLE_SCREEN) {
    BarIcons()
    Column(modifier.fillMaxSize().background(palette.bg).safeDrawingPadding(), content = content)
}

private val WHOLE_SCREEN = DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false)

// The dialog is a window by itself, so the icons of the system bars have to follow the theme here too.
@Composable
private fun BarIcons() {
    val view = LocalView.current
    val window = (view.parent as? DialogWindowProvider)?.window ?: return
    val light = palette.bg.luminance() >= MIDDLE
    SideEffect {
        WindowCompat.getInsetsController(window, view).run {
            isAppearanceLightStatusBars = light
            isAppearanceLightNavigationBars = light
        }
    }
}
