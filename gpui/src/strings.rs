use jiff::civil::Date;

/// The words components show or read out by themselves. Pass your own in [`Hooks::strings`](crate::Hooks::strings) for
/// another language, and end with `..Strings::default()`, since words are added in minor versions.
#[derive(Clone, Copy, Debug)]
pub struct Strings {
    /// The button of a question that does nothing.
    pub cancel: &'static str,
    /// What a screen reader calls a search field.
    pub search: &'static str,
    /// The button that opens the menu of a row or page.
    pub more: &'static str,
    /// The same for a row that gives its name, such as "Oslo".
    pub more_of: fn(&str) -> String,
    /// The button that opens the filters of a page.
    pub filter: &'static str,
    /// The button of a `FilterBar` that adds one more filter.
    pub add_filter: &'static str,
    /// The button of a `FilterBar` that takes all filters away.
    pub clear: &'static str,
    /// What an `ActionBar` says of the number of rows that are picked.
    pub picked: fn(usize) -> String,
    /// What a screen reader calls the button of an `ActionBar` that picks none.
    pub pick_none: &'static str,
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
    /// A version of a text that is empty.
    pub no_text: &'static str,
    /// A chart without a point to draw.
    pub no_values: &'static str,
    /// What a screen reader says of a mark that points up on the pointed day of a chart, after the values.
    pub mark_up: &'static str,
    /// The same of one that points down.
    pub mark_down: &'static str,
    /// What it says of the number of marks on a chart that has any.
    pub marks: fn(usize) -> String,
    /// The line that shows the rest of a group, with the number of its rows.
    pub show_all: fn(usize) -> String,
    /// The button that closes a dialog, a side panel, a banner or a toast.
    pub close: &'static str,
    /// What a screen reader calls the place of the toasts. The key that goes there follows it, as in "Notifications (F8)".
    pub toasts: &'static str,
    /// The button that takes a tag away, with the tag's text.
    pub remove: fn(&str) -> String,
    /// What a screen reader calls the turning ring.
    pub loading: &'static str,
    /// What a screen reader calls the pages under a list.
    pub pages: &'static str,
    /// What a screen reader calls the button of a page, with its number.
    pub page: fn(usize) -> String,
    /// The button to the page before.
    pub page_before: &'static str,
    /// The button to the page after.
    pub page_after: &'static str,
    /// What a screen reader calls the way to a page.
    pub path: &'static str,
    /// The button for the steps of that way that have no room.
    pub path_more: &'static str,
    /// A select without a choice.
    pub choose: &'static str,
    /// A date field without a date.
    pub choose_date: &'static str,
    /// What a screen reader calls the day the keys are on in a calendar.
    pub day: fn(Date) -> String,
    /// What a screen reader calls the button to the month before.
    pub month_before: &'static str,
    /// What a screen reader calls the button to the month after.
    pub month_after: &'static str,
    /// The button that copies a block of code.
    pub copy: &'static str,
    /// The tooltip of that button after a press, which a screen reader says too.
    pub copied: &'static str,
    /// The field of the command palette before anything is typed.
    pub find_command: &'static str,
    /// The command palette when nothing has that name.
    pub no_command: &'static str,
    /// What a screen reader says of the command palette when the number of commands in it changes.
    pub commands: fn(usize) -> String,
    /// The open list of a select or combobox when nothing has that name.
    pub no_result: &'static str,
    /// What a screen reader says of the list of a combobox when the number of entries in it changes.
    pub results: fn(usize) -> String,
    /// What a screen reader says of an entry of a `SearchMenu` that is on.
    pub chosen: &'static str,
    /// What a screen reader says of the table heading that sorts, with the smallest or A first.
    pub sorted_up: &'static str,
    /// The same with the largest or Z first.
    pub sorted_down: &'static str,
    /// What a screen reader says of a document tab whose changes are not saved.
    pub unsaved: &'static str,
    /// What a screen reader says of a step in a `Timeline` that has not started, after its title.
    pub ahead: &'static str,
    /// What a screen reader says of a row with a `kit::check` that is done.
    pub done: &'static str,
    /// The same of one that is still to do.
    pub not_done: &'static str,
    /// What a screen reader calls the line of a `split`.
    pub resize: &'static str,
    /// What a screen reader calls the first handle of a slider with two, with the label of the slider.
    pub lower: fn(&str) -> String,
    /// The same for the second handle.
    pub upper: fn(&str) -> String,
    /// What a screen reader says of a field that must be filled in, after its label.
    pub required: &'static str,
    /// What a screen reader says of the error of a field, after its label.
    pub wrong: fn(&str) -> String,
    /// What a `FilePicker` for files says when it left folders out of a drop.
    pub only_files: &'static str,
    /// What one for folders says when it left files out.
    pub only_folders: &'static str,
    /// What a `FilePicker` for one file says when it took the first of several.
    pub one_file: &'static str,
    /// The same of one for a folder.
    pub one_folder: &'static str,
    /// What a screen reader calls a key of a shortcut. It gets the name GPUI has for the key, such as "f", "pageup" or
    /// ",", and for the others "command", "option", "control", "shift" and "function" on a Mac, or "windows", "alt",
    /// "control", "shift" and "function" elsewhere. Hand a key you don't name to `Strings::default().key`.
    pub key: fn(&str) -> String,
}

pub(crate) const ENGLISH: Strings = Strings {
    cancel: "Cancel",
    search: "Search",
    more: "More",
    more_of: |name| format!("More for {name}"),
    filter: "Filter",
    add_filter: "Add a filter",
    clear: "Clear",
    picked: |n| format!("{n} picked"),
    pick_none: "Pick none",
    details: "Details",
    hide: "Hide",
    load_failed: "Could not load this",
    cleared_elsewhere: "Cleared elsewhere",
    changed_elsewhere: |line| format!("Changed elsewhere: {line}"),
    no_text: "No text",
    no_values: "No values for this period",
    mark_up: "mark up",
    mark_down: "mark down",
    marks: |n| match n {
        1 => "1 mark".to_owned(),
        n => format!("{n} marks"),
    },
    show_all: |n| format!("Show all {n}"),
    close: "Close",
    toasts: "Notifications",
    remove: |text| format!("Remove {text}"),
    loading: "Loading",
    pages: "Pages",
    page: |n| format!("Page {n}"),
    page_before: "Previous page",
    page_after: "Next page",
    path: "Path",
    path_more: "More of the path",
    choose: "Choose",
    choose_date: "Choose a date",
    day: |day| day.strftime("%A %-d %B %Y").to_string(),
    month_before: "Previous month",
    month_after: "Next month",
    copy: "Copy",
    copied: "Copied",
    find_command: "Find a command",
    no_command: "No command has that name",
    commands: |n| match n {
        1 => "1 command".to_owned(),
        n => format!("{n} commands"),
    },
    no_result: "No results",
    results: |n| match n {
        1 => "1 result".to_owned(),
        n => format!("{n} results"),
    },
    chosen: "chosen",
    sorted_up: "sorted ascending",
    sorted_down: "sorted descending",
    unsaved: "not saved",
    ahead: "not started",
    done: "done",
    not_done: "not done",
    resize: "Resize the pane",
    lower: |label| format!("{label}, lower value"),
    upper: |label| format!("{label}, upper value"),
    required: "required",
    wrong: |error| format!("error: {error}"),
    only_files: "Only files can be added, so folders were left out",
    only_folders: "Only folders can be added, so files were left out",
    one_file: "Only one file can be added, so the first was taken",
    one_folder: "Only one folder can be added, so the first was taken",
    key: english_key,
};

fn english_key(key: &str) -> String {
    let name = match key {
        "pageup" => "Page Up",
        "pagedown" => "Page Down",
        "left" => "Left Arrow",
        "right" => "Right Arrow",
        "up" => "Up Arrow",
        "down" => "Down Arrow",
        // Signs that a screen reader leaves out.
        "," => "Comma",
        "." => "Period",
        "/" => "Slash",
        "\\" => "Backslash",
        "-" => "Minus",
        "+" => "Plus",
        "=" => "Equals",
        ";" => "Semicolon",
        "'" => "Apostrophe",
        "`" => "Backtick",
        "[" => "Left Bracket",
        "]" => "Right Bracket",
        _ => {
            let mut rest = key.chars();
            let first = rest.next().into_iter().flat_map(char::to_uppercase);
            return first.chain(rest).collect();
        }
    };
    name.to_owned()
}

impl Default for Strings {
    fn default() -> Self {
        ENGLISH
    }
}
