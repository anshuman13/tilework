package io.github.anshuman13.tilework.samples

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.tooling.preview.PreviewLightDark
import io.github.anshuman13.tilework.Accordion
import io.github.anshuman13.tilework.AppScaffold
import io.github.anshuman13.tilework.Breadcrumbs
import io.github.anshuman13.tilework.Carousel
import io.github.anshuman13.tilework.CloseHeader
import io.github.anshuman13.tilework.Hairline
import io.github.anshuman13.tilework.Heading
import io.github.anshuman13.tilework.HeadingRole
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.NavBar
import io.github.anshuman13.tilework.NavRail
import io.github.anshuman13.tilework.PageHeader
import io.github.anshuman13.tilework.Panel
import io.github.anshuman13.tilework.RailItem
import io.github.anshuman13.tilework.SideDrawer
import io.github.anshuman13.tilework.SlotText
import io.github.anshuman13.tilework.TabItem
import io.github.anshuman13.tilework.Tabs
import io.github.anshuman13.tilework.Text
import io.github.anshuman13.tilework.TileworkIcon
import io.github.anshuman13.tilework.Tokens
import io.github.anshuman13.tilework.Tree
import io.github.anshuman13.tilework.TreeNode
import io.github.anshuman13.tilework.rememberSideDrawer
import kotlinx.coroutines.launch

@Composable
internal fun AppScaffoldSample() {
    var page by remember { mutableStateOf("Notes") }
    val pages = listOf("Notes" to "note", "Week" to "calendar")
    AppScaffold(
        bottomBar = {
            NavBar(
                pages.map { (name, icon) ->
                    RailItem(name, page == name, { page = name }) { TileworkIcon(icon) }
                }
            )
        }
    ) { inset ->
        Column(Modifier.padding(inset)) {
            PageHeader(page)
            ListRow("Garden plan", "Changed today", onClick = {})
            ListRow("Shopping", "4 items", onClick = {})
            ListRow("Trip to the coast", "Two nights", onClick = {})
        }
    }
}

@PreviewLightDark
@Composable
private fun AppScaffoldPreview() = Framed { AppScaffoldSample() }

@Composable
internal fun PageHeaderSample() {
    PageHeader("Garden plan", onBack = {}) {
        IconBtn("share", label = "Share", onClick = {})
    }
}

@PreviewLightDark
@Composable
private fun PageHeaderPreview() = Framed { PageHeaderSample() }

@Composable
internal fun NavBarSample() {
    var page by remember { mutableStateOf("Notes") }
    val pages = listOf("Notes" to "note", "Week" to "calendar", "Settings" to "gear")
    NavBar(
        pages.map { (name, icon) ->
            RailItem(name, page == name, { page = name }) { TileworkIcon(icon) }
        }
    )
}

@PreviewLightDark
@Composable
private fun NavBarPreview() = Framed { NavBarSample() }

@Composable
internal fun NavRailSample() {
    var page by remember { mutableStateOf("Notes") }
    val pages = listOf("Notes" to "note", "Week" to "calendar", "Settings" to "gear")
    Row(Modifier.height(Tokens.scrollMid)) {
        NavRail(
            pages.map { (name, icon) ->
                RailItem(name, page == name, { page = name }) { TileworkIcon(icon) }
            }
        )
        Column {
            PageHeader(page)
            ListRow("Garden plan", "Changed today", onClick = {})
            ListRow("Shopping", "4 items", onClick = {})
        }
    }
}

@PreviewLightDark
@Composable
private fun NavRailPreview() = Framed { NavRailSample() }

@Composable
internal fun SideDrawerSample() {
    val drawer = rememberSideDrawer()
    val scope = rememberCoroutineScope()
    var place by remember { mutableStateOf("Garden") }
    fun open(name: String) {
        place = name
        scope.launch { drawer.close() }
    }
    BackHandler(drawer.isOpen) { scope.launch { drawer.close() } }
    SideDrawer(
        drawer,
        sheet = {
            listOf("All notes", "Garden", "Trips").forEach { name ->
                ListRow(name, selected = name == place, onClick = { open(name) })
            }
        }
    ) {
        Column {
            PageHeader(place, onMenu = { scope.launch { drawer.open() } })
            ListRow("Seeds to order", "4 kinds", onClick = {})
            ListRow("Bird box", "Changed today", onClick = {})
        }
    }
}

@PreviewLightDark
@Composable
private fun SideDrawerPreview() = Framed { SideDrawerSample() }

@Composable
internal fun TabsSample() {
    var tab by remember { mutableStateOf("open") }
    Column {
        Tabs(listOf(TabItem("open", "Open"), TabItem("done", "Done")), tab, { tab = it })
        if (tab == "open") {
            ListRow("Order the seeds", "Before Friday")
            ListRow("Paint the fence", "Two boards left")
        } else {
            ListRow("Dig the bed", strike = true)
        }
    }
}

@PreviewLightDark
@Composable
private fun TabsPreview() = Framed { TabsSample() }

@Composable
internal fun BreadcrumbsSample() {
    Breadcrumbs(
        listOf(TabItem("home", "Home"), TabItem("trips", "Trips"), TabItem("coast", "Coast")),
        onOpen = {}
    )
}

@PreviewLightDark
@Composable
private fun BreadcrumbsPreview() = Framed { BreadcrumbsSample() }

@Composable
internal fun AccordionSample() {
    var open by remember { mutableStateOf("share") }
    fun toggle(id: String) {
        open = if (open == id) "" else id
    }
    Column {
        Accordion("Can I share a list?", open == "share", onToggle = { toggle("share") }) {
            Text("Yes, from the menu of the list.")
        }
        Hairline()
        Accordion("Where are my notes kept?", open == "kept", onToggle = { toggle("kept") }) {
            Text("On this phone.")
        }
    }
}

@PreviewLightDark
@Composable
private fun AccordionPreview() = Framed { AccordionSample() }

@Composable
internal fun TreeSample() {
    var open by remember { mutableStateOf(setOf("trips")) }
    var chosen by remember { mutableStateOf("coast") }
    val trips = listOf("Coast", "Lake").map { TreeNode(it.lowercase(), it, icon = "note") }
    val rooms = listOf("Hall", "Kitchen").map { TreeNode(it.lowercase(), it, icon = "note") }
    Tree(
        nodes = listOf(
            TreeNode("trips", "Trips", trips, icon = "folder"),
            TreeNode("home", "Home", rooms, icon = "folder")
        ),
        open = open,
        onOpenChange = { open = it },
        onOpen = { chosen = it },
        selected = chosen
    )
}

@PreviewLightDark
@Composable
private fun TreePreview() = Framed { TreeSample() }

@Composable
internal fun CarouselSample() {
    val tips = listOf(
        "Pin a note" to "It then stays on top of the list.",
        "Swipe a note" to "To the left to delete it, to the right to finish it.",
        "Share a list" to "Everyone you add can tick things off."
    )
    Carousel(tips.size) { page ->
        val (title, text) = tips[page]
        Panel(Modifier.fillMaxWidth()) {
            Heading(title, role = HeadingRole.Headline)
            Text(text, minLines = 2)
        }
    }
}

@PreviewLightDark
@Composable
private fun CarouselPreview() = Framed { CarouselSample() }

@Composable
internal fun CloseHeaderSample() {
    CloseHeader("1 of 8", onClose = {}) { IconBtn("share", "Share", onClick = {}) }
}

@PreviewLightDark
@Composable
private fun CloseHeaderPreview() = Framed { CloseHeaderSample() }

@Composable
internal fun PageHeaderMenuSample() {
    PageHeader("Notes", onMenu = {}) {
        IconBtn("search", label = "Search", onClick = {})
    }
}

@PreviewLightDark
@Composable
private fun PageHeaderMenuPreview() = Framed { PageHeaderMenuSample() }

@Composable
internal fun PageHeaderSubtitleSample() {
    PageHeader("Garden plan", onBack = {}, subtitle = { SlotText("Changed today") }) {
        IconBtn("edit", label = "Edit", onClick = {})
    }
}

@PreviewLightDark
@Composable
private fun PageHeaderSubtitlePreview() = Framed { PageHeaderSubtitleSample() }

@Composable
internal fun TabsPlainSample() {
    val items = listOf(TabItem("open", "Open"), TabItem("done", "Done"))
    var tab by remember { mutableStateOf("open") }
    Column {
        PageHeader("Tasks")
        Tabs(items, tab, { tab = it }, plain = true)
    }
}

@PreviewLightDark
@Composable
private fun TabsPlainPreview() = Framed { TabsPlainSample() }

@Composable
internal fun TabsPillsSample() {
    val views = listOf("All", "Garden", "House", "Trips", "Bills", "Later").map { TabItem(it, it) }
    var shown by remember { mutableStateOf("Garden") }
    Tabs(views, shown, onSelect = { shown = it }, pills = true)
}

@PreviewLightDark
@Composable
private fun TabsPillsPreview() = Framed { TabsPillsSample() }
