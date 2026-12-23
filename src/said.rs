// Text that a screen reader finds. GPUI leaves a plain string out of the accessibility tree.
use std::collections::HashMap;

use gpui_kit::accesskit::Node;
use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Clone, Copy)]
enum Kind {
    Text,
    Heading(usize),
}

/// A text with a node of its own, drawn as the plain string is.
#[derive(IntoElement)]
pub(crate) struct Said {
    text: SharedString,
    kind: Kind,
}

pub(crate) fn said(text: impl Into<SharedString>) -> Said {
    Said {
        text: text.into(),
        kind: Kind::Text,
    }
}

/// A title; 1 is that of the page.
pub(crate) fn heading(text: impl Into<SharedString>, level: usize) -> Said {
    Said {
        kind: Kind::Heading(level),
        ..said(text)
    }
}

// How often each text was drawn in this frame. GPUI panics in a debug build when two nodes have the same id, and the
// same text can stand twice in one parent.
#[derive(Default)]
struct Drawn(HashMap<SharedString, u64>);

impl Global for Drawn {}

impl RenderOnce for Said {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        if cx.default_global::<Drawn>().0.is_empty() {
            // Runs when the frame is done.
            cx.defer(|cx| cx.default_global::<Drawn>().0.clear());
        }
        let key = self.text.clone();
        let n = cx.default_global::<Drawn>().0.entry(key.clone()).or_default();
        *n += 1;
        Line {
            id: ElementId::NamedInteger(format!("said-{key}").into(), *n),
            text: self.text,
            kind: self.kind,
        }
    }
}

struct Line {
    id: ElementId,
    text: SharedString,
    kind: Kind,
}

impl Element for Line {
    type RequestLayoutState = TextLayout;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn a11y_role(&self) -> Option<Role> {
        Some(match self.kind {
            Kind::Text => Role::Label,
            Kind::Heading(_) => Role::Heading,
        })
    }

    fn write_a11y_info(&self, node: &mut Node) {
        let words = self.text.to_string();
        match self.kind {
            Kind::Text => node.set_value(words),
            Kind::Heading(level) => {
                node.set_label(words);
                node.set_level(level);
            }
        }
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, TextLayout) {
        Element::request_layout(&mut self.text, id, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut TextLayout,
        window: &mut Window,
        cx: &mut App,
    ) {
        Element::prepaint(&mut self.text, id, inspector, bounds, layout, window, cx);
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut TextLayout,
        prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        Element::paint(&mut self.text, id, inspector, bounds, layout, prepaint, window, cx);
    }
}
