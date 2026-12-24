// The interface font, Inter, and the code font of macOS. One file per weight: macOS gives a variable font only its default weight here.
use std::borrow::Cow;

use gpui_kit::App;

#[cfg(feature = "fonts")]
const FILES: [&[u8]; 8] = [
    include_bytes!("../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../assets/fonts/Inter-Italic.ttf"),
    include_bytes!("../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../assets/fonts/Inter-MediumItalic.ttf"),
    include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Inter-SemiBoldItalic.ttf"),
    include_bytes!("../assets/fonts/Inter-Bold.ttf"),
    include_bytes!("../assets/fonts/Inter-BoldItalic.ttf"),
];

pub fn load(cx: &mut App) {
    #[cfg(feature = "fonts")]
    if let Err(e) = cx.text_system().add_fonts(FILES.map(Cow::Borrowed).to_vec()) {
        eprintln!("interface font: {e}");
    }
    load_code_font(cx);
}

// SF Mono ships with macOS under the hidden family .SF NS Mono, which only resolves once its files are added.
fn load_code_font(cx: &mut App) {
    let fonts: Vec<_> = ["SFNSMono.ttf", "SFNSMonoItalic.ttf"]
        .iter()
        .filter_map(|f| std::fs::read(format!("/System/Library/Fonts/{f}")).ok())
        .map(Cow::Owned)
        .collect();
    if let Err(e) = cx.text_system().add_fonts(fonts) {
        eprintln!("code font: {e}");
    }
}
