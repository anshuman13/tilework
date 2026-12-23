// The tooltip of a button, which shows on the focus from the keyboard too.
use gpui_kit::base::{TOP_PRIORITY, TooltipPositioner};
use gpui_kit::component::ElementExt;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::hooks::hooks;

actions!(
    tilework,
    [
        /// Escape while a button shows its tooltip: hides it and does nothing else.
        HideTip
    ]
);

// The key context of a button while the focus shows its tooltip.
const TIP: &str = "Tip";

pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", HideTip, Some(TIP))]);
}

// The focus of a button, and the tooltip that shows while it came from the keyboard.
struct TipFocus {
    handle: FocusHandle,
    shown: bool,
    // The window lost the focus and the button did not.
    away: bool,
    _watch: [Subscription; 2],
}

impl TipFocus {
    fn new(handle: FocusHandle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let came = cx.on_focus_in(&handle, window, |this, window, cx| {
            let back = std::mem::take(&mut this.away);
            this.show(!back && window.last_input_was_keyboard(), cx);
        });
        let left = cx.on_focus_out(&handle, window, |this, _, window, cx| {
            this.away = this.handle.is_focused(window);
            this.show(false, cx);
        });
        Self {
            handle,
            shown: false,
            away: false,
            _watch: [came, left],
        }
    }

    fn show(&mut self, shown: bool, cx: &mut Context<Self>) {
        if self.shown != shown {
            self.shown = shown;
            cx.notify();
        }
    }
}

// Makes a button a Tab stop unless it is `off`, and shows its tooltip under the pointer and while the focus is on it from
// the keyboard. `focus` is a handle of the caller that follows the focus.
pub(crate) fn tip_stop(
    button: Stateful<Div>,
    id: &ElementId,
    tip: Option<SharedString>,
    focus: Option<FocusHandle>,
    off: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let state = window.use_keyed_state(ElementId::from((id.clone(), "tip")), cx, |window, cx| {
        let handle = focus.unwrap_or_else(|| cx.focus_handle());
        TipFocus::new(handle.tab_index(0).tab_stop(true), window, cx)
    });
    let (handle, shown) = {
        let state = state.read(cx);
        (state.handle.clone(), state.shown && !off)
    };
    let button = button.when(!off, |d| d.track_focus(&handle));
    let Some(text) = tip else { return button };
    let hide = move |state: &Entity<TipFocus>, cx: &mut App| state.update(cx, |s, cx| s.show(false, cx));
    let (pointed, full) = (state.clone(), text.clone());
    button
        .children((hooks().tooltip_mark)(&text))
        .tooltip(move |window, cx| {
            // One is enough.
            if pointed.read(cx).shown {
                cx.new(|_| EmptyView).into()
            } else {
                Tooltip::new(full.clone()).build(window, cx)
            }
        })
        .when(shown, |d| {
            let (escaped, pressed, clicked) = (state.clone(), state.clone(), state);
            d.key_context(TIP)
                .on_action(move |_: &HideTip, _, cx| hide(&escaped, cx))
                .on_key_down(move |e, _, cx| {
                    if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                        hide(&pressed, cx);
                    }
                })
                .on_any_mouse_down(move |_, _, cx| hide(&clicked, cx))
                .on_prepaint(move |bounds, window, cx| draw_tip(text, bounds, window, cx))
        })
}

// Beside the button, over everything else. Nothing where the button is scrolled out of view.
fn draw_tip(text: SharedString, button: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    if !window.content_mask().bounds.intersects(&button) {
        return;
    }
    let tip = Tooltip::new(text).build(window, cx);
    let mut tip = TooltipPositioner::new(button)
        .child(div().font_weight(FontWeight::NORMAL).whitespace_normal().child(tip))
        .into_any_element();
    let room = window.viewport_size().map(AvailableSpace::Definite);
    tip.layout_as_root(room, window, cx);
    window.defer_draw(tip, Point::default(), TOP_PRIORITY + 1, None);
}
