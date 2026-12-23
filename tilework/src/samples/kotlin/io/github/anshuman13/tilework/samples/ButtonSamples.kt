package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonRow
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.Chip
import io.github.anshuman13.tilework.ChipRow
import io.github.anshuman13.tilework.ExtendedFab
import io.github.anshuman13.tilework.Fab
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.palette

@Composable
internal fun ButtonSample() {
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        Button("Save", onClick = {}, variant = ButtonVariant.Filled)
        Button("Share", onClick = {}, icon = "share")
        Button("Delete list", onClick = {}, variant = ButtonVariant.Danger)
    }
}

@PreviewLightDark
@Composable
private fun ButtonPreview() = Framed { ButtonSample() }

@Composable
internal fun TileworkIconSample() {
    TileworkIcon("star-full", desc = "Favourite", tint = palette.accent)
}

@PreviewLightDark
@Composable
private fun TileworkIconPreview() = Framed { TileworkIconSample() }

@Composable
internal fun IconBtnSample() {
    var pinned by remember { mutableStateOf(true) }
    IconBtn("pin", label = "Pin", onClick = { pinned = !pinned }, on = pinned)
}

@PreviewLightDark
@Composable
private fun IconBtnPreview() = Framed { IconBtnSample() }

@Composable
internal fun ChipRowSample() {
    var chosen by remember { mutableStateOf("Garden") }
    ChipRow {
        listOf("Home", "Garden", "Trips").forEach { name ->
            Chip(name, onClick = { chosen = name }, on = name == chosen)
        }
    }
}

@PreviewLightDark
@Composable
private fun ChipRowPreview() = Framed { ChipRowSample() }

@Composable
internal fun FabSample() {
    Fab("add", label = "New note", onClick = {})
}

@PreviewLightDark
@Composable
private fun FabPreview() = Framed { FabSample() }

@Composable
internal fun ExtendedFabSample() {
    ExtendedFab("New note", onClick = {}, icon = "add")
}

@PreviewLightDark
@Composable
private fun ExtendedFabPreview() = Framed { ExtendedFabSample() }

@Composable
internal fun ButtonRowSample() {
    ButtonRow {
        Button("Not now", onClick = {}, Modifier.weight(1f))
        Button("Save", onClick = {}, Modifier.weight(1f), variant = ButtonVariant.Filled)
    }
}

@PreviewLightDark
@Composable
private fun ButtonRowPreview() = Framed { ButtonRowSample() }
