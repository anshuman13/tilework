package io.github.anshuman13.tilework

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.calculateEndPadding
import androidx.compose.foundation.layout.calculateStartPadding
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalLayoutDirection

/**
 * A screen of many things of one kind, for finding one and opening it.
 *
 * @param title The name of the page.
 * @param onBack Goes back; null on a main page of the app.
 * @param actions At most two [IconBtn]s at the top. The rest goes in a [MoreButton].
 * @param tools What changes the list, such as [Tabs] with `pills` or a [SearchField]. It scrolls away with the rows.
 * @param bottomBar The [NavBar] or [FloatingBar] of the app, on a main page.
 * @param toast The toasts of this screen.
 * @param content The rows, each group under a [SectionHeader].
 * @sample io.github.anshuman13.tilework.samples.ListLayoutSample
 */
@Composable
public fun ListLayout(
    title: String,
    modifier: Modifier = Modifier,
    onBack: (() -> Unit)? = null,
    actions: @Composable RowScope.() -> Unit = {},
    tools: (@Composable () -> Unit)? = null,
    bottomBar: @Composable () -> Unit = {},
    toast: SnackState = remember { SnackState() },
    content: LazyListScope.() -> Unit
): Unit = AppScaffold(toast, modifier = modifier, bottomBar = bottomBar) { inset ->
    Sized(inset) {
        PageHeader(title, onBack = onBack, actions = actions)
        LazyColumn(Modifier.weight(1f).fillMaxWidth(), contentPadding = under(inset)) {
            if (tools != null) item(key = "tools") { tools() }
            content()
        }
    }
}

/**
 * A screen of work that moves from one state to the next. It shows the rows of one state, and the pills over them
 * go to the others.
 *
 * @param title The name of the page.
 * @param states The states in the order work goes through them, each with its `count`.
 * @param selected The `id` of the state that shows.
 * @param onSelect Gets the `id` of the state that was tapped.
 * @param onBack Goes back; null on a main page of the app.
 * @param actions At most two [IconBtn]s at the top. The rest goes in a [MoreButton].
 * @param bottomBar The [NavBar] or [FloatingBar] of the app, on a main page.
 * @param toast The toasts of this screen.
 * @param content The rows of the state that shows. Each state keeps its place in the list.
 * @sample io.github.anshuman13.tilework.samples.BoardLayoutSample
 */
@Composable
public fun BoardLayout(
    title: String,
    states: List<TabItem>,
    selected: String,
    onSelect: (String) -> Unit,
    modifier: Modifier = Modifier,
    onBack: (() -> Unit)? = null,
    actions: @Composable RowScope.() -> Unit = {},
    bottomBar: @Composable () -> Unit = {},
    toast: SnackState = remember { SnackState() },
    content: LazyListScope.() -> Unit
): Unit = AppScaffold(toast, modifier = modifier, bottomBar = bottomBar) { inset ->
    val places = rememberSaveableStateHolder()
    Sized(inset) {
        PageHeader(title, onBack = onBack, actions = actions)
        Tabs(states, selected, onSelect, Modifier.padding(bottom = Tokens.sp4), pills = true)
        Box(Modifier.weight(1f)) {
            places.SaveableStateProvider(selected) {
                LazyColumn(Modifier.fillMaxSize(), contentPadding = under(inset), content = content)
            }
        }
    }
}

/**
 * A screen about one thing: its title, what is known of it, and its content to read. The title goes to the top bar
 * when it has scrolled away.
 *
 * @param title The name of the thing.
 * @param onBack Goes back to where it was opened.
 * @param facts [PropChip]s with its state and what else is known. A tap on one changes it.
 * @param actions At most two [IconBtn]s at the top. The rest goes in a [MoreButton].
 * @param button The main action, a filled [Button] that stays in reach of the thumb.
 * @param toast The toasts of this screen.
 * @param content What there is to read, and its sections.
 * @sample io.github.anshuman13.tilework.samples.DetailLayoutSample
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
public fun DetailLayout(
    title: String,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    facts: (@Composable RowScope.() -> Unit)? = null,
    actions: @Composable RowScope.() -> Unit = {},
    button: (@Composable () -> Unit)? = null,
    toast: SnackState = remember { SnackState() },
    content: @Composable ColumnScope.() -> Unit
): Unit = AppScaffold(toast, modifier = modifier, bottomBar = { button?.let { Foot(it) } }) { inset ->
    val scroll = rememberScrollState()
    var tall by remember { mutableIntStateOf(Int.MAX_VALUE) }
    val gone by remember { derivedStateOf { scroll.value >= tall } }
    Sized(inset) {
        PageHeader(if (gone) title else "", onBack = onBack, actions = actions)
        Scrolling(scroll, inset) {
            PageTitle(title, Modifier.onSizeChanged { tall = it.height })
            if (facts != null) {
                FlowRow(
                    Modifier.fillMaxWidth().padding(horizontal = Tokens.listPad).padding(bottom = Tokens.sp4),
                    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
                    itemVerticalAlignment = Alignment.CenterVertically,
                    content = facts
                )
            }
            content()
        }
    }
}

/**
 * A screen of settings, in groups.
 *
 * @param title The name of the page.
 * @param onBack Goes back; null on a main page of the app.
 * @param toast The toasts of this screen.
 * @param content A [SectionHeader] and a [Group] of [SettingsRow]s for each kind of setting.
 * @sample io.github.anshuman13.tilework.samples.SettingsLayoutSample
 */
@Composable
public fun SettingsLayout(
    title: String,
    modifier: Modifier = Modifier,
    onBack: (() -> Unit)? = null,
    toast: SnackState = remember { SnackState() },
    content: @Composable ColumnScope.() -> Unit
): Unit = AppScaffold(toast, modifier = modifier) { inset ->
    Sized(inset) {
        PageHeader(title, onBack = onBack)
        Scrolling(rememberScrollState(), inset, content)
    }
}

// The page clear of the bars, and in the middle of a wide screen.
@Composable
private fun Sized(inset: PaddingValues, content: @Composable ColumnScope.() -> Unit) {
    val way = LocalLayoutDirection.current
    val sides = Modifier.padding(
        start = inset.calculateStartPadding(way),
        top = inset.calculateTopPadding(),
        end = inset.calculateEndPadding(way)
    )
    Box(Modifier.fillMaxSize().then(sides), Alignment.TopCenter) {
        Column(Modifier.widthIn(max = Tokens.pageMax).fillMaxSize(), content = content)
    }
}

// The rows go on behind a bar that floats, and the last one can still be scrolled clear of it.
private fun under(inset: PaddingValues) = PaddingValues(bottom = inset.calculateBottomPadding() + Tokens.sp8)

@Composable
private fun ColumnScope.Scrolling(
    scroll: ScrollState,
    inset: PaddingValues,
    content: @Composable ColumnScope.() -> Unit
) = Column(
    Modifier.weight(1f).fillMaxWidth().verticalScroll(scroll).padding(under(inset)),
    content = content
)

@Composable
private fun Foot(button: @Composable () -> Unit) = Column(
    Modifier.fillMaxWidth().background(palette.bg),
    horizontalAlignment = Alignment.CenterHorizontally
) {
    HorizontalDivider(thickness = Tokens.hairline, color = palette.border)
    Box(
        Modifier.widthIn(max = Tokens.pageMax).fillMaxWidth().navigationBarsPadding()
            .padding(horizontal = Tokens.listPad, vertical = Tokens.sp4),
        propagateMinConstraints = true
    ) { button() }
}
