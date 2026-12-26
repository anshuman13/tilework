//! A question over the whole window: what is asked, one sentence, Cancel and one filled button named for the act. Enter
//! answers it unless it deletes something, Escape or a click beside it cancels, Tab goes between the two buttons, and
//! the focus returns to where it was. A long text scrolls, also with the arrow keys, and the buttons stay. A view draws it with `children` for as long as it asks.

use std::fmt;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::held::repeats;
use crate::hooks::hooks;
use crate::layer::Layer;
use crate::overlay::beside;
use crate::press::{pressed, pressed_filled};
use crate::theme::Theme;
use crate::{Button, kit, tokens};

#[cfg(feature = "file-icons")]
fn file_mark(name: &str, _: &Colors) -> impl IntoElement {
    crate::file_icon::icon(name, false, false)
}

#[cfg(not(feature = "file-icons"))]
fn file_mark(_: &str, c: &Colors) -> impl IntoElement {
    kit::icon("file", tokens::ICON_ROW, c.fg_muted)
}

actions!(
    tilework,
    [
        /// Enter in a question: presses its button, unless it deletes something.
        Answer,
        /// Escape in a question: cancels it.
        Dismiss,
        /// Tab in a question: goes to its other button.
        NextButton
    ]
);

// A key that scrolls a long text.
#[derive(Clone, Copy, PartialEq, Action)]
#[action(namespace = tilework, no_json, no_register)]
enum Scroll {
    Up,
    Down,
    PageUp,
    PageDown,
    Start,
    End,
}

pub(crate) const CONTEXT: &str = "Question";
const WIDTH: Pixels = px(400.);

type Then = Rc<dyn Fn(&mut Window, &mut App)>;
type Act = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([
        // The question hears these two itself, because a binding does not tell a held key from a new press.
        KeyBinding::new("enter", NoAction {}, Some(CONTEXT)),
        KeyBinding::new("escape", NoAction {}, Some(CONTEXT)),
        KeyBinding::new("tab", NextButton, Some(CONTEXT)),
        KeyBinding::new("shift-tab", NextButton, Some(CONTEXT)),
        KeyBinding::new("up", Scroll::Up, Some(CONTEXT)),
        KeyBinding::new("down", Scroll::Down, Some(CONTEXT)),
        KeyBinding::new("pageup", Scroll::PageUp, Some(CONTEXT)),
        KeyBinding::new("pagedown", Scroll::PageDown, Some(CONTEXT)),
        KeyBinding::new("home", Scroll::Start, Some(CONTEXT)),
        KeyBinding::new("end", Scroll::End, Some(CONTEXT)),
    ]);
}

/// A question over the whole window, made with [`dialog`]. Draw it with `children` for as long as the
/// app asks.
#[derive(IntoElement)]
pub struct Dialog {
    id: SharedString,
    title: SharedString,
    text: SharedString,
    act: SharedString,
    deletes: bool,
    for_good: bool,
    careful: bool,
    files: Vec<SharedString>,
    note: Option<SharedString>,
    off: Option<SharedString>,
    yes: Act,
    no: Act,
}

impl fmt::Debug for Dialog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Dialog")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("deletes", &self.deletes)
            .finish_non_exhaustive()
    }
}

impl Dialog {
    /// Deletes or drops what cannot be had back at once: the button is red and Enter alone does not press it.
    pub fn deletes(mut self) -> Self {
        self.deletes = true;
        self
    }

    /// Nothing brings it back: Cancel is the filled button, which Enter presses, and the other one only has red words.
    pub fn for_good(mut self) -> Self {
        self.for_good = true;
        self.deletes()
    }

    /// Enter alone does not press the button, for what reaches other people.
    pub fn careful(mut self) -> Self {
        self.careful = true;
        self
    }

    /// The files it changes, in a list that scrolls when it is long.
    pub fn files<S: Into<SharedString>>(mut self, names: impl IntoIterator<Item = S>) -> Self {
        self.files = names.into_iter().map(Into::into).collect();
        self
    }

    /// Muted words under the text and the files.
    pub fn note(mut self, text: impl Into<SharedString>) -> Self {
        self.note = Some(text.into());
        self
    }

    /// A button beside the others that cannot be pressed now, such as "Waiting for the others".
    pub fn off(mut self, label: impl Into<SharedString>) -> Self {
        self.off = Some(label.into());
        self
    }
}

/// Asks before something is done. `act` names the button, `yes` runs when it is pressed and `no` when it is not; stop
/// drawing the dialog in both. A long name takes more lines. With an empty `act` there is only Cancel to press.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// let ask = kit::dialog(
///     "ask",
///     "Delete the note?",
///     "This cannot be undone.",
///     "Delete",
///     |_, _, _| println!("deleted"),
///     |_, _, _| println!("kept"),
/// );
/// ask.deletes()
/// # }
/// ```
pub fn dialog(
    id: impl Into<SharedString>,
    title: impl Into<SharedString>,
    text: impl Into<SharedString>,
    act: impl Into<SharedString>,
    yes: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    no: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Dialog {
    Dialog {
        id: id.into(),
        title: title.into(),
        text: text.into(),
        act: act.into(),
        deletes: false,
        for_good: false,
        careful: false,
        files: vec![],
        note: None,
        off: None,
        yes: Box::new(yes),
        no: Box::new(no),
    }
}

// Has the keys scroll a text that nothing in it takes the focus for, while `on` says so.
pub(crate) fn scroll_on_keys<E: InteractiveElement>(
    el: E,
    scroll: &ScrollHandle,
    on: impl Fn(&Window) -> bool + 'static,
) -> E {
    let scroll = scroll.clone();
    el.on_key_down(move |e, window, cx| {
        let key = match e.keystroke.key.as_str() {
            "up" => Scroll::Up,
            "down" => Scroll::Down,
            "pageup" => Scroll::PageUp,
            "pagedown" => Scroll::PageDown,
            "home" => Scroll::Start,
            "end" => Scroll::End,
            _ => return,
        };
        if !e.keystroke.modifiers.modified() && scroll.max_offset().y > Pixels::ZERO && on(window) {
            scroll_by(key, &scroll, window);
            cx.stop_propagation();
        }
    })
}

// A line at the end of a scroll area while more of it lies below. It stands in what follows the area after `gap`, in a card
// with a padding of `SPACE_16`.
pub(crate) fn more_below(scroll: &ScrollHandle, gap: Pixels, c: &Colors) -> impl IntoElement {
    let (scroll, color) = (scroll.clone(), c.border);
    canvas(
        |_, _, _| (),
        move |line, (), window, _| {
            if scroll.offset().y - tokens::LINE > -scroll.max_offset().y {
                window.paint_quad(fill(line, color));
            }
        },
    )
    .absolute()
    .top(-gap)
    .left(-tokens::SPACE_16)
    .right(-tokens::SPACE_16)
    .h(tokens::LINE)
}

fn scroll_by(key: Scroll, scroll: &ScrollHandle, window: &mut Window) {
    let (at, end) = (scroll.offset(), -scroll.max_offset().y);
    let page = (scroll.bounds().size.height - tokens::SPACE_24).max(tokens::SPACE_24);
    let to = match key {
        Scroll::Up => at.y + tokens::SPACE_40,
        Scroll::Down => at.y - tokens::SPACE_40,
        Scroll::PageUp => at.y + page,
        Scroll::PageDown => at.y - page,
        Scroll::Start => Pixels::ZERO,
        Scroll::End => end,
    };
    scroll.set_offset(point(at.x, to.clamp(end, Pixels::ZERO)));
    window.refresh();
}

struct Held {
    layer: Entity<Layer>,
    cancel: FocusHandle,
    act: FocusHandle,
    scroll: ScrollHandle,
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let held = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            let dialog = cx.focus_handle();
            let layer = cx.new(|cx| Layer::opened(dialog.clone(), window, cx));
            dialog.focus(window, cx);
            Held {
                layer,
                cancel: cx.focus_handle(),
                act: cx.focus_handle(),
                scroll: ScrollHandle::new(),
            }
        });
        let held = held.read(cx);
        let (layer, cancel, act) = (held.layer.clone(), held.cancel.clone(), held.act.clone());
        let scroll = held.scroll.clone();
        let dialog = layer.read(cx).focus.clone();
        let rest_of_click = layer.read(cx).rest_of_click();
        // The focus goes back first, so an answer may move it on.
        let then = |act: Act| -> Then {
            let layer = layer.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                layer.update(cx, |layer, cx| layer.give_back(window, cx));
                act(&ClickEvent::default(), window, cx);
            })
        };
        let (yes, no) = (then(self.yes), then(self.no));
        let (for_good, careful) = (self.for_good, self.careful || self.deletes);
        let deletes = self.deletes;
        let acts = !self.act.is_empty();
        let focus = c.focus;
        let (fill, ink) = if deletes {
            (c.err_fill, c.on_err_fill)
        } else {
            (c.primary, c.on_primary)
        };
        let buttons = div()
            .relative()
            .child(more_below(&scroll, tokens::SPACE_6, &c))
            .flex()
            .flex_wrap()
            .flex_none()
            .justify_end()
            .gap(tokens::SPACE_8)
            .pt(tokens::SPACE_12)
            .child(
                kit::capsule("dialog-cancel", hooks().strings.cancel, &c)
                    .debug_selector(|| "question-cancel".into())
                    .track_focus(&cancel)
                    .map(|d| {
                        if !for_good {
                            return d.focus_visible(move |d| d.border_color(focus));
                        }
                        d.bg(c.primary)
                            .border_color(c.primary)
                            .text_color(c.on_primary)
                            .focus_visible(kit::ring_inside(c.primary, c.on_primary))
                    })
                    .on_click({
                        let no = no.clone();
                        move |_, window, cx| no(window, cx)
                    }),
            )
            .children(self.off.map(|label| Button::new("dialog-off", label).disabled(true)))
            .when(acts, |d| {
                d.child(
                    div()
                        .id("dialog-act")
                        .debug_selector(|| "question-act".into())
                        .role(Role::Button)
                        .aria_label(self.act.clone())
                        .track_focus(&act)
                        .flex()
                        .flex_none()
                        .items_center()
                        // A long name takes more lines, because it says what will happen.
                        .max_w_full()
                        .min_h(tokens::H_CONTROL)
                        .px(tokens::SPACE_12)
                        .py(tokens::SPACE_2)
                        .rounded(tokens::R_CONTROL)
                        .border_1()
                        .text_size(tokens::TEXT_SMALL)
                        .font_weight(FontWeight::MEDIUM)
                        .cursor_pointer()
                        .map(|d| {
                            if for_good {
                                return d
                                    .border_color(c.border_card)
                                    .text_color(c.err)
                                    .hover(|d| d.bg(c.list_hover))
                                    .active(pressed(c.list_hover, &c))
                                    .focus_visible(move |d| d.border_color(focus));
                            }
                            d.border_color(fill)
                                .bg(fill)
                                .text_color(ink)
                                .hover(|d| d.opacity(0.9))
                                .active(pressed_filled(fill, ink, &c))
                                .focus_visible(kit::ring_inside(fill, ink))
                        })
                        .child(div().min_w_0().child(self.act))
                        .on_click({
                            let yes = yes.clone();
                            move |_, window, cx| yes(window, cx)
                        }),
                )
            });
        let (title, text) = (self.title.clone(), self.text.clone());
        let size = window.viewport_size();
        // The title scrolls too, so that a long one leaves room for the buttons.
        let words = div()
            .id("words")
            .debug_selector(|| "question-words".into())
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(tokens::SPACE_6)
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .child(
                div()
                    .flex_none()
                    .text_size(tokens::TEXT_TITLE)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.fg_strong)
                    .child(self.title),
            )
            .child(
                div()
                    .debug_selector(|| "question-text".into())
                    .flex_none()
                    .text_size(tokens::TEXT_BODY)
                    .text_color(c.fg)
                    .child(self.text),
            )
            .when(!self.files.is_empty(), |d| d.child(files(self.files, &c)))
            .children(self.note.map(|note| {
                div()
                    .flex_none()
                    .text_size(tokens::TEXT_SMALL)
                    .text_color(c.fg_muted)
                    .child(note)
            }));
        let card = div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_6)
            .w(WIDTH)
            .max_w(size.width)
            .max_h(size.height - tokens::SPACE_24 * 2.)
            .p(tokens::SPACE_16)
            .rounded(tokens::R_DIALOG)
            .border_1()
            .border_color(c.border_strong)
            .bg(c.surf_overlay)
            .shadow_lg()
            .child(rest_of_click)
            .child(beside({
                let no = no.clone();
                move |window, cx| no(window, cx)
            }))
            .child(words)
            .child(buttons);
        let (on_cancel, on_act) = (cancel.clone(), act.clone());
        let escape = no.clone();
        let asked = dialog.clone();
        let layer = div()
            .id(self.id)
            .role(Role::AlertDialog)
            .aria_label(title)
            .aria_description(text)
            .key_context(CONTEXT)
            .track_focus(&dialog)
            // Before its buttons, which would click too when the key is let go.
            .capture_key_down(move |e, window, cx| {
                let key = &e.keystroke;
                if repeats(e, window) {
                    // Of the press that opened it.
                    cx.stop_propagation();
                } else if key.key == "enter" && !key.modifiers.modified() {
                    cx.stop_propagation();
                    asked.dispatch_action(&Answer, window, cx);
                } else if key.key == "escape" && !key.modifiers.modified() {
                    cx.stop_propagation();
                    asked.dispatch_action(&Dismiss, window, cx);
                }
            })
            .on_action(move |_: &Answer, window, cx| {
                let on_act = on_act.is_focused(window);
                if on_cancel.is_focused(window) || for_good && !on_act {
                    no(window, cx);
                } else if acts && (!careful || on_act) {
                    yes(window, cx);
                }
            })
            .on_action(move |_: &Dismiss, window, cx| escape(window, cx))
            .on_action(move |_: &NextButton, window, cx| {
                let next = if acts && cancel.is_focused(window) {
                    &act
                } else {
                    &cancel
                };
                next.focus(window, cx);
            })
            .on_action(move |key: &Scroll, window, _| scroll_by(*key, &scroll, window))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .w(size.width)
            .h(size.height)
            .font_weight(FontWeight::NORMAL)
            .whitespace_normal()
            .bg(c.scrim)
            .child(card);
        deferred(anchored().position(point(px(0.), px(0.))).child(layer)).with_priority(2)
    }
}

fn files(names: Vec<SharedString>, c: &Colors) -> impl IntoElement {
    let row = |name: SharedString| {
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(tokens::SPACE_8)
            .h(tokens::H_NAV)
            .text_size(tokens::TEXT_SMALL)
            .text_color(c.fg)
            .child(file_mark(&name, c))
            .child(kit::cut(name))
    };
    div()
        .id("dialog-files")
        .flex()
        .flex_none()
        .flex_col()
        // Half a file more shows that there are others.
        .max_h(tokens::H_NAV * 8.5)
        .overflow_y_scroll()
        .children(names.into_iter().map(row))
}

#[cfg(test)]
mod tests {
    use gpui_kit::prelude::*;
    use gpui_kit::{Context, FocusHandle, IntoElement, Render, TestAppContext, Window, WindowAppearance, div};

    use super::dialog;
    use crate::{Mode, Theme};

    struct Page {
        field: FocusHandle,
        deletes: bool,
        asks: bool,
        said: Vec<&'static str>,
    }

    impl Page {
        fn say(&mut self, word: &'static str, cx: &mut Context<Self>) {
            self.said.push(word);
            self.asks = false;
            cx.notify();
        }
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let ask = self.asks.then(|| {
                let yes = cx.listener(|p: &mut Self, _, _, cx| p.say("yes", cx));
                let no = cx.listener(|p: &mut Self, _, _, cx| p.say("no", cx));
                let d = dialog("ask", "Delete it?", "It is gone after this.", "Delete", yes, no);
                if self.deletes { d.deletes() } else { d }
            });
            div()
                .size_full()
                .child(div().track_focus(&self.field).child("Field"))
                .children(ask)
        }
    }

    #[gpui_kit::test]
    fn enter_answers_unless_it_deletes(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
            Theme::follow(Mode::Dark, WindowAppearance::Dark, cx);
        });
        let cases: [(bool, &str, &[&str]); 6] = [
            (false, "enter", &["yes"]),
            (false, "escape", &["no"]),
            (true, "enter", &[]),
            (true, "enter escape", &["no"]),
            // Cancel is the first button Tab goes to.
            (true, "tab enter", &["no"]),
            (true, "tab tab enter", &["yes"]),
        ];
        for (deletes, keys, said) in cases {
            let (page, cx) = cx.add_window_view(|window, cx| {
                let field = cx.focus_handle();
                field.focus(window, cx);
                Page {
                    field,
                    deletes,
                    asks: true,
                    said: vec![],
                }
            });
            cx.run_until_parked();
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
            page.read_with(cx, |p, _| assert_eq!(p.said, said, "{keys}"));
            let back = cx.update(|window, cx| page.read(cx).field.is_focused(window));
            assert_eq!(back, !said.is_empty(), "{keys}");
        }
    }
}
