package io.github.anshuman13.tilework.sample

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.ui.graphics.Color
import io.github.anshuman13.tilework.TileworkTheme
import io.github.anshuman13.tilework.colors.DarkColors
import io.github.anshuman13.tilework.colors.LightColors
import io.github.anshuman13.tilework.colors.withAccent

private val mint = Color(0xFF7FD6B4)
private val pine = Color(0xFF00664B)

val NotesDark = DarkColors.withAccent(mint, inverse = pine)
val NotesLight = LightColors.withAccent(pine, inverse = mint)

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { TileworkTheme(NotesDark, NotesLight) { NotesApp() } }
    }
}
