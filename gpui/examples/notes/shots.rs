//! The pictures of the notes app, drawn off screen in both modes: as it opens, and while it asks.

use std::path::Path;

use tilework_gpui::{Mode, Theme};

use super::offscreen::Shot;
use super::{Notes, WINDOW, palettes};

pub fn write(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    for (mode, name) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
        let mut shot = Shot::open(WINDOW, mode, |window, cx| {
            Theme::set(palettes(), cx);
            Theme::sync_components(window, cx);
            Notes::new(window, cx)
        });
        shot.picture().save(dir.join(format!("notes-{name}.png"))).unwrap();
        let notes = shot.view.clone();
        shot.act(|_, cx| {
            notes.update(cx, |n, cx| {
                n.asks = true;
                cx.notify();
            });
        });
        shot.picture().save(dir.join(format!("notes-asks-{name}.png"))).unwrap();
    }
}
