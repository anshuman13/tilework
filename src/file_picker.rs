// A place to drop files on, which also opens the system's dialog.
use std::fmt;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt;
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::hooks::hooks;
use crate::kit::icon;
use crate::press::pressed;
use crate::theme::Theme;
use crate::tip::tip_stop;
use crate::tokens;

type Pick = Rc<dyn Fn(&[PathBuf], &mut Window, &mut App)>;

/// Takes files from a drop or from the system's dialog, and hands their paths to `on_pick`. The app reads the files and
/// shows which ones it has. The box says when a part of a drop was left out.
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

    /// A muted line under the label, such as which files fit. An error or what a drop left out takes its place.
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

#[derive(Default)]
struct Kept {
    // Why a part of the last drop was left out.
    left: Option<&'static str>,
    // How many drops had a part left out. A screen reader says the same words again only in a new node.
    drops: u64,
    // Whether the system's dialog is open.
    asking: bool,
}

// What of a drop this picker takes, and why the rest is left out.
fn fitting(paths: &[PathBuf], folders: bool, many: bool) -> (Vec<PathBuf>, Option<&'static str>) {
    let words = hooks().strings;
    let mut fits: Vec<_> = paths.iter().filter(|p| p.is_dir() == folders).cloned().collect();
    let left = if !many && fits.len() > 1 {
        fits.truncate(1);
        Some(if folders { words.one_folder } else { words.one_file })
    } else if fits.len() < paths.len() {
        Some(if folders { words.only_folders } else { words.only_files })
    } else {
        None
    };
    (fits, left)
}

fn ask(options: PathPromptOptions, pick: Pick, kept: Entity<Kept>, window: &mut Window, cx: &mut App) {
    if kept.read(cx).asking {
        return;
    }
    kept.update(cx, |kept, _| kept.asking = true);
    let answer = cx.prompt_for_paths(options);
    window
        .spawn(cx, async move |cx| {
            let answer = answer.await;
            // Also after Cancel or an error.
            kept.update(cx, |kept, _| kept.asking = false);
            if let Some(paths) = answer?? {
                cx.update(|window, cx| {
                    kept.update(cx, |kept, cx| {
                        kept.left = None;
                        cx.notify();
                    });
                    pick(&paths, window, cx);
                })?;
            }
            let done: gpui_kit::Result<()> = Ok(());
            done
        })
        .detach_and_log_err(cx);
}

impl RenderOnce for FilePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let kept = window.use_keyed_state(self.id.clone(), cx, |_, _| Kept::default());
        let (left, drops) = (kept.read(cx).left, kept.read(cx).drops);
        // The help of a disabled one can say why it is.
        let left = left.filter(|_| !self.disabled);
        let error = match (self.error, left) {
            (Some(error), _) => Some((ElementId::from("text"), error)),
            (None, Some(left)) => Some((ElementId::from(("left", drops)), left.into())),
            _ => None,
        };
        let told = error
            .as_ref()
            .map(|(_, text)| text.clone())
            .or_else(|| self.help.clone());
        let (folders, many) = (self.folders, self.many);
        let line = if error.is_some() { c.err } else { c.border_strong };
        // The parts fade one by one. An opacity on the picker would fade its ring too.
        let off = self.disabled;
        let line = if off { line.opacity(tokens::OFF) } else { line };
        let name = if folders { "folder" } else { "file-add" };
        let under = match (error, self.help) {
            (Some((id, error)), _) => Some(
                div()
                    .id("error")
                    .flex()
                    .max_w_full()
                    .items_center()
                    .gap(tokens::SPACE_4)
                    .text_color(c.err)
                    .child(icon("error", tokens::ICON_SMALL, c.err))
                    .child(div().min_w_0().child(LiveRegion::new(id, error))),
            ),
            (None, Some(help)) => Some(div().id("help").max_w_full().text_color(c.fg_muted).child(help)),
            _ => None,
        };
        let picker = div()
            .id(self.id.clone())
            .role(Role::Button)
            .aria_label(self.label.clone())
            .when_some(told, |d, text| d.aria_description(text))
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
                    .max_w_full()
                    .items_center()
                    .gap(tokens::SPACE_8)
                    .text_color(c.fg_strong)
                    .when(off, |d| d.opacity(tokens::OFF))
                    .child(icon(name, tokens::ICON, c.fg_muted))
                    .child(div().min_w_0().child(self.label)),
            )
            .children(under.map(|d| d.text_size(tokens::TEXT_META).when(off, |d| d.opacity(tokens::OFF))))
            .focus_visible(move |d| d.border_color(c.focus))
            .when(!off, |d| {
                d.cursor_pointer()
                    .hover(move |d| d.bg(c.list_hover))
                    .active(pressed(c.list_hover, &c))
                    .drag_over::<ExternalPaths>(move |d, _, _, _| d.bg(c.accent_soft).border_color(c.accent))
                    .when_some(self.pick, |d, pick| {
                        let (dropped, held) = (pick.clone(), kept.clone());
                        d.on_drop(move |paths: &ExternalPaths, window, cx| {
                            let (paths, left) = fitting(paths.paths(), folders, many);
                            held.update(cx, |kept, cx| {
                                kept.left = left;
                                kept.drops += u64::from(left.is_some());
                                cx.notify();
                            });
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
                            ask(options, pick.clone(), kept.clone(), window, cx);
                        })
                    })
            });
        tip_stop(picker, &self.id, None, None, off, window, cx).a11y_disabled(off)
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
        let words = crate::Strings::default();
        let all = [src.clone(), readme.clone(), notices.clone()];
        let files = vec![readme.clone(), notices];
        assert_eq!(fitting(&files, false, true), (files.clone(), None));
        assert_eq!(fitting(&all, false, true), (files, Some(words.only_files)));
        assert_eq!(fitting(&all, false, false), (vec![readme], Some(words.one_file)));
        assert_eq!(
            fitting(&all, true, false),
            (vec![src.clone()], Some(words.only_folders))
        );
        let folders = [src.clone(), src.clone()];
        assert_eq!(fitting(&folders, true, false), (vec![src], Some(words.one_folder)));
    }
}
