// All commands of an app behind one key.
use std::fmt;
use std::rc::Rc;

use gpui_kit::base::FocusTrapElement;
use gpui_kit::base::actions::Cancel;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Icon, IconName, IndexPath, Theme as Base, command as base};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::held::once;
use crate::hooks::hooks;
use crate::kit::icon;
use crate::layer::Layer;
use crate::mark::{kbd, kbd_each};
use crate::press::pressed;
use crate::said::{said, tell};
use crate::theme::Theme;
use crate::tokens;

pub(crate) const CONTEXT: &str = "CommandPalette";

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

// Under what opens from it, which gpui-kit draws at 100.
const LAYER: usize = 2;
const WIDTH: Pixels = px(560.);
const MOST_H: Pixels = px(360.);

// One that says what its commands act on: its width, the height of its field and of a command, and what is under each.
const ABOUT_W: Pixels = px(720.);
const FIELD_H: Pixels = px(52.);
const ROW_H: Pixels = px(42.);
const UNDER: Pixels = tokens::SPACE_4;
// From the edge to a command, and in it to its icon.
const EDGE: Pixels = tokens::SPACE_6;
const LEAD: Pixels = tokens::SPACE_12;
const GAP: Pixels = px(9.);
const CHIP_H: Pixels = px(22.);
// What gpui-kit leaves around its rows and in them.
const BASE_EDGE: Pixels = px(4.);
const BASE_PAD: Point<Pixels> = point(px(8.), px(6.));

actions!(
    tilework,
    [
        /// Backspace in the empty field of a palette: takes away what its commands act on.
        DropAbout
    ]
);

pub(crate) fn init(cx: &mut App) {
    // After that of the field, which gets the key when this passes it on.
    let context = format!("{CONTEXT} > Input");
    cx.bind_keys([KeyBinding::new("backspace", DropAbout, Some(&context))]);
}

/// Something to do or to go to, in a [`CommandPalette`].
#[derive(Clone)]
#[must_use]
pub struct Command {
    label: SharedString,
    icon: SharedString,
    mark: Option<Hsla>,
    group: SharedString,
    keys: Option<&'static str>,
    words: Vec<SharedString>,
    act: Act,
}

impl fmt::Debug for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Command")
            .field("label", &self.label)
            .field("group", &self.group)
            .finish_non_exhaustive()
    }
}

impl Command {
    /// A command with a codicon, or none when `icon` is empty. `act` runs after the palette is closed.
    pub fn new(
        label: impl Into<SharedString>,
        icon: impl Into<SharedString>,
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            icon: icon.into(),
            mark: None,
            group: SharedString::default(),
            keys: None,
            words: vec![],
            act: Rc::new(act),
        }
    }

    /// Gives its icon a colour of its own, such as that of the state it sets.
    pub fn mark(mut self, color: Hsla) -> Self {
        self.mark = Some(color);
        self
    }

    /// The heading above it. Commands of one group are listed together, where the first of them is.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = group.into();
        self
    }

    /// The keys that do the same, such as "secondary-n", as [`kbd`](crate::kbd) takes them. Bind them in the app.
    pub fn keys(mut self, keys: &'static str) -> Self {
        self.keys = Some(keys);
        self
    }

    /// Other words people look for it with.
    pub fn words<W: Into<SharedString>>(mut self, words: impl IntoIterator<Item = W>) -> Self {
        self.words = words.into_iter().map(Into::into).collect();
        self
    }

    // Whether these letters, in lower case, are in its name or its other words.
    fn fits(&self, typed: &str) -> bool {
        let mut names = std::iter::once(&self.label).chain(&self.words);
        names.any(|name| name.to_lowercase().contains(typed))
    }

    // `tall` is the look of one in a palette that says what it acts on.
    fn item(&self, tall: bool) -> base::CommandItem {
        let Self {
            label,
            icon: name,
            mark,
            group,
            keys,
            ..
        } = self.clone();
        base::CommandItem::new().label(self.label.clone()).child(move |_, cx| {
            let c = Theme::of(cx).c;
            let size = if tall { tokens::ICON } else { tokens::ICON_ROW };
            div()
                .relative()
                .flex()
                .items_center()
                .w_full()
                .gap(tokens::SPACE_8)
                .when(tall, |d| {
                    d.h(ROW_H + UNDER - BASE_PAD.y * 2.)
                        .pb(UNDER)
                        .px(EDGE + LEAD - BASE_EDGE - BASE_PAD.x)
                        .gap(GAP)
                        .text_size(tokens::TEXT_SMALL)
                        .child(ground())
                })
                .when(!name.is_empty(), |d| {
                    d.child(icon(&name, size, mark.unwrap_or(c.fg_muted)))
                })
                .child(div().flex_1().min_w_0().child(label.clone()))
                .children(keys.map(|keys| if tall { kbd_each(keys, &c) } else { kbd(keys, &c) }))
                // gpui-kit names the row, and leaves the heading over it out of the accessibility tree.
                .when(!group.is_empty(), |d| {
                    let group = div().id("group").role(Role::Label).aria_value(group.clone());
                    d.child(group.absolute().size_0())
                })
        })
    }
}

// gpui-kit fills the whole row of the marked command, and has no space between two. This puts a lower one over it, on the
// ground of the palette. The colour of the text is the only sign that the command is marked.
fn ground() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |row, (), window, cx| {
            let t = Base::global(cx);
            window.paint_quad(fill(row, t.popover));
            if window.text_style().color == t.accent_foreground {
                let side = point(EDGE - BASE_EDGE, px(0.));
                let bounds = Bounds::from_corners(row.origin + side, row.bottom_right() - side - point(px(0.), UNDER));
                window.paint_quad(fill(bounds, t.tokens.accent.background).corner_radii(tokens::R_CONTROL));
            }
        },
    )
    .absolute()
    .top(-BASE_PAD.y)
    .bottom(-BASE_PAD.y)
    .left(-BASE_PAD.x)
    .right(-BASE_PAD.x)
}

/// Finds and runs any command of the app by typing a part of its name. Draw it with `children` for as long as it is open:
/// it takes the focus, keeps Tab inside, gives the focus back when it is gone, and starts empty each time. In a low window
/// its list is shorter and scrolls. With [`about`](Self::about) it is for the things that are picked.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// CommandPalette::new("commands", |_, _| println!("closed"))
///     .command(Command::new("New trip", "add", |_, _| println!("new")).group("Trips").keys("secondary-n"))
///     .command(Command::new("Settings", "settings-gear", |_, _| println!("settings")).group("App"))
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct CommandPalette {
    id: SharedString,
    hint: Option<SharedString>,
    about: Option<(SharedString, Act)>,
    commands: Vec<Command>,
    close: Act,
}

impl fmt::Debug for CommandPalette {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommandPalette")
            .field("id", &self.id)
            .field("commands", &self.commands)
            .finish_non_exhaustive()
    }
}

impl CommandPalette {
    /// An empty palette. `close` runs when the user leaves it or picks a command: stop drawing it then.
    pub fn new(id: impl Into<SharedString>, close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self {
            id: id.into(),
            hint: None,
            about: None,
            commands: vec![],
            close: Rc::new(close),
        }
    }

    /// What the field says before anything is typed.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.hint = Some(text.into());
        self
    }

    /// Says over the field what the commands act on, such as "2 trips", and makes the palette wider and its commands higher.
    /// `remove` runs when the user presses this text or Backspace in the empty field: draw the palette without it then, with
    /// the commands for no trips.
    pub fn about(mut self, text: impl Into<SharedString>, remove: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.about = Some((text.into(), Rc::new(remove)));
        self
    }

    /// One more command.
    pub fn command(mut self, command: Command) -> Self {
        self.commands.push(command);
        self
    }

    /// Several more commands.
    pub fn commands(mut self, commands: impl IntoIterator<Item = Command>) -> Self {
        self.commands.extend(commands);
        self
    }
}

// The commands by group, both in the order they came.
fn grouped(commands: Vec<Command>) -> Vec<(SharedString, Vec<Command>)> {
    let mut groups: Vec<(SharedString, Vec<Command>)> = vec![];
    for command in commands {
        match groups.iter_mut().find(|(name, _)| *name == command.group) {
            Some((_, group)) => group.push(command),
            None => groups.push((command.group.clone(), vec![command])),
        }
    }
    groups
}

// What a palette keeps while it is open.
struct Open {
    list: Entity<base::CommandState>,
    words: Entity<InputState>,
    focus: FocusHandle,
    layer: Entity<Layer>,
    hint: SharedString,
    typed: SharedString,
    // Backspace was let go since the last letter went, so one that is held to empty the field stops there.
    let_go: bool,
}

impl Open {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let layer = cx.new(|cx| Layer::opened(focus.clone(), window, cx));
        let words = cx.new(|cx| InputState::new(window, cx));
        words.focus_handle(cx).focus(window, cx);
        cx.observe_in(&words, window, |open, words, window, cx| {
            let typed = words.read(cx).value();
            if typed != open.typed {
                open.typed = typed;
                open.let_go = false;
                // The first of those that fit is marked.
                open.list.update(cx, |list, cx| {
                    list.set_selected_index(Some(IndexPath::default()), window, cx);
                });
                cx.notify();
            }
        })
        .detach();
        Self {
            list: cx.new(|cx| base::CommandState::new(window, cx)),
            words,
            focus,
            layer,
            hint: SharedString::default(),
            typed: SharedString::default(),
            let_go: true,
        }
    }
}

// The text that says what the commands act on.
fn chip(text: SharedString, remove: Act, c: &Colors) -> impl IntoElement {
    div()
        .id("about")
        .role(Role::Button)
        .aria_label((hooks().strings.remove)(&text))
        .flex()
        .flex_none()
        .items_center()
        .gap(tokens::SPACE_4)
        .h(CHIP_H)
        .px(tokens::SPACE_6)
        .rounded(tokens::R_CONTROL)
        .bg(c.list_focus_selected)
        .text_size(tokens::TEXT_META)
        .text_color(c.fg)
        .cursor_pointer()
        .active(pressed(c.list_focus_selected, c))
        .child(text)
        .child(icon("backspace", tokens::ICON, c.fg_muted))
        .on_click(move |_, window, cx| remove(window, cx))
}

impl RenderOnce for CommandPalette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let strings = hooks().strings;
        let open = window.use_keyed_state(self.id.clone(), cx, Open::new);
        let (state, words, focus, layer) = {
            let open = open.read(cx);
            (
                open.list.clone(),
                open.words.clone(),
                open.focus.clone(),
                open.layer.clone(),
            )
        };
        let rest_of_click = layer.read(cx).rest_of_click();
        let hint = self.hint.unwrap_or_else(|| strings.find_command.into());
        open.update(cx, |open, cx| {
            if open.hint != hint {
                open.hint = hint.clone();
                open.words
                    .update(cx, |words, cx| words.set_placeholder(hint.clone(), window, cx));
            }
        });
        let tall = self.about.is_some();
        let typed = words.read(cx).value().to_lowercase();
        let fits = self.commands.into_iter().filter(|command| command.fits(&typed));
        let groups = grouped(fits.collect());
        let drop = self.about.as_ref().map(|(_, remove)| remove.clone());
        let about = self.about;
        let mut list = base::Command::new(&state)
            .bordered(false)
            // Its own field has a look that cannot be changed, so ours stands in its header.
            .searchable(false)
            .max_h(MOST_H)
            .empty(move |_, _, cx| {
                let c = Theme::of(cx).c;
                div()
                    .p(tokens::SPACE_24)
                    .text_center()
                    .text_color(c.fg_muted)
                    .child(said(strings.no_command))
            })
            .header(move |state, _, cx| {
                let c = Theme::of(cx).c;
                let count = match state.matched_count() {
                    0 => strings.no_command.to_owned(),
                    n => (strings.commands)(n),
                };
                let field = Input::new(&words).appearance(false).p_0().aria_label(hint.clone());
                let field = if tall {
                    field.text_size(tokens::TEXT_SMALL)
                } else {
                    field.prefix(Icon::new(IconName::Search).text_color(c.fg_muted))
                };
                let row = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .px(if tall { EDGE + LEAD } else { tokens::SPACE_12 })
                    .when(tall, |d| d.h(FIELD_H))
                    .when(!tall, |d| d.border_b_1().border_color(c.border))
                    .child(field);
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .children(about.clone().map(|(text, remove)| {
                        div()
                            .flex()
                            .pt(tokens::SPACE_12)
                            .px(EDGE + tokens::SPACE_8)
                            .child(chip(text, remove, &c))
                    }))
                    .child(row)
                    // It takes no room.
                    .child(tell("count", count))
            });
        for (name, commands) in &groups {
            let items = commands.iter().map(|command| command.item(tall));
            let group = base::CommandGroup::new().items(items);
            list = list.group(if name.is_empty() {
                group
            } else {
                group.label(name.clone())
            });
        }
        let (close, leave, beside) = (self.close.clone(), self.close.clone(), self.close);
        let list = list.on_confirm(move |at, window, cx| {
            let command = groups.get(at.section).and_then(|(_, group)| group.get(at.row));
            close(window, cx);
            if let Some(command) = command {
                (command.act)(window, cx);
            }
        });
        let size = window.viewport_size();
        // High up, so that the list keeps its place while it gets shorter.
        let top = size.height * 0.12;
        // Of the field and the list together. The list gives way.
        let list = Styled::max_h(list, size.height - top - tokens::SPACE_24 - tokens::LINE * 2.)
            // The round corners are those of the card.
            .bg(transparent_black());
        let card = div()
            .debug_selector(|| "palette-card".into())
            .w(if tall { ABOUT_W } else { WIDTH })
            .max_w(size.width - tokens::SPACE_24 * 2.)
            .rounded(tokens::R_DIALOG)
            .border_1()
            .border_color(c.border_strong)
            .bg(c.surf_overlay)
            .shadow_lg()
            .overflow_hidden()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(list);
        let layer = once(div(), CONTEXT)
            .id(self.id.clone())
            .role(Role::Dialog)
            .aria_label(strings.find_command)
            // It empties the field first. It stops here, so that a dialog around this stays open.
            .on_action({
                let words = open.read(cx).words.clone();
                move |_: &Cancel, window, cx| {
                    if words.read(cx).value().is_empty() {
                        leave(window, cx);
                    } else {
                        words.update(cx, |words, cx| words.set_value("", window, cx));
                    }
                }
            })
            .on_key_up({
                let open = open.clone();
                move |_, _, cx| open.update(cx, |open, _| open.let_go = true)
            })
            .on_action(move |_: &DropAbout, window, cx| {
                let empty = open.read(cx).words.read(cx).value().is_empty();
                match &drop {
                    Some(drop) if empty => {
                        if open.read(cx).let_go {
                            drop(window, cx);
                        }
                    }
                    _ => cx.propagate(),
                }
            })
            .occlude()
            .on_mouse_down(MouseButton::Left, move |e, window, cx| {
                if e.click_count < 2 {
                    beside(window, cx);
                }
            })
            .flex()
            .items_start()
            .justify_center()
            .pt(top)
            .w(size.width)
            .h(size.height)
            .text_size(tokens::TEXT_BODY)
            .text_color(c.fg)
            // The picked rows show beside it.
            .when(!tall, |d| d.bg(c.scrim))
            .child(rest_of_click)
            .child(card)
            .focus_trap(self.id, &focus);
        deferred(anchored().position(point(Pixels::ZERO, Pixels::ZERO)).child(layer)).with_priority(LAYER)
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn commands_of_a_group_stand_together() {
        let command = |label: &'static str, group: &'static str| Command::new(label, "", |_, _| {}).group(group);
        let groups = grouped(vec![command("a", "One"), command("b", "Two"), command("c", "One")]);
        let shown: Vec<_> = groups
            .iter()
            .map(|(name, group)| {
                (
                    name.as_ref(),
                    group.iter().map(|c| c.label.as_ref()).collect::<Vec<_>>(),
                )
            })
            .collect();
        assert_eq!(shown, [("One", vec!["a", "c"]), ("Two", vec!["b"])]);
    }
}
