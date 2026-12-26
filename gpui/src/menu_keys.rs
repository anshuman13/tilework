// The keys of an open menu that gpui-kit does not have: Tab, Home, End and letters.
use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::actions::{Cancel, SelectDown, SelectUp};
use gpui_kit::component::menu::PopupMenu;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::held::once;
use crate::keys::tab_from;
use crate::layer::rest_of_click;
use crate::letters::{Letters, find};
use crate::menu::{Entry, Looks, MOST_H, Room, filled, looks};

actions!(
    tilework,
    [
        /// Tab in a menu: closes it and goes on from its button.
        LeaveMenu,
        /// Shift and Tab in a menu: closes it and goes back from its button.
        LeaveMenuBack
    ]
);

// The key context of gpui-kit's menu.
const CONTEXT: &str = "PopupMenu";

pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", LeaveMenu, Some(CONTEXT)),
        KeyBinding::new("shift-tab", LeaveMenuBack, Some(CONTEXT)),
    ]);
}

#[derive(Clone, Copy, Default)]
enum Marked {
    #[default]
    None,
    Entry(usize),
    // The pointer has moved and may have marked another one.
    Unknown,
}

// gpui-kit does not tell which entry is marked, so this counts along.
#[derive(Default)]
struct Open {
    menu: Option<WeakEntity<PopupMenu>>,
    marked: Marked,
    pointer: Point<Pixels>,
    letters: Letters,
    // What the entries showed as they were filled in last.
    looks: Looks,
    // A click began since it opened.
    clicked: Rc<Cell<bool>>,
}

impl Open {
    fn marked(&mut self, window: &Window) -> Marked {
        if self.pointer != window.mouse_position() {
            self.pointer = window.mouse_position();
            self.marked = Marked::Unknown;
        }
        self.marked
    }

    // As gpui-kit moves for ↑ and ↓, which go round.
    fn step(&mut self, down: bool, len: usize, window: &Window) {
        self.marked = match (self.marked(window), down) {
            (Marked::Unknown, _) => Marked::Unknown,
            (Marked::None, true) => Marked::Entry(0),
            (Marked::None, false) => Marked::Entry(len.saturating_sub(1)),
            (Marked::Entry(at), true) => Marked::Entry(if at + 1 < len { at + 1 } else { 0 }),
            (Marked::Entry(at), false) => Marked::Entry(at.checked_sub(1).unwrap_or(len.saturating_sub(1))),
        };
    }
}

/// How a menu is laid out.
#[derive(Clone, Default)]
pub(crate) struct Shape {
    // Its height from which it scrolls.
    pub(crate) max_h: Option<Pixels>,
    pub(crate) min_w: Option<Pixels>,
    // A name over its entries.
    pub(crate) title: Option<SharedString>,
}

impl Shape {
    pub(crate) fn scrolls() -> Self {
        Self {
            max_h: Some(MOST_H),
            ..Self::default()
        }
    }
}

#[derive(Clone)]
pub(crate) struct MenuKeys {
    open: Entity<Open>,
    clicked: Rc<Cell<bool>>,
    entries: Rc<Vec<Entry>>,
    shape: Shape,
    // The letters around the button, which are those of its menu.
    font: Font,
}

impl MenuKeys {
    pub(crate) fn new(
        id: impl Into<ElementId>,
        entries: Rc<Vec<Entry>>,
        shape: Shape,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let open = window.use_keyed_state(ElementId::from((id.into(), "keys")), cx, |_, _| Open {
            clicked: Rc::new(Cell::new(true)),
            ..Open::default()
        });
        let clicked = open.read(cx).clicked.clone();
        let this = Self {
            open,
            clicked,
            entries,
            shape,
            font: window.text_style().font(),
        };
        this.follow(window, cx);
        this
    }

    // A menu that is open shows the entries of now.
    fn follow(&self, window: &mut Window, cx: &mut App) {
        let now = looks(&self.entries);
        let open = self.open.read(cx);
        if open.menu.as_ref().is_none_or(|menu| menu.upgrade().is_none()) || open.looks == now {
            return;
        }
        let same = open.looks.len() == now.len();
        self.open.update(cx, |open, _| open.looks = now);
        let this = self.clone();
        // Not while the page is drawn, which is when this is found out.
        window.defer(cx, move |window, cx| {
            let marked = this.open.update(cx, |open, _| open.marked(window));
            match (this.menu(window, cx), marked) {
                (Some(menu), Marked::Entry(at)) if same => this.mark(&menu, at, window, cx),
                (Some(menu), _) => {
                    menu.update(cx, |menu, cx| {
                        menu.rebuild(window, cx, |menu, window, cx| this.fill(menu, window, cx))
                    });
                    this.open.update(cx, |open, _| open.marked = Marked::None);
                }
                (None, _) => {}
            }
        });
    }

    fn fill(&self, menu: PopupMenu, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
        let room = Room::new(self.font.clone(), window);
        let Shape { max_h, min_w, title } = &self.shape;
        let menu = match max_h {
            Some(max_h) => menu.max_h(*max_h).scrollable(true),
            None => menu,
        };
        let menu = min_w.iter().fold(menu, |menu, w| menu.min_w(*w));
        let menu = title.iter().fold(menu, |menu, title| menu.label(title.clone()));
        filled(menu, &self.entries, &room, window, cx)
    }

    // Fills a menu that opens.
    pub(crate) fn build(&self, menu: PopupMenu, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
        let this = cx.weak_entity();
        self.clicked.set(false);
        self.open.update(cx, |open, _| {
            *open = Open {
                clicked: self.clicked.clone(),
                menu: Some(this),
                pointer: window.mouse_position(),
                looks: looks(&self.entries),
                ..Open::default()
            };
        });
        self.fill(menu, window, cx)
    }

    // The entries the keys go through.
    fn pickable(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(|e| !e.off)
    }

    // The menu, while it has the focus.
    fn menu(&self, window: &Window, cx: &App) -> Option<Entity<PopupMenu>> {
        let menu = self.open.read(cx).menu.as_ref()?.upgrade()?;
        menu.focus_handle(cx).is_focused(window).then_some(menu)
    }

    fn mark(&self, menu: &Entity<PopupMenu>, to: usize, window: &mut Window, cx: &mut App) {
        // Marks none, and the arrows start at an end.
        menu.update(cx, |menu, cx| {
            menu.rebuild(window, cx, |menu, window, cx| self.fill(menu, window, cx))
        });
        let focus = menu.focus_handle(cx);
        if to + 1 == self.pickable().count() {
            focus.dispatch_action(&SelectUp, window, cx);
        } else {
            for _ in 0..=to {
                focus.dispatch_action(&SelectDown, window, cx);
            }
        }
        self.open.update(cx, |open, _| {
            open.pointer = window.mouse_position();
            open.marked = Marked::Entry(to);
        });
    }

    // Says whether it was a key for the menu.
    fn press(&self, key: &Keystroke, window: &mut Window, cx: &mut App) -> bool {
        let held = key.modifiers;
        if held.control || held.alt || held.platform || held.function || self.pickable().next().is_none() {
            return false;
        }
        let Some(menu) = self.menu(window, cx) else {
            return false;
        };
        let now = cx.background_executor().now();
        let to = match key.key.as_str() {
            "home" if !held.shift => Some(0),
            "end" if !held.shift => Some(self.pickable().count() - 1),
            _ => {
                let names = self.pickable().map(|e| e.label.clone()).enumerate();
                let found = self.open.update(cx, |open, _| {
                    let at = match open.marked(window) {
                        Marked::Entry(at) => Some(at),
                        Marked::None | Marked::Unknown => None,
                    };
                    open.letters.add(key, now).map(|typed| find(names, typed, at))
                });
                let Some(to) = found else { return false };
                to
            }
        };
        if let Some(to) = to {
            self.mark(&menu, to, window, cx);
        }
        true
    }

    // Gives the keys to `part`, which is around the menu. Tab goes on from `button`, or without one from what had the
    // focus before.
    pub(crate) fn on<E: InteractiveElement + ParentElement + FluentBuilder>(
        self,
        part: E,
        button: Option<FocusHandle>,
    ) -> E {
        let leave = |keys: Self, button: Option<FocusHandle>| {
            move |window: &mut Window, cx: &mut App| {
                if let Some(menu) = keys.menu(window, cx) {
                    let menu = menu.focus_handle(cx);
                    if let Some(button) = &button {
                        button.focus(window, cx);
                    }
                    menu.dispatch_action(&Cancel, window, cx);
                    if let Some(from) = window.focused(cx) {
                        tab_from(&from, window, cx);
                    }
                }
                // The Tab of what is around the menu moves the focus.
                cx.propagate();
            }
        };
        let step = |keys: Self, down: bool| {
            move |window: &mut Window, cx: &mut App| {
                // Those of a menu at its side are not counted.
                if keys.menu(window, cx).is_none() {
                    return;
                }
                let len = keys.pickable().count();
                keys.open.update(cx, |open, _| open.step(down, len, window));
            }
        };
        let part = once(part, "").child(rest_of_click(self.clicked.clone()));
        // The second press of a double click does not open again what the first one closed.
        let part = part.when(button.is_some(), |d| {
            d.capture_any_mouse_down(|e, _, cx| {
                if e.click_count > 1 {
                    cx.stop_propagation();
                }
            })
        });
        let (next, back) = (leave(self.clone(), button.clone()), leave(self.clone(), button));
        let (up, down) = (step(self.clone(), false), step(self.clone(), true));
        part.on_action(move |_: &LeaveMenu, window, cx| next(window, cx))
            .on_action(move |_: &LeaveMenuBack, window, cx| back(window, cx))
            .capture_action(move |_: &SelectUp, window, cx| up(window, cx))
            .capture_action(move |_: &SelectDown, window, cx| down(window, cx))
            .on_key_down(move |event, window, cx| {
                if self.press(&event.keystroke, window, cx) {
                    cx.stop_propagation();
                }
            })
    }
}
