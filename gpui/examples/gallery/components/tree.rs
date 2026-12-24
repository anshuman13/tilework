use gpui_kit::component::tree::{TreeItem, TreeState};
use gpui_kit::*;
use tilework_gpui::nav;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(Files::new).into())
        .after(&[Act::Click(120., 60.)], 0.)
        .centred(),
    Sample::still("states", states).centred(),
];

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
        Self {
            tree: cx.new(|cx| TreeState::new(cx).items(vec![trips])),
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
        let tree = nav::tree(&self.tree, icon).label("Files");
        div().h(px(120.)).w(px(280.)).child(tree)
    }
}
// docs: end

fn states(window: &mut Window, cx: &mut App) -> AnyElement {
    let tree = window.use_keyed_state("old", cx, |_, cx| {
        // docs: states
        let trips = TreeItem::new("trips", "Trips").folder(true);
        let old = TreeItem::new("old", "Old trips").folder(true).disabled(true);
        TreeState::new(cx).items(vec![trips, old])
        // docs: end
    });
    div()
        .h(px(48.))
        .w(px(280.))
        .child(nav::tree(&tree, |_, _| "folder").label("Trips"))
        .into_any_element()
}
