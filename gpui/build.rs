// Embeds every SVG under assets/codicons, those of our own under assets/marks as if they were codicons, and, with the feature
// file-icons, assets/fileicons.
use std::fmt::Write;

fn main() {
    // Read as it runs: this script can be compiled in one folder and used again in another, as after `cargo package`.
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let mut out = String::from("fn embedded(path: &str) -> Option<&'static [u8]> {\n    match path {\n");
    let file_icons = std::env::var_os("CARGO_FEATURE_FILE_ICONS").map(|_| "fileicons");
    for dir in ["codicons", "marks"].into_iter().chain(file_icons) {
        println!("cargo:rerun-if-changed=assets/{dir}");
        let mut names: Vec<String> = std::fs::read_dir(format!("assets/{dir}"))
            .expect("icon folder")
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.ends_with(".svg"))
            .collect();
        names.sort();
        let set = if dir == "marks" { "codicons" } else { dir };
        for n in names {
            let abs = format!("{root}/assets/{dir}/{n}");
            writeln!(
                out,
                "        {:?} => Some(include_bytes!({abs:?})),",
                format!("{set}/{n}")
            )
            .unwrap();
        }
    }
    out.push_str("        _ => None,\n    }\n}\n");
    let dest = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("icons.rs");
    std::fs::write(dest, out).unwrap();
}
