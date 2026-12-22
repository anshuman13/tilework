package io.github.anshuman13.tilework.gallery

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import io.github.anshuman13.tilework.AppScaffold
import io.github.anshuman13.tilework.Chevron
import io.github.anshuman13.tilework.Choice
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.PageHeader
import io.github.anshuman13.tilework.SearchField
import io.github.anshuman13.tilework.SectionHeader
import io.github.anshuman13.tilework.SegmentedControl
import io.github.anshuman13.tilework.SnackFloor
import io.github.anshuman13.tilework.SnackState
import io.github.anshuman13.tilework.ThemeMode
import io.github.anshuman13.tilework.TileworkTheme
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.lazyGroup

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { Gallery() }
    }
}

@Composable
fun Gallery() {
    var mode by rememberSaveable { mutableStateOf(ThemeMode.System) }
    var accentName by rememberSaveable { mutableStateOf(ACCENTS.first().name) }
    var open by rememberSaveable { mutableStateOf<String?>(null) }
    var query by rememberSaveable { mutableStateOf("") }
    val list = rememberLazyListState()
    val accent = ACCENTS.first { it.name == accentName }
    val page = GROUPS.flatMap { it.pages }.find { it.name == open }
    BackHandler(page != null) { open = null }
    TileworkTheme(accent.dark, accent.light, mode) {
        AppScaffold(remember { SnackState() }, remember { SnackFloor() }) { inset ->
            Column(Modifier.fillMaxSize().padding(inset)) {
                if (page != null) {
                    PageHeader(page.name, onBack = { open = null })
                    key(page.name) { PageBody(page, Modifier.verticalScroll(rememberScrollState())) }
                } else {
                    PageHeader("Tilework")
                    Look(mode, { mode = it }, accentName, { accentName = it })
                    SearchField(query, { query = it }, "Search components")
                    LazyColumn(Modifier.weight(1f), list) {
                        for (group in GROUPS) {
                            val found = group.pages.filter { p -> p.covers.any { it.contains(query.trim(), true) } }
                            if (found.isEmpty()) continue
                            item(group.name) { SectionHeader(group.name, count = "${found.size}") }
                            lazyGroup(found, { it.name }) { p ->
                                ListRow(
                                    p.name,
                                    p.parts.joinToString().ifEmpty { null },
                                    trailing = { Chevron() },
                                    onClick = { open = p.name }
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun Look(mode: ThemeMode, onMode: (ThemeMode) -> Unit, accent: String, onAccent: (String) -> Unit) {
    val side = Modifier.padding(horizontal = Tokens.listPad, vertical = Tokens.sp2)
    SegmentedControl(
        ThemeMode.entries.map { Choice(it.name, it.name) },
        mode.name,
        { onMode(ThemeMode.valueOf(it)) },
        side
    )
    SegmentedControl(ACCENTS.map { Choice(it.name, it.name) }, accent, onAccent, side)
}
