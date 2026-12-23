// A place to drop files on, which also opens the system's dialog.
use std::fmt;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt;
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::kit::icon;
use crate::press::pressed;
use crate::theme::Theme;
use crate::tokens;

type Pick = Rc<dyn Fn(&[PathBuf], &mut Window, &mut App)>;

/// Takes files from a drop or from the system's dialog, and hands their paths to `on_pick`. The app reads the files and
/// shows which ones it has.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// FilePicker::new("tickets", "Choose a ticket or drop it here")
///     .help("PDF, up to 10 MB")
///     .on_pick(|paths, _, _| println!("{paths:?}"))
/// # }
/// ```
#[derive(Clone, IntoElement)]
#[must_use]
pub struct FilePicker {
    id: ElementId,
    label: SharedString,
    help: Option<SharedString>,
    error: Option<SharedString>,
    many: bool,
    folders: bool,
    disabled: bool,
    pick: Option<Pick>,
}

impl fmt::Debug for FilePicker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilePicker")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("many", &self.many)
            .field("folders", &self.folders)
            .finish_non_exhaustive()
    }
}

impl FilePicker {
    /// Takes one file. The label says what for, and that it can be dropped.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            help: None,
            error: None,
            many: false,
            folders: false,
            disabled: false,
            pick: None,
        }
    }

    /// A muted line under the label, such as which files fit. An error takes its place.
    pub fn help(mut self, text: impl Into<SharedString>) -> Self {
        self.help = Some(text.into());
        self
    }

    /// What is wrong, or `None`. It makes the frame red.
    pub fn error(mut self, text: Option<impl Into<SharedString>>) -> Self {
        self.error = text.map(Into::into);
        self
    }

    /// Takes several at once.
    pub fn many(mut self) -> Self {
        self.many = true;
        self
    }

    /// Takes folders, and no files.
    pub fn folders(mut self) -> Self {
        self.folders = true;
        self
    }

    /// Cannot be used now.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Gets the paths. Check what kind of files they are: a drop can be anything.
    pub fn on_pick(mut self, pick: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static) -> Self {
        self.pick = Some(Rc::new(pick));
        self
    }
}

// What of a drop this picker takes.
fn fitting(paths: &[PathBuf], folders: bool, many: bool) -> Vec<PathBuf> {
    let fits = paths.iter().filter(|p| p.is_dir() == folders).cloned();
    fits.take(if many { usize::MAX } else { 1 }).collect()
}

fn ask(options: PathPromptOptions, pick: Pick, window: &mut Window, cx: &mut App) {
    let answer = cx.prompt_for_paths(options);
    window
        .spawn(cx, async move |cx| {
            if let Some(paths) = answer.await?? {
                cx.update(|window, cx| pick(&paths, window, cx))?;
            }
            let done: gpui_kit::Result<()> = Ok(());
            done
        })
        .detach_and_log_err(cx);
}

impl RenderOnce for FilePicker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let (folders, many) = (self.folders, self.many);
        let line = if self.error.is_some() { c.err } else { c.border_strong };
        let name = if folders { "folder" } else { "file-add" };
        let under = match (self.error, self.help) {
            (Some(error), _) => Some(
                div()
                    .id("error")
                    .flex()
                    .items_center()
                    .gap(tokens::SPACE_4)
                    .text_color(c.err)
                    .child(icon("error", tokens::ICON_SMALL, c.err))
                    .child(div().min_w_0().child(LiveRegion::new("text", error))),
            ),
            (None, Some(help)) => Some(div().id("help").text_color(c.fg_muted).child(help)),
            _ => None,
        };
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(tokens::SPACE_4)
            .w_full()
            .p(tokens::SPACE_24)
            .rounded(tokens::R_CARD)
            .border_1()
            .border_dashed()
            .border_color(line)
            .text_size(tokens::TEXT_SMALL)
            .text_center()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(tokens::SPACE_8)
                    .text_color(c.fg_strong)
                    .child(icon(name, tokens::ICON, c.fg_muted))
                    .child(div().min_w_0().child(self.label)),
            )
            .children(under.map(|d| d.text_size(tokens::TEXT_META)))
            .when(self.disabled, |d| d.opacity(tokens::OFF))
            .when(!self.disabled, |d| {
                d.tab_index(0)
                    .cursor_pointer()
                    .hover(move |d| d.bg(c.list_hover))
                    .active(pressed(c.list_hover, &c))
                    .focus_visible(move |d| d.border_color(c.focus))
                    .drag_over::<ExternalPaths>(move |d, _, _, _| d.bg(c.accent_soft).border_color(c.accent))
                    .when_some(self.pick, |d, pick| {
                        let dropped = pick.clone();
                        d.on_drop(move |paths: &ExternalPaths, window, cx| {
                            let paths = fitting(paths.paths(), folders, many);
                            if !paths.is_empty() {
                                dropped(&paths, window, cx);
                            }
                        })
                        .on_click(move |_, window, cx| {
                            let options = PathPromptOptions {
                                files: !folders,
                                directories: folders,
                                multiple: many,
                                prompt: None,
                            };
                            ask(options, pick.clone(), window, cx);
                        })
                    })
            })
            .a11y_disabled(self.disabled)
    }
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn a_drop_gives_only_what_the_picker_takes() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let [src, readme, notices] = ["src", "README.md", "NOTICES"].map(|name| root.join(name));
        let all = [src.clone(), readme.clone(), notices.clone()];
        assert_eq!(fitting(&all, false, true), [readme.clone(), notices]);
        assert_eq!(fitting(&all, false, false), [readme]);
        assert_eq!(fitting(&all, true, false), [src]);
    }
}
