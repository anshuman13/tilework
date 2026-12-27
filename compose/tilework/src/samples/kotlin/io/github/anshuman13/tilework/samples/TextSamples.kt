package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.tooling.preview.PreviewLightDark
import androidx.compose.ui.unit.dp
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.CodeBlock
import io.github.anshuman13.tilework.ContentColor
import io.github.anshuman13.tilework.Found
import io.github.anshuman13.tilework.FoundText
import io.github.anshuman13.tilework.Heading
import io.github.anshuman13.tilework.HeadingRole
import io.github.anshuman13.tilework.HintLine
import io.github.anshuman13.tilework.Link
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.Markdown
import io.github.anshuman13.tilework.OneLine
import io.github.anshuman13.tilework.PageTitle
import io.github.anshuman13.tilework.Panel
import io.github.anshuman13.tilework.PropChip
import io.github.anshuman13.tilework.PropChipShape
import io.github.anshuman13.tilework.PropPanel
import io.github.anshuman13.tilework.PropPanelShape
import io.github.anshuman13.tilework.RowLabel
import io.github.anshuman13.tilework.SectionHeader
import io.github.anshuman13.tilework.SlotText
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TileworkShape
import io.github.anshuman13.tilework.TileworkTheme
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.WithinPadding
import io.github.anshuman13.tilework.colors.DarkColors
import io.github.anshuman13.tilework.colors.LightColors
import io.github.anshuman13.tilework.colors.Themes
import io.github.anshuman13.tilework.colors.TileworkColors
import io.github.anshuman13.tilework.colors.withAccent
import io.github.anshuman13.tilework.palette

@Composable
internal fun TileworkThemeSample() {
    val mint = Color(0xFF7FD6B4)
    val pine = Color(0xFF00664B)
    TileworkTheme(
        dark = DarkColors.withAccent(mint, inverse = pine),
        light = LightColors.withAccent(pine, inverse = mint)
    ) {
        Panel(Modifier.fillMaxWidth()) {
            Heading("Garden plan", role = HeadingRole.Headline)
            Link("Read the guide", onClick = {})
            Button("Open", onClick = {}, variant = ButtonVariant.Filled)
        }
    }
}

@PreviewLightDark
@Composable
private fun TileworkThemePreview() = Framed { TileworkThemeSample() }

@Composable
internal fun ThemesSample() {
    TileworkTheme(Themes.Blue) {
        Panel(Modifier.fillMaxWidth()) {
            Heading("Garden plan", role = HeadingRole.Headline)
            Link("Read the guide", onClick = {})
            Button("Open", onClick = {}, variant = ButtonVariant.Filled)
        }
    }
}

@PreviewLightDark
@Composable
private fun ThemesPreview() = Framed { ThemesSample() }

@Composable
internal fun ShapeSample() {
    val round = TileworkShape(
        chip = PropChipShape(height = 28.dp, fill = TileworkColors::accentSoft),
        panel = PropPanelShape(corner = 24.dp)
    )
    TileworkTheme(Themes.Blue, shape = round) {
        PropPanel(onAdd = {}) {
            PropChip("Booked", icon = "mark-done", tint = palette.ok, onClick = {})
            PropChip("Garden", icon = "project", onClick = {})
        }
    }
}

@PreviewLightDark
@Composable
private fun ShapePreview() = Framed { ShapeSample() }

@Composable
internal fun TextSample() {
    Column {
        Text("Water the lemon tree")
        Text("Every third day while it is warm", role = TextRole.Meta)
    }
}

@PreviewLightDark
@Composable
private fun TextPreview() = Framed { TextSample() }

@Composable
internal fun TextSpansSample() {
    Text(
        buildAnnotatedString {
            append("Leaves at ")
            withStyle(SpanStyle(fontWeight = FontWeight.SemiBold)) { append("9:12") }
        }
    )
}

@PreviewLightDark
@Composable
private fun TextSpansPreview() = Framed { TextSpansSample() }

@Composable
internal fun SlotTextSample() {
    ContentColor(palette.fgMuted) { SlotText("Takes the colour around it") }
}

@PreviewLightDark
@Composable
private fun SlotTextPreview() = Framed { SlotTextSample() }

@Composable
internal fun HeadingSample() {
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
        Heading("Garden", role = HeadingRole.LargeTitle)
        Heading("Plan for the south wall")
        Heading("What to plant", role = HeadingRole.Headline)
        Heading("Before the summer", role = HeadingRole.Section)
    }
}

@PreviewLightDark
@Composable
private fun HeadingPreview() = Framed { HeadingSample() }

@Composable
internal fun LinkSample() {
    Column {
        Text("Tomatoes need six hours of sun.")
        Link("Read the guide", onClick = {})
    }
}

@PreviewLightDark
@Composable
private fun LinkPreview() = Framed { LinkSample() }

@Composable
internal fun OneLineSample() {
    OneLine("Everything we want to plant along the south wall before the summer")
}

@PreviewLightDark
@Composable
private fun OneLinePreview() = Framed { OneLineSample() }

@Composable
internal fun RowLabelSample() {
    ListRow("Seeds to order", state = { RowLabel("Today") })
}

@PreviewLightDark
@Composable
private fun RowLabelPreview() = Framed { RowLabelSample() }

@Composable
internal fun MarkdownSample() {
    val note = """
        ## Packing

        - **Rain jacket**
        - Charger

        See the [weather](https://example.com) before you go.
    """.trimIndent()
    Markdown(note)
}

@PreviewLightDark
@Composable
private fun MarkdownPreview() = Framed { MarkdownSample() }

@Composable
internal fun CodeBlockSample() {
    val code = """
        val seeds = listOf("beans", "dill")
        seeds.forEach { plant(it) }
    """.trimIndent()
    CodeBlock(code, lang = "kotlin")
}

@PreviewLightDark
@Composable
private fun CodeBlockPreview() = Framed { CodeBlockSample() }

@Composable
internal fun LinkSmallSample() {
    Column {
        Text("You get one message a week.", role = TextRole.Caption)
        Link("Stop the messages", onClick = {}, role = TextRole.Caption)
    }
}

@PreviewLightDark
@Composable
private fun LinkSmallPreview() = Framed { LinkSmallSample() }

@Composable
internal fun CodeBlockColoredSample() {
    val word = SpanStyle(color = palette.accentText)
    val text = SpanStyle(color = palette.ok)
    val code = buildAnnotatedString {
        withStyle(word) { append("val") }
        append(" seeds = listOf(")
        withStyle(text) { append("\"beans\"") }
        append(")")
    }
    CodeBlock(code.text, lang = "kotlin", colored = code)
}

@PreviewLightDark
@Composable
private fun CodeBlockColoredPreview() = Framed { CodeBlockColoredSample() }

@Composable
internal fun FoundTextSample() {
    FoundText(AnnotatedString("Water the tomatoes on Friday\nBuy new pots"), Found("tomatoes"))
}

@PreviewLightDark
@Composable
private fun FoundTextPreview() = Framed { FoundTextSample() }

@Composable
internal fun PageTitleSample() {
    PageTitle("Garden plan")
}

@PreviewLightDark
@Composable
private fun PageTitlePreview() = Framed { PageTitleSample() }

@Composable
internal fun HintLineSample() {
    Column {
        HintLine("Changes show on your other phone in a minute.")
        HintLine("Could not save the name", error = true)
    }
}

@PreviewLightDark
@Composable
private fun HintLinePreview() = Framed { HintLineSample() }

@Composable
internal fun WithinPaddingSample() {
    Panel(Modifier.fillMaxWidth().padding(horizontal = Tokens.listPad)) {
        WithinPadding { SectionHeader("This week") }
        Text("Water the tomatoes")
    }
}

@PreviewLightDark
@Composable
private fun WithinPaddingPreview() = Framed { WithinPaddingSample() }
