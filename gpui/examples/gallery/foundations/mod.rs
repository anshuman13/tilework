//! The foundations of `docs/foundations`: the principles, and the colours, sizes and words that all components share.
//! Each has its samples, as a component has.

pub use super::components::{Act, Sample};

mod accessibility;
mod choosing_a_layout;
mod colour;
mod keyboard;
mod layout;
mod motion;
mod principles;
mod surfaces;
mod theming;
mod typography;
mod writing;

/// The pages and their samples. The order is that of `docs/foundations/index.json`.
pub const SAMPLES: &[(&str, &[Sample])] = &[
    ("principles", principles::SAMPLES),
    ("colour", colour::SAMPLES),
    ("typography", typography::SAMPLES),
    ("layout", layout::SAMPLES),
    ("choosing-a-layout", choosing_a_layout::SAMPLES),
    ("surfaces", surfaces::SAMPLES),
    ("motion", motion::SAMPLES),
    ("writing", writing::SAMPLES),
    ("keyboard", keyboard::SAMPLES),
    ("accessibility", accessibility::SAMPLES),
    ("theming", theming::SAMPLES),
];
