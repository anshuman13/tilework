// Embeds every SVG under assets/codicons and, with the feature file-icons, assets/fileicons, so a new icon is only a new file.
use std::fmt::Write;

fn main() {
    let mut out = String::from("fn embedded(path: &str) -> Option<&'static [u8]> {\n    match path {\n");
    let file_icons = std::env::var_os("CARGO_FEATURE_FILE_ICONS").map(|_| "fileicons");
    for dir in ["codicons"].into_iter().chain(file_icons) {
        println!("cargo:rerun-if-changed=assets/{dir}");
        let mut names: Vec<String> = std::fs::read_dir(format!("assets/{dir}"))
            .expect("icon folder")
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.ends_with(".svg"))
            .collect();
        names.sort();
        for n in names {
            let abs = format!("{}/assets/{dir}/{n}", env!("CARGO_MANIFEST_DIR"));
            writeln!(
                out,
                "        {:?} => Some(include_bytes!({abs:?})),",
                format!("{dir}/{n}")
            )
            .unwrap();
        }
    }
    out.push_str("        _ => None,\n    }\n}\n");
    let dest = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("icons.rs");
    std::fs::write(dest, out).unwrap();
}
