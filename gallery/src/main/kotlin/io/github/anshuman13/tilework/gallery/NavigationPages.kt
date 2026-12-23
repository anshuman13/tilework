package io.github.anshuman13.tilework.gallery

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.github.anshuman13.tilework.Accordion
import io.github.anshuman13.tilework.AppScaffold
import io.github.anshuman13.tilework.Badge
import io.github.anshuman13.tilework.BadgeTone
import io.github.anshuman13.tilework.BadgedIcon
import io.github.anshuman13.tilework.Breadcrumbs
import io.github.anshuman13.tilework.Button
import io.github.anshuman13.tilework.Carousel
import io.github.anshuman13.tilework.CloseHeader
import io.github.anshuman13.tilework.Hairline
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.NavBar
import io.github.anshuman13.tilework.NavRail
import io.github.anshuman13.tilework.PageHeader
import io.github.anshuman13.tilework.Panel
import io.github.anshuman13.tilework.PullToRefresh
import io.github.anshuman13.tilework.RailItem
import io.github.anshuman13.tilework.SideDrawer
import io.github.anshuman13.tilework.SnackFloor
import io.github.anshuman13.tilework.SnackState
import io.github.anshuman13.tilework.TabItem
import io.github.anshuman13.tilework.Tabs
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.Tree
import io.github.anshuman13.tilework.TreeNode
import io.github.anshuman13.tilework.rememberSideDrawer
import kotlinx.coroutines.launch

private val FRAME = 320.dp

@Composable
private fun mainPages(): List<RailItem> {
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

private val FILES = listOf(
    TreeNode(
        "home",
        "Home",
        listOf(
            TreeNode("plan", "Garden plan", icon = "file"),
            TreeNode("bills", "Bills", listOf(TreeNode("may", "May")))
        ),
        "folder"
    ),
    TreeNode("trips", "Trips", listOf(TreeNode("coast", "Coast")), "folder"),
    TreeNode("todo", "To do", icon = "file"),
)

val navigationPages = listOf(
    Page("PageHeader") {
        Sample("Top page", wide = true) { PageHeader("Notes", onMenu = {}) { IconBtn("search", "Search", {}) } }
        Sample("Opened page", wide = true) {
            PageHeader("Garden plan", onBack = {}, subtitle = { Text("Changed today") }) {
                IconBtn("edit", "Edit", {})
                IconBtn("trash", "Delete", {})
            }
        }
        Sample("Long title", wide = true) {
            PageHeader("Everything we want to plant along the south wall before the summer starts", onBack = {})
        }
    },
    Page("CloseHeader") {
        Sample("A count, a title", wide = true) {
            CloseHeader("1 of 8", {}) { IconBtn("share", "Share", {}) }
            CloseHeader("Garden plan", {}, title = true)
        }
    },
    Page("AppScaffold") {
        Sample("With a bar at the bottom", wide = true) {
            Box(Modifier.height(FRAME)) {
                val items = mainPages()
                AppScaffold(
                    remember { SnackState() },
                    remember { SnackFloor() },
                    bottomBar = { NavBar(items) }
                ) { inset -> Text("The page", Modifier.padding(inset).padding(Tokens.listPad)) }
            }
        }
    },
    Page("NavBar") { Sample("Three pages", wide = true) { NavBar(mainPages()) } },
    Page("NavRail") { Sample("Three pages", wide = true) { Box(Modifier.height(FRAME)) { NavRail(mainPages()) } } },
    Page("SideDrawer") {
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
    Page("Tabs") {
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
        Sample("More than fit", wide = true) {
            var at by held("Method")
            Tabs(long, at, { at = it })
        }
    },
    Page("Breadcrumbs") {
        Sample("Two levels and many", wide = true) {
            Breadcrumbs(listOf(TabItem("a", "Home"), TabItem("b", "Bills")), {})
            Breadcrumbs(listOf("Home", "Recipes", "Summer", "Salads", "Tomato").map { TabItem(it, it) }, {})
        }
    },
    Page("Accordion") {
        Sample("Open, closed, off", wide = true) {
            var open by held(true)
            Accordion("How do I share a note?", open, { open = !open }) { Text("Open the note and choose Share.") }
            Hairline()
            Accordion("Where are my notes kept?", false, {}, hint = "About storage") { }
            Hairline()
            Accordion("Can I print?", false, {}, enabled = false) { }
        }
    },
    Page("Tree") {
        Sample("Folders", wide = true) {
            var open by held(setOf("home", "bills"))
            var at by held("plan")
            Tree(FILES, open, { open = it }, { at = it }, selected = at)
        }
    },
    Page("Carousel") {
        Sample("Three pages") {
            Carousel(3) { i -> Panel(Modifier.fillMaxWidth()) { Text("Page ${i + 1}") } }
        }
    },
    Page("PullToRefresh") {
        Sample("Refreshing", wide = true) {
            PullToRefresh(true, {}, Modifier.fillMaxWidth().height(FRAME / 2)) {
                ListRow("Garden plan", "Changed today")
            }
        }
    },
)
