package io.github.anshuman13.tilework.samples

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.AppScaffold
import io.github.anshuman13.tilework.CodeBlock
import io.github.anshuman13.tilework.ContentColor
import io.github.anshuman13.tilework.Heading
import io.github.anshuman13.tilework.Link
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.Markdown
import io.github.anshuman13.tilework.OneLine
import io.github.anshuman13.tilework.RowLabel
import io.github.anshuman13.tilework.SlotText
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TileworkTheme
import io.github.anshuman13.tilework.colors.DarkColors
import io.github.anshuman13.tilework.colors.LightColors
import io.github.anshuman13.tilework.colors.Themes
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
        AppScaffold { inset ->
            Link("Open the garden plan", onClick = {}, Modifier.padding(inset))
        }
    }
}

@PreviewLightDark
@Composable
private fun TileworkThemePreview() = Framed { TileworkThemeSample() }

@Composable
internal fun ThemesSample() {
    TileworkTheme(Themes.Blue) {
        AppScaffold { inset ->
            Link("Open the garden plan", onClick = {}, Modifier.padding(inset))
        }
    }
}

@PreviewLightDark
@Composable
private fun ThemesPreview() = Framed { ThemesSample() }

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
    Heading("Garden plan")
}

@PreviewLightDark
@Composable
private fun HeadingPreview() = Framed { HeadingSample() }

@Composable
internal fun LinkSample() {
    Link("Read the guide", onClick = {})
}

@PreviewLightDark
@Composable
private fun LinkPreview() = Framed { LinkSample() }

@Composable
internal fun OneLineSample() {
    OneLine("A long name that is cut at the end of the line and opens when you tap it")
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
    Markdown("## Packing\n\n- **Rain jacket**\n- Charger\n\nSee the [weather](https://example.com).")
}

@PreviewLightDark
@Composable
private fun MarkdownPreview() = Framed { MarkdownSample() }

@Composable
internal fun CodeBlockSample() {
    CodeBlock("val seeds = listOf(\"beans\", \"dill\")", lang = "kotlin")
}

@PreviewLightDark
@Composable
private fun CodeBlockPreview() = Framed { CodeBlockSample() }
