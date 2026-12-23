package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import io.github.anshuman13.tilework.TileworkTheme
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.palette

/** The theme and page around a preview. */
@Composable
internal fun Framed(content: @Composable () -> Unit) {
    TileworkTheme { Box(Modifier.background(palette.bg).padding(vertical = Tokens.sp8)) { content() } }
}
