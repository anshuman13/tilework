//! The patterns of `docs/patterns`: how components work together on a page. Each has its samples, as a component has.

pub use super::components::{Act, Sample};

mod choosing_a_field;
mod dashboards;
mod deleting;
mod empty_and_loading;
mod error_messages;
mod finding;
mod forms;
mod help;
mod reordering;
mod saving;
mod selecting;
mod status;
mod tables;
mod validation;

/// The pages and their samples. The order is that of `docs/patterns/index.json`.
pub const SAMPLES: &[(&str, &[Sample])] = &[
    ("forms", forms::SAMPLES),
    ("validation", validation::SAMPLES),
    ("saving", saving::SAMPLES),
    ("deleting", deleting::SAMPLES),
    ("finding", finding::SAMPLES),
    ("selecting", selecting::SAMPLES),
    ("reordering", reordering::SAMPLES),
    ("tables", tables::SAMPLES),
    ("dashboards", dashboards::SAMPLES),
    ("empty-and-loading", empty_and_loading::SAMPLES),
    ("error-messages", error_messages::SAMPLES),
    ("status", status::SAMPLES),
    ("help", help::SAMPLES),
    ("choosing-a-field", choosing_a_field::SAMPLES),
];
