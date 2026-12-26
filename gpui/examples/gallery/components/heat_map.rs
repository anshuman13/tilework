use gpui_kit::*;
use tilework_gpui::chart::{self, HeatTile};
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("pointed", example).after(&[Act::Hover(200., 160.)], 1.),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let tiles = vec![
        HeatTile::new("beans", 40., "Runner beans").short("Beans").change(3.),
        HeatTile::new("kale", 25., "Kale").change(1.2),
        HeatTile::new("dill", 15., "Dill").change(0.),
        HeatTile::new("peas", 12., "Peas").change(-0.8),
        HeatTile::new("corn", 8., "Corn").change(-3.),
    ];
    let map = chart::heat_map("harvest", "Harvest by plant", tiles).on_open(|key, _, _| println!("open {key}"));
    kit::card(&c)
        .gap(tokens::SPACE_8)
        .p(tokens::SPACE_12)
        .child(chart::heat_legend(&c))
        .child(map)
        // docs: end
        .into_any_element()
}
