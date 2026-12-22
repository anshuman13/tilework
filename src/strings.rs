/// The words components show or read out by themselves. Pass your own in `Hooks { strings, .. }` for another language.
#[derive(Clone, Copy, Debug)]
pub struct Strings {
    /// The button of a question that does nothing.
    pub cancel: &'static str,
    /// What a screen reader calls a search field.
    pub search: &'static str,
    /// The button that opens the menu of a row or page.
    pub more: &'static str,
    /// The button that opens the filters of a page.
    pub filter: &'static str,
    /// Shows the raw reason of a failure.
    pub details: &'static str,
    /// Hides that reason again.
    pub hide: &'static str,
    /// The line of a failure that says nothing but a raw reason.
    pub load_failed: &'static str,
    /// Another device emptied the text being typed.
    pub cleared_elsewhere: &'static str,
    /// Another device changed the text being typed, with the first line it wrote.
    pub changed_elsewhere: fn(&str) -> String,
    /// A chart without a point to draw.
    pub no_values: &'static str,
    /// The line that shows the rest of a group, with the number of its rows.
    pub show_all: fn(usize) -> String,
}

pub(crate) const ENGLISH: Strings = Strings {
    cancel: "Cancel",
    search: "Search",
    more: "More",
    filter: "Filter",
    details: "Details",
    hide: "Hide",
    load_failed: "Could not load this",
    cleared_elsewhere: "Cleared elsewhere",
    changed_elsewhere: |line| format!("Changed elsewhere: {line}"),
    no_values: "No values for this period",
    show_all: |n| format!("Show all {n}"),
};

impl Default for Strings {
    fn default() -> Self {
        ENGLISH
    }
}
