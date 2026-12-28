package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonRow
import io.github.anshuman13.tilework.ButtonSize
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.ButtonsAcross
import io.github.anshuman13.tilework.Chip
import io.github.anshuman13.tilework.ChipRow
import io.github.anshuman13.tilework.ChipTone
import io.github.anshuman13.tilework.ExtendedFab
import io.github.anshuman13.tilework.Fab
import io.github.anshuman13.tilework.FileIcon
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.Panel
import io.github.anshuman13.tilework.Rest
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.palette

@Composable
internal fun ButtonSample() {
    Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        Button("Save", onClick = {}, variant = ButtonVariant.Filled)
        Button("Share", onClick = {})
        Button("Delete", onClick = {}, variant = ButtonVariant.Danger)
    }
}

@PreviewLightDark
@Composable
private fun ButtonPreview() = Framed { ButtonSample() }

@Composable
internal fun TileworkIconSample() {
    Row(
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
        verticalAlignment = Alignment.CenterVertically
    ) {
        TileworkIcon("calendar")
        Text("Saturday 14 March")
        TileworkIcon("star-full", desc = "Favourite", tint = palette.accent)
    }
}

@PreviewLightDark
@Composable
private fun TileworkIconPreview() = Framed { TileworkIconSample() }

@Composable
internal fun FileIconSample() {
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        listOf("docs/", "Garden.kt", "photo.png", "notes.md").forEach { name ->
            Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
                FileIcon(name.removeSuffix("/"), folder = name.endsWith("/"))
                Text(name.removeSuffix("/"))
            }
        }
    }
}

@PreviewLightDark
@Composable
private fun FileIconPreview() = Framed { FileIconSample() }

@Composable
internal fun IconBtnSample() {
    var liked by remember { mutableStateOf(true) }
    val star = if (liked) "star-full" else "star-empty"
    Row {
        IconBtn("edit", label = "Edit", onClick = {})
        IconBtn(star, label = "Favourite", onClick = { liked = !liked }, on = liked)
        IconBtn("trash", label = "Delete", onClick = {})
    }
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
    Box {
        Column {
            ListRow("Garden plan", "Changed today")
            ListRow("Shopping", "4 items")
            ListRow("Trip to the coast", "Two nights")
        }
        Fab(
            "add",
            label = "New note",
            onClick = {},
            Modifier.align(Alignment.BottomEnd).padding(Tokens.listPad)
        )
    }
}

@PreviewLightDark
@Composable
private fun FabPreview() = Framed { FabSample() }

@Composable
internal fun ExtendedFabSample() {
    Box {
        Column {
            ListRow("Lisbon", "3 to 12 July")
            ListRow("The lighthouse", "One day in August")
        }
        ExtendedFab(
            "Plan a trip",
            onClick = {},
            Modifier.align(Alignment.BottomEnd).padding(Tokens.listPad),
            icon = "add"
        )
    }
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

@Composable
internal fun ButtonIconSample() {
    Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        Button("Add note", onClick = {}, icon = "add", variant = ButtonVariant.Filled)
        Button("Share", onClick = {}, icon = "share")
    }
}

@PreviewLightDark
@Composable
private fun ButtonIconPreview() = Framed { ButtonIconSample() }

@Composable
internal fun ButtonSizesSample() {
    Row(
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Button("Reply", onClick = {}, size = ButtonSize.Sm)
        Button("Add note", onClick = {})
        Button("Start the trip", onClick = {}, size = ButtonSize.Lg)
    }
}

@PreviewLightDark
@Composable
private fun ButtonSizesPreview() = Framed { ButtonSizesSample() }

@Composable
internal fun ButtonFillSample() {
    Button(
        "Book the trip",
        onClick = {},
        variant = ButtonVariant.Filled,
        size = ButtonSize.Lg,
        fill = true
    )
}

@PreviewLightDark
@Composable
private fun ButtonFillPreview() = Framed { ButtonFillSample() }

@Composable
internal fun ChipToneSample() {
    ChipRow {
        Chip("Home", onClick = {}, tone = ChipTone.Blue)
        Chip("Garden", onClick = {}, tone = ChipTone.Violet)
    }
}

@PreviewLightDark
@Composable
private fun ChipTonePreview() = Framed { ChipToneSample() }

@Composable
internal fun ChipFactsSample() {
    ChipRow {
        Chip("Yesterday", onClick = {}, icon = "calendar", late = true)
        Chip("Today", onClick = {}, icon = "calendar", warn = true)
        Chip("No date", onClick = {}, icon = "calendar", quiet = true)
    }
}

@PreviewLightDark
@Composable
private fun ChipFactsPreview() = Framed { ChipFactsSample() }

@Composable
internal fun ChipRemoveSample() {
    var people by remember { mutableStateOf(listOf("Noor", "Sam")) }
    ChipRow {
        people.forEach { name ->
            Chip(
                name,
                onClick = { people = people - name },
                on = true,
                trailingIcon = "close",
                trailingLabel = "Remove $name"
            )
        }
    }
}

@PreviewLightDark
@Composable
private fun ChipRemovePreview() = Framed { ChipRemoveSample() }

@Composable
internal fun ButtonsAcrossSample() {
    ButtonsAcross {
        Button("No", onClick = {}, size = ButtonSize.Slim)
        Button("Later", onClick = {}, size = ButtonSize.Slim)
        Button("Water every plant", onClick = {}, size = ButtonSize.Slim, variant = ButtonVariant.Filled)
    }
}

@PreviewLightDark
@Composable
private fun ButtonsAcrossPreview() = Framed { ButtonsAcrossSample() }

@Composable
internal fun RestSample() {
    val questions = listOf("Water the basil?", "Move the lemon tree?")
    var at by remember { mutableIntStateOf(0) }
    Rest(of = at) {
        Panel {
            Text(questions[at % questions.size])
            ButtonsAcross {
                Button("No", onClick = { at++ }, variant = ButtonVariant.Raised)
                Button("Yes", onClick = { at++ }, variant = ButtonVariant.Filled)
            }
        }
    }
}

@PreviewLightDark
@Composable
private fun RestPreview() = Framed { RestSample() }

@Composable
internal fun ButtonOpensSample() {
    Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        Button("This week", onClick = {}, size = ButtonSize.Sm, opens = true)
        Button("Share", onClick = {}, size = ButtonSize.Sm, variant = ButtonVariant.Raised)
    }
}

@PreviewLightDark
@Composable
private fun ButtonOpensPreview() = Framed { ButtonOpensSample() }
