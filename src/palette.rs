// All commands of an app behind one key.
use std::fmt;
use std::rc::Rc;

use gpui_kit::base::FocusTrapElement;
use gpui_kit::base::actions::Cancel;
use gpui_kit::component::command as base;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::hooks::hooks;
use crate::kit::icon;
use crate::layer::Layer;
use crate::mark::kbd;
use crate::said::{said, tell};
use crate::theme::Theme;
use crate::tokens;

const CONTEXT: &str = "CommandPalette";

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

// Under what opens from it, which gpui-kit draws at 100.
const LAYER: usize = 2;
const WIDTH: Pixels = px(560.);

pub(crate) fn init(cx: &mut App) {
    // gpui-kit binds it only for the field and the list.
    cx.bind_keys([KeyBinding::new("escape", Cancel, Some(CONTEXT))]);
}

/// Something to do or to go to, in a [`CommandPalette`].
#[derive(Clone)]
#[must_use]
pub struct Command {
    label: SharedString,
    icon: SharedString,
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
            group: SharedString::default(),
            keys: None,
            words: vec![],
            act: Rc::new(act),
        }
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

    fn item(&self) -> base::CommandItem {
        let Self {
            label,
            icon: name,
            group,
            keys,
            ..
        } = self.clone();
        base::CommandItem::new()
            .label(self.label.clone())
            .keywords(self.words.clone())
            .child(move |_, cx| {
                let c = Theme::of(cx).c;
                div()
                    .flex()
                    .items_center()
                    .w_full()
                    .gap(tokens::SPACE_8)
                    .when(!name.is_empty(), |d| d.child(icon(&name, px(16.), c.fg_muted)))
                    .child(div().flex_1().min_w_0().child(label.clone()))
                    .children(keys.map(|keys| kbd(keys, &c)))
                    // gpui-kit names the row, and leaves the heading over it out of the accessibility tree.
                    .when(!group.is_empty(), |d| {
                        let group = div().id("group").role(Role::Label).aria_value(group.clone());
                        d.child(group.absolute().size_0())
                    })
            })
    }
}

/// Finds and runs any command of the app by typing a part of its name. Draw it with `children` for as long as it is open:
/// it takes the focus, keeps Tab inside, gives the focus back when it is gone, and starts empty each time. In a low window
/// its list is shorter and scrolls.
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
            commands: vec![],
            close: Rc::new(close),
        }
    }

    /// What the field says before anything is typed.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.hint = Some(text.into());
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

impl RenderOnce for CommandPalette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let strings = hooks().strings;
        let open = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            let focus = cx.focus_handle();
            let layer = cx.new(|cx| Layer::opened(focus.clone(), window, cx));
            let state = cx.new(|cx| base::CommandState::new(window, cx));
            state.update(cx, |state, cx| state.focus(window, cx));
            (state, focus, layer)
        });
        let (state, focus, layer) = open.read(cx).clone();
        let rest_of_click = layer.read(cx).rest_of_click();
        let groups = grouped(self.commands);
        let mut list = base::Command::new(&state)
            .bordered(false)
            .placeholder(self.hint.unwrap_or_else(|| strings.find_command.into()))
            .max_h(px(360.))
            .empty(move |_, _, cx| {
                let c = Theme::of(cx).c;
                div()
                    .p(tokens::SPACE_24)
                    .text_center()
                    .text_color(c.fg_muted)
                    .child(said(strings.no_command))
            })
            // Drawn anew at every letter, which the app is not. It takes no room.
            .header(move |state, _, _| {
                let words = match state.matched_count() {
                    0 => strings.no_command.to_owned(),
                    n => (strings.commands)(n),
                };
                tell("count", words)
            });
        for (name, commands) in &groups {
            let group = base::CommandGroup::new().items(commands.iter().map(Command::item));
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
        let list = Styled::max_h(list, size.height - top - tokens::SPACE_24 - tokens::LINE * 2.);
        let card = div()
            .debug_selector(|| "palette-card".into())
            .w(WIDTH)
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
        let layer = div()
            .id(self.id.clone())
            .role(Role::Dialog)
            .aria_label(strings.find_command)
            .key_context(CONTEXT)
            // gpui-kit passes it on once the field is empty. It stops here, so that a dialog around this stays open.
            .on_action(move |_: &Cancel, window, cx| leave(window, cx))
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
            .bg(c.surf_bg.opacity(0.6))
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
