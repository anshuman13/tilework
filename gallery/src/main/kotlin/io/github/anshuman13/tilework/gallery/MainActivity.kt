package io.github.anshuman13.tilework.gallery

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import io.github.anshuman13.tilework.AppScaffold
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.Chevron
import io.github.anshuman13.tilework.EmptyState
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.PageHeader
import io.github.anshuman13.tilework.SearchField
import io.github.anshuman13.tilework.SectionHeader
import io.github.anshuman13.tilework.ThemeMode
import io.github.anshuman13.tilework.TileworkTheme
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
    var themeName by rememberSaveable { mutableStateOf(ACCENTS.first().name) }
    var picking by rememberSaveable { mutableStateOf(false) }
    var open by rememberSaveable { mutableStateOf<String?>(null) }
    var query by rememberSaveable { mutableStateOf("") }
    val list = rememberLazyListState()
    val theme = ACCENTS.first { it.name == themeName }
    val component = GROUPS.flatMap { it.components.toList() }.find { it.title == open }
    val home = {
        picking = false
        open = null
    }
    BackHandler(picking || component != null, home)
    TileworkTheme(theme, mode) {
        AppScaffold { inset ->
            Column(Modifier.fillMaxSize().padding(inset)) {
                when {
                    picking -> ThemePage(mode, { mode = it }, theme, { themeName = it.name }, home)
                    component != null -> {
                        PageHeader(component.title, onBack = home)
                        key(component.title) {
                            PageBody(component.pages, Modifier.verticalScroll(rememberScrollState()))
                        }
                    }
                    else -> Home(query, { query = it }, list, { picking = true }, { open = it.title })
                }
            }
        }
    }
}

@Composable
private fun ColumnScope.Home(
    query: String,
    onQuery: (String) -> Unit,
    list: LazyListState,
    onTheme: () -> Unit,
    onOpen: (Component) -> Unit
) {
    PageHeader("Tilework") { IconBtn("symbol-color", "Theme", onTheme) }
    SearchField(query, onQuery, "Search")
    val found = GROUPS.map { group -> group.name to group.components.filter { it.matches(query) } }
        .filter { (_, components) -> components.isNotEmpty() }
    if (found.isEmpty()) {
        EmptyState("No component matches", small = false) { Button("Clear the search", { onQuery("") }) }
        return
    }
    LazyColumn(Modifier.weight(1f), list) {
        for ((name, components) in found) {
            item("group $name") { SectionHeader(name) }
            lazyGroup(
                components,
                { it.title }
            ) { ListRow(it.title, trailing = { Chevron() }, onClick = { onOpen(it) }) }
        }
    }
}
