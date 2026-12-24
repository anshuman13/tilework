// Enter, Space and Escape act once for each press. The system repeats a key that is held, and by then the focus can be on
// something else, such as a question that the first one opened. The arrows and the keys that type go on repeating.
//
// Only a key event says whether it is a repeat, and a key binding does not pass that on. So the bindings of gpui-kit that
// open, choose or close are off inside a part that is `once`, which hears the key itself and does what they did.
use gpui_kit::base::actions::{Cancel, Confirm};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{days, dialog, keys, overlay, palette};

const CONTEXT: &str = "OnePress";
const POPOVER: &str = "Popover";
const CONTENT: &str = "PopoverContent";
const INPUT: &str = "Input";

// The contexts of gpui-kit where Enter opens or chooses.
const CHOOSE: [&str; 7] = [
    "PopupMenu",
    "List",
    "Command",
    "Select",
    "Combobox",
    "DatePicker",
    POPOVER,
];
// The same for Space.
const CHOOSE_BY_SPACE: [&str; 2] = ["Select", POPOVER];
// Where Escape closes what is around other layers. Elsewhere gpui-kit keeps it, so that an app gets the one that a closed
// select leaves.
const CLOSE: [&str; 3] = [CONTENT, "Command", palette::CONTEXT];
// What is in these has Enter and Space for itself.
const OWN: [&str; 5] = [keys::CONTROL, CONTENT, days::CONTEXT, dialog::CONTEXT, overlay::CONTEXT];

// Before the parts that bind these keys to something of their own in the same contexts.
pub(crate) fn init(cx: &mut App) {
    let off = |key: &'static str, context: &str| {
        let but = if key == "space" { " && !Input" } else { "" };
        [
            format!("{CONTEXT} > {context}{but}"),
            format!("{CONTEXT} && {context}{but}"),
        ]
        .map(|context| KeyBinding::new(key, NoAction {}, Some(&context)))
    };
    cx.bind_keys(CHOOSE.iter().flat_map(|context| off("enter", context)));
    cx.bind_keys(CHOOSE_BY_SPACE.iter().flat_map(|context| off("space", context)));
    cx.bind_keys(CLOSE.iter().flat_map(|context| off("escape", context)));
    // A closed select in a popover would pass the Escape on to it.
    cx.bind_keys(CHOOSE.map(|context| {
        let inside = format!("{CONTEXT} > {CONTENT} > {context}");
        KeyBinding::new("escape", NoAction {}, Some(&inside))
    }));
}

// Whether it is one of the keys that act once.
fn acts(key: &Keystroke) -> bool {
    !key.modifiers.modified() && matches!(key.key.as_str(), "enter" | "space" | "escape")
}

// The key goes on being held. What it types is not meant.
pub(crate) fn repeats(event: &KeyDownEvent, window: &Window) -> bool {
    let types = || window.context_stack().iter().any(|part| part.contains(INPUT));
    event.is_held && acts(&event.keystroke) && !(event.keystroke.key == "space" && types())
}

// What gpui-kit binds the key to where the focus is, inside a part that is `once`.
fn bound(key: &Keystroke, window: &Window) -> Option<Box<dyn Action>> {
    if !acts(key) {
        return None;
    }
    let stack = window.context_stack();
    let around = stack.iter().position(|part| part.contains(CONTEXT))?;
    let inner = stack[around..].iter().rev();
    let has = |part: &KeyContext, names: &[&str]| names.iter().any(|name| part.contains(name));
    let (does, stops): (&[&str], &[&str]) = match key.key.as_str() {
        "enter" => (&CHOOSE, &OWN),
        "space" => (&CHOOSE_BY_SPACE, &OWN),
        _ => (&CLOSE, &[dialog::CONTEXT, overlay::CONTEXT]),
    };
    for part in inner {
        if has(part, stops) || (key.key == "space" && part.contains(INPUT)) {
            return None;
        }
        if has(part, does) {
            return Some(if key.key == "escape" {
                Box::new(Cancel)
            } else {
                Box::new(Confirm { secondary: false })
            });
        }
    }
    None
}

// Has the menu, list or popover of gpui-kit in `part`, or `part` itself, open, choose and close only for a new press.
// `context` is what else `part` is.
pub(crate) fn once<E: InteractiveElement>(part: E, context: &'static str) -> E {
    let mut own = KeyContext::default();
    own.add(CONTEXT);
    if !context.is_empty() {
        own.add(context);
    }
    // Before the controls in it, which would click when the key is let go.
    part.key_context(own).capture_key_down(|event, window, cx| {
        let Some(action) = bound(&event.keystroke, window) else {
            return;
        };
        if event.is_held {
            cx.stop_propagation();
        } else if let Some(focus) = window.focused(cx) {
            // It says whether the key goes on.
            focus.dispatch_action(action.as_ref(), window, cx);
        }
    })
}

// Has `control` click only for a key that was pressed while it had the focus. gpui clicks when Enter or Space is let go,
// also when the focus came while the key was held.
pub(crate) fn pressed_here<E: InteractiveElement>(control: E) -> E {
    control.capture_key_down(|event, window, _| {
        if repeats(event, window) {
            window.prevent_default();
        }
    })
}
