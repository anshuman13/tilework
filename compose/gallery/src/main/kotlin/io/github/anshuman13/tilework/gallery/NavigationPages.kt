package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.github.anshuman13.tilework.Badge
import io.github.anshuman13.tilework.BadgeTone
import io.github.anshuman13.tilework.BadgedIcon
import io.github.anshuman13.tilework.Breadcrumbs
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.CloseHeader
import io.github.anshuman13.tilework.FloatingBar
import io.github.anshuman13.tilework.FloatingHeader
import io.github.anshuman13.tilework.HeaderFade
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.LocalMenuDot
import io.github.anshuman13.tilework.NavBar
import io.github.anshuman13.tilework.NavRail
import io.github.anshuman13.tilework.PageHeader
import io.github.anshuman13.tilework.PageTitle
import io.github.anshuman13.tilework.RailItem
import io.github.anshuman13.tilework.RoundAction
import io.github.anshuman13.tilework.RoundBtn
import io.github.anshuman13.tilework.SideDrawer
import io.github.anshuman13.tilework.SlotText
import io.github.anshuman13.tilework.TabItem
import io.github.anshuman13.tilework.Tabs
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Type
import io.github.anshuman13.tilework.rememberSideDrawer
import kotlinx.coroutines.launch

val FRAME = 320.dp

@Composable
fun mainPages(): List<RailItem> {
    var at by held("Notes")
    return listOf("Notes" to "note", "Calendar" to "calendar", "Settings" to "gear").map { (name, icon) ->
        RailItem(name, at == name, { at = name }) {
            if (name == "Calendar") {
                BadgedIcon({ Badge("3", BadgeTone.New) }) { TileworkIcon(icon) }
            } else {
                TileworkIcon(icon)
            }
        }
    }
}

val navigationPages = listOf(
    Page("Page header", "PageHeader", "CloseHeader", "PageTitle") {
        Sample("Top page", wide = true) { PageHeader("Notes", onMenu = {}) { IconBtn("search", "Search", {}) } }
        Sample("A dot on the menu", wide = true) {
            CompositionLocalProvider(LocalMenuDot provides "3 need an answer") { PageHeader("Notes", onMenu = {}) }
        }
        Sample("Opened page", wide = true) {
            PageHeader("Garden plan", onBack = {}, subtitle = { SlotText("Changed today") }) {
                IconBtn("edit", "Edit", {})
                IconBtn("trash", "Delete", {})
            }
        }
        Sample("Long title", wide = true) {
            PageHeader("Everything we want to plant along the south wall before the summer starts", onBack = {})
        }
        Samples("A count, a title", wide = true) {
            Part("To close, with a count") { CloseHeader("1 of 8", {}) { IconBtn("share", "Share", {}) } }
            Part("To close, with a title") { CloseHeader("Garden plan", {}, title = true) }
        }
        Sample("Title under the bar", wide = true) {
            PageHeader("", onBack = {})
            PageTitle("Garden plan")
        }
    },
    Page("Floating header", "FloatingHeader", "RoundAction", "RoundBtn", "HeaderFade") {
        Sample("On a page", wide = true) {
            FloatingHeader(onBack = {}, shown = { 1f }, title = { Text("Garden plan", style = Type.headline) }) {
                RoundAction("add", "New bed", {})
                RoundAction("dots", "More", {})
            }
        }
        Samples("Buttons", side = true) {
            Part("On a page") { RoundBtn("back", "Back", {}) }
            Part("In a card") { RoundBtn("close", "Close", {}, filled = true) }
            Part("Off") { RoundBtn("arrow-up", "Send", {}, enabled = false) }
        }
        Sample("Over a list", wide = true) {
            Box {
                Column {
                    ListRow("Garden plan")
                    ListRow("Seeds to order")
                }
                HeaderFade({ 1f })
            }
        }
    },
    Page("Navigation bar", "NavBar") { Sample("Three pages", wide = true) { NavBar(mainPages()) } },
    Page("Floating bar", "FloatingBar") {
        Sample("Three pages and more", wide = true) {
            var at by held("Trips")
            fun item(name: String, icon: String) = RailItem(name, at == name, { at = name }) { TileworkIcon(icon) }
            FloatingBar(
                listOf(item("Notes", "note"), item("Week", "calendar"), item("Tasks", "checklist")),
                more = listOf(item("Trips", "globe"), item("Settings", "gear")),
                action = RailItem("Search", false, {}) { TileworkIcon("search") }
            )
        }
        Sample("Only the bar", wide = true) { FloatingBar(mainPages()) }
    },
    Page("Navigation rail", "NavRail") {
        Sample("Three pages", wide = true) { Box(Modifier.height(FRAME)) { NavRail(mainPages()) } }
    },
    Page("Side drawer", "SideDrawer") {
        Sample("Open", wide = true) {
            val drawer = rememberSideDrawer()
            val scope = rememberCoroutineScope()
            LaunchedEffect(Unit) { drawer.open() }
            Box(Modifier.fillMaxWidth().height(FRAME)) {
                SideDrawer(drawer, {
                    ListRow("All notes", selected = true, onClick = { scope.launch { drawer.close() } })
                    ListRow("Shared", onClick = {})
                    ListRow("Archive", onClick = {})
                }) {
                    Box(Modifier.fillMaxSize(), Alignment.Center) { Button("Open", { scope.launch { drawer.open() } }) }
                }
            }
        }
    },
    Page("Tabs", "Tabs") {
        val short = listOf(TabItem("a", "Open"), TabItem("b", "Done"))
        val long = listOf("Overview", "Ingredients", "Method", "Nutrition", "Comments").map { TabItem(it, it) }
        Sample("Two", wide = true) {
            var at by held<String>("a")
            Tabs(short, at, { at = it })
        }
        Sample("Plain", wide = true) {
            var at by held<String>("a")
            Tabs(short, at, { at = it }, plain = true)
        }
        Sample("Pills", wide = true) {
            var at by held("Method")
            Tabs(long, at, { at = it }, pills = true)
        }
        Sample("With a filter button", wide = true) {
            var at by held("a")
            Tabs(listOf(TabItem("a", "Open", 4), TabItem("b", "Done")), at, { at = it }, pills = true, onFilter = {})
        }
        Sample("More than fit", wide = true) {
            var at by held("Method")
            Tabs(long, at, { at = it })
        }
    },
    Page("Breadcrumbs", "Breadcrumbs") {
        Sample("Two levels", wide = true) { Breadcrumbs(listOf(TabItem("a", "Home"), TabItem("b", "Bills")), {}) }
        Sample("Many levels", wide = true) {
            Breadcrumbs(listOf("Home", "Recipes", "Summer", "Salads", "Tomato").map { TabItem(it, it) }, {})
        }
    },
)
