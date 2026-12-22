// Codicons at `codicons/<name>.svg` and file glyphs at `fileicons/<name>.svg`, with gpui-kit's own assets (Lucide, at
// `icons/<name>.svg`) behind them.
use gpui_kit::{AssetSource, SharedString, assets};
use std::borrow::Cow;

include!(concat!(env!("OUT_DIR"), "/icons.rs"));

#[expect(dead_code, reason = "the kit draws its icons through it")]
pub fn path(name: &str) -> SharedString {
    format!("codicons/{name}.svg").into()
}

/// The icons of this crate and of gpui-kit. Pass it to `with_assets` when the app starts.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<Cow<'static, [u8]>>> {
        if let Some(bytes) = embedded(path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<SharedString>> {
        assets::Assets.list(path)
    }
}
