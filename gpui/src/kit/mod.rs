//! The parts pages are built from: columns, cards, rows, buttons, fields and states. Each is a function that returns a
//! gpui element, so an app adds its own children, styles and `on_click`.

mod button;
mod card;
mod field;
mod page;
mod state;
mod text;
mod versions;

pub use button::*;
pub use card::*;
pub use field::*;
pub use page::*;
pub use state::*;
pub use text::*;
pub use versions::*;

pub(crate) use button::{capsule, parts_row, ring_inside, segment, tab_stop, track};
pub(crate) use state::{NOTE_W, plain};
pub(crate) use text::{
    NAME_W, WORDS_W, counted, cut_first, cut_heading, cut_named, full, large_number, least_width, line_width,
    name_first, name_in, with_buttons,
};

pub use crate::dialog::dialog;
pub use crate::keys::{Stop, at, picked, stop, stop_on};
pub use crate::said::tell;
