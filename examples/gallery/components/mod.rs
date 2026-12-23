//! The components as `docs/components` tells of them: a page for each file there, with its samples. The code in the
//! pages and the pictures come from the same samples.

use gpui_kit::*;

mod docs;

mod button;
mod dialog;
mod text_field;

pub use docs::{Page, write};

/// The pages and their samples. The order is that of `docs/components/index.json`.
const SAMPLES: &[(&str, &[Sample])] = &[
    ("button", button::SAMPLES),
    ("text-field", text_field::SAMPLES),
    ("dialog", dialog::SAMPLES),
];

/// How a sample is drawn: anew each time, or by a view that holds what the user did.
#[derive(Clone, Copy)]
pub enum Draw {
    Still(fn(&mut Window, &mut App) -> AnyElement),
    View(fn(&mut Window, &mut App) -> AnyView),
}

/// What is done to a sample before its picture, at a point from its corner.
#[derive(Clone, Copy)]
#[expect(dead_code, reason = "the pages of menus and tooltips will use the others")]
pub enum Act {
    Click(f32, f32),
    RightClick(f32, f32),
    Hover(f32, f32),
}

#[derive(Clone, Copy)]
pub struct Sample {
    /// The end of the name of its pictures.
    pub name: &'static str,
    pub draw: Draw,
    pub acts: &'static [Act],
    /// The least height of its picture, for what opens over it.
    pub room: f32,
}

impl Sample {
    const fn new(name: &'static str, draw: Draw) -> Self {
        Self {
            name,
            draw,
            acts: &[],
            room: 0.,
        }
    }

    const fn still(name: &'static str, draw: fn(&mut Window, &mut App) -> AnyElement) -> Self {
        Self::new(name, Draw::Still(draw))
    }

    const fn view(name: &'static str, draw: fn(&mut Window, &mut App) -> AnyView) -> Self {
        Self::new(name, Draw::View(draw))
    }

    const fn after(mut self, acts: &'static [Act], room: f32) -> Self {
        self.acts = acts;
        self.room = room;
        self
    }
}
