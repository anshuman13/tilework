package io.github.anshuman13.tilework.samples

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Column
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
import io.github.anshuman13.tilework.IconBtn
import io.github.anshuman13.tilework.ListRow
import io.github.anshuman13.tilework.NavBar
import io.github.anshuman13.tilework.NavRail
import io.github.anshuman13.tilework.PageHeader
import io.github.anshuman13.tilework.Panel
import io.github.anshuman13.tilework.RailItem
import io.github.anshuman13.tilework.SideDrawer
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
    AppScaffold(
        bottomBar = {
            NavBar(
                listOf(
                    RailItem("Notes", page == "Notes", { page = "Notes" }) { TileworkIcon("note") },
                    RailItem("Week", page == "Week", { page = "Week" }) { TileworkIcon("graph") }
                )
            )
        }
    ) { inset ->
        Column(Modifier.padding(inset)) { PageHeader(page) }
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
    NavBar(
        listOf(
            RailItem("Notes", page == "Notes", { page = "Notes" }) { TileworkIcon("note") },
            RailItem("Week", page == "Week", { page = "Week" }) { TileworkIcon("graph") }
        )
    )
}

@PreviewLightDark
@Composable
private fun NavBarPreview() = Framed { NavBarSample() }

@Composable
internal fun NavRailSample() {
    var page by remember { mutableStateOf("Notes") }
    NavRail(
        listOf(
            RailItem("Notes", page == "Notes", { page = "Notes" }) { TileworkIcon("note") },
            RailItem("Week", page == "Week", { page = "Week" }) { TileworkIcon("graph") }
        ),
        Modifier.height(Tokens.scrollMid)
    )
}

@PreviewLightDark
@Composable
private fun NavRailPreview() = Framed { NavRailSample() }

@Composable
internal fun SideDrawerSample() {
    val drawer = rememberSideDrawer()
    val scope = rememberCoroutineScope()
    BackHandler(drawer.isOpen) { scope.launch { drawer.close() } }
    SideDrawer(drawer, sheet = { ListRow("Garden", onClick = { scope.launch { drawer.close() } }) }) {
        PageHeader("Notes", onMenu = { scope.launch { drawer.open() } })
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
        ListRow(if (tab == "open") "Seeds to order" else "Paint for the hall")
    }
}

@PreviewLightDark
@Composable
private fun TabsPreview() = Framed { TabsSample() }

@Composable
internal fun BreadcrumbsSample() {
    Breadcrumbs(listOf(TabItem("home", "Home"), TabItem("trips", "Trips"), TabItem("coast", "Coast")), onOpen = {})
}

@PreviewLightDark
@Composable
private fun BreadcrumbsPreview() = Framed { BreadcrumbsSample() }

@Composable
internal fun AccordionSample() {
    var open by remember { mutableStateOf(true) }
    Accordion("Can I share a list?", open, onToggle = { open = !open }) {
        Text("Yes, from the menu of the list.")
    }
}

@PreviewLightDark
@Composable
private fun AccordionPreview() = Framed { AccordionSample() }

@Composable
internal fun TreeSample() {
    var open by remember { mutableStateOf(setOf("trips")) }
    Tree(
        nodes = listOf(
            TreeNode("trips", "Trips", listOf(TreeNode("coast", "Coast"), TreeNode("lake", "Lake"))),
            TreeNode("home", "Home", listOf(TreeNode("hall", "Hall")))
        ),
        open = open,
        onOpenChange = { open = it },
        onOpen = {}
    )
}

@PreviewLightDark
@Composable
private fun TreePreview() = Framed { TreeSample() }

@Composable
internal fun CarouselSample() {
    val tips = listOf("Pin a note to keep it on top.", "Swipe a note to delete it.")
    Carousel(tips.size) { page -> Panel { Text(tips[page]) } }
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
