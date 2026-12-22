// Codicons at `codicons/<name>.svg` and file glyphs at `fileicons/<name>.svg`, with gpui-kit's own assets (Lucide, at
// `icons/<name>.svg`) behind them.
use gpui_kit::{AssetSource, SharedString, assets};
use std::borrow::Cow;

include!(concat!(env!("OUT_DIR"), "/icons.rs"));

pub fn path(name: &str) -> SharedString {
    format!("codicons/{name}.svg").into()
}

/// The icons of this crate and of gpui-kit: codicons at `codicons/<name>.svg`, file icons at `fileicons/<name>.svg`
/// (with the feature `file-icons`) and Lucide icons at `icons/<name>.svg`. Pass it to `with_assets` when the app
/// starts.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() {
/// gpui_kit::application().with_assets(Assets).run(|cx| {
///     gpui_kit::init(cx);
///     tilework_gpui::init(cx);
/// });
/// # }
/// ```
#[derive(Clone, Copy, Debug, Default)]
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
