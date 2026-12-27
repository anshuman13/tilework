use std::fs;
use std::path::Path;

use sha2::{Digest, Sha256};
use tilework_gpui::Assets;
use tilework_gpui::gpui_kit::AssetSource;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

#[test]
fn colours_and_sizes_are_generated_from_the_token_files() {
    for (names, code) in [
        (&["colours"][..], include_str!("../src/colours.rs")),
        (&["colours", "themes", "shapes"], include_str!("../src/themes/named.rs")),
        (&["shapes"], include_str!("../src/shape.rs")),
        (&["sizes"], include_str!("../src/sizes.rs")),
    ] {
        let read = |name: &&str| fs::read(format!("{ROOT}/tokens/{name}.json")).unwrap();
        let json: Vec<u8> = names.iter().flat_map(read).collect();
        let hash: String = Sha256::digest(json).iter().map(|b| format!("{b:02x}")).collect();
        assert!(
            code.contains(&format!("// sha256 {hash}\n")),
            "{names:?} in tokens/ changed: run `bun tokens/generate.ts`"
        );
    }
}

// A line of NOTICES covers a file when it starts with its path, or with `<folder>/*.<ending>`.
#[test]
fn every_asset_has_a_line_in_notices() {
    let notices = include_str!("../NOTICES");
    let covers = |path: &str| {
        notices
            .lines()
            .any(|l| l.split_whitespace().next().is_some_and(|w| w == path))
    };
    for dir in fs::read_dir(format!("{ROOT}/assets")).unwrap() {
        let dir = dir.unwrap().path();
        let folder = format!("assets/{}", dir.file_name().unwrap().to_str().unwrap());
        for file in fs::read_dir(&dir).unwrap() {
            let name = file.unwrap().file_name().into_string().unwrap();
            let ending = Path::new(&name).extension().unwrap().to_str().unwrap();
            assert!(
                covers(&format!("{folder}/{name}")) || covers(&format!("{folder}/*.{ending}")),
                "{folder}/{name} has no line in NOTICES"
            );
        }
    }
}

#[test]
fn icons_load_from_both_sets() {
    let file_icon = cfg!(feature = "file-icons").then_some("fileicons/ts.svg");
    for path in ["codicons/add.svg", "icons/plus.svg", "icons/menu.svg"]
        .into_iter()
        .chain(file_icon)
    {
        assert!(Assets.load(path).unwrap().is_some(), "{path}");
    }
}
