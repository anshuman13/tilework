package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.withStyle
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.ButtonVariant
import io.github.anshuman13.tilework.CodeBlock
import io.github.anshuman13.tilework.Heading
import io.github.anshuman13.tilework.HeadingRole
import io.github.anshuman13.tilework.Markdown
import io.github.anshuman13.tilework.OneLine
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TextRole
import io.github.anshuman13.tilework.TextTone
import io.github.anshuman13.tilework.ThemeMode
import io.github.anshuman13.tilework.TileworkTheme
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.color
import io.github.anshuman13.tilework.colors.TileworkColors
import io.github.anshuman13.tilework.palette

private const val ARTICLE = """# Tomatoes
Sow them **indoors** in *March* and read [the guide](https://example.com) first. Use `potting soil`.

## What you need
- Seeds
- A bright window
  - South is best

1. Fill the pots
2. Water them

> Patience is most of the work.

| Sort | Days |
|---|---:|
| Cherry | 60 |
| Plum | 75 |

```kotlin
val pots = 12
```
"""

val textPages = listOf(
    Page("Text") {
        Sample("Roles") { TextRole.entries.forEach { Text(it.name, role = it) } }
        Sample("Tones") { TextTone.entries.forEach { Text(it.name, tone = it) } }
        Sample("With spans") {
            Text(
                buildAnnotatedString {
                    append("Water the ")
                    withStyle(SpanStyle(color = palette.accent)) { append("tomatoes") }
                    append(" today")
                }
            )
        }
    },
    Page("Heading") { Sample("Levels") { HeadingRole.entries.forEach { Heading(it.name, role = it) } } },
    Page("OneLine") {
        Sample("Tap to unfold") {
            OneLine("Everything we want to plant along the south wall before the summer starts")
        }
    },
    Page("Markdown") {
        Sample("Every part") { Markdown(ARTICLE) }
        Sample("Reading style") { Markdown("The garden was quiet when we came back.", reading = true) }
    },
    Page("CodeBlock") {
        Sample("With a language, without") {
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
                CodeBlock("fun water(pots: Int) = pots * 2", lang = "kotlin")
                CodeBlock("a line that is much too long to fit on a phone, so it scrolls to the side")
            }
        }
    },
    Page("TileworkTheme") {
        Sample("Its colours") {
            COLOUR_ROLES.forEach { (name, color) ->
                Row(
                    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Box(
                        Modifier.size(Tokens.size2xl).background(color(palette))
                            .border(Tokens.hairline, palette.borderStrong)
                    )
                    Text(name)
                }
            }
        }
        Sample("Both palettes in one page") {
            listOf(ThemeMode.Light, ThemeMode.Dark).forEach { mode ->
                TileworkTheme(mode = mode) {
                    Row(
                        Modifier.fillMaxWidth().background(palette.bg).padding(Tokens.sp6),
                        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(mode.name)
                        Button("Save", {}, variant = ButtonVariant.Filled)
                    }
                }
            }
        }
    },
)

private val COLOUR_ROLES = listOf<Pair<String, (TileworkColors) -> Color>>(
    "bg" to { it.bg },
    "groupCard" to { it.groupCard },
    "raised" to { it.raised },
    "sunken" to { it.sunken },
    "fg" to { it.fg },
    "fgMuted" to { it.fgMuted },
    "accent" to { it.accent },
    "accentSoft" to { it.accentSoft },
    "ok" to { it.ok },
    "warn" to { it.warn },
    "err" to { it.err },
)
