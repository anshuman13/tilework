use gpui_kit::component::tree::{TreeItem, TreeState};
use gpui_kit::*;
use tilework_gpui::nav;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::view("example", |_, cx| cx.new(Files::new).into())];

// docs: example
struct Files {
    tree: Entity<TreeState>,
}

impl Files {
    fn new(cx: &mut Context<Self>) -> Self {
        let oslo = TreeItem::new("oslo", "Oslo")
            .expanded(true)
            .child(TreeItem::new("list", "Packing list.md"))
            .child(TreeItem::new("map", "Map.pdf"));
        let trips = TreeItem::new("trips", "Trips")
            .expanded(true)
            .child(oslo)
            .child(TreeItem::new("bergen", "Bergen").folder(true));
        let old = TreeItem::new("old", "Old trips").folder(true).disabled(true);
        Self {
            tree: cx.new(|cx| TreeState::new(cx).items(vec![trips, old])),
        }
    }
}

impl Render for Files {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let icon = |item: &TreeItem, open| match (item.is_folder(), open) {
            (true, true) => "folder-opened",
            (true, false) => "folder",
            _ => "file",
        };
        div().h(px(150.)).w(px(280.)).child(nav::tree(&self.tree, icon))
    }
}
// docs: end
