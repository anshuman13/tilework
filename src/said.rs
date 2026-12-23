// Text that a screen reader finds. GPUI leaves a plain string out of the accessibility tree.
use std::collections::HashMap;

use gpui_kit::accesskit::{Live, Node};
use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Clone, Copy)]
enum Kind {
    Text,
    Heading(usize),
    News,
}

/// A text with a node of its own, drawn as the plain string is.
#[derive(IntoElement)]
pub(crate) struct Said {
    text: SharedString,
    // What is read out, when that is more than what shows.
    words: Option<SharedString>,
    kind: Kind,
}

pub(crate) fn said(text: impl Into<SharedString>) -> Said {
    Said {
        text: text.into(),
        words: None,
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

/// Text that is read out when it comes and when it changes.
pub(crate) fn news(text: impl Into<SharedString>) -> Said {
    Said {
        kind: Kind::News,
        ..said(text)
    }
}

/// Gives a plain string its node, and leaves any other element as it is.
pub(crate) fn say_plain(mut el: AnyElement) -> AnyElement {
    let text = match el.downcast_mut::<SharedString>() {
        Some(text) => Some(text.clone()),
        None => el.downcast_mut::<&'static str>().map(|text| (*text).into()),
    };
    text.map_or(el, |text| said(text).into_any_element())
}

impl Said {
    pub(crate) fn words(mut self, words: impl Into<SharedString>) -> Self {
        self.words = Some(words.into());
        self
    }
}

// How often each name was used in this frame. GPUI panics in a debug build when two nodes have the same id, and the same
// text can stand twice in one parent.
#[derive(Default)]
struct Drawn(HashMap<SharedString, u64>);

impl Global for Drawn {}

/// An id for a part that has none of its own, which no other part in the frame has.
pub(crate) fn apart(name: impl Into<SharedString>, cx: &mut App) -> ElementId {
    let name = name.into();
    if cx.default_global::<Drawn>().0.is_empty() {
        // Runs when the frame is done.
        cx.defer(|cx| cx.default_global::<Drawn>().0.clear());
    }
    let n = cx.default_global::<Drawn>().0.entry(name.clone()).or_default();
    *n += 1;
    ElementId::NamedInteger(name, *n)
}

impl RenderOnce for Said {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = match self.kind {
            // The same node when its text changes, or the change is not read out.
            Kind::News => SharedString::new_static("news"),
            _ => self.text.clone(),
        };
        Line {
            id: apart(format!("said-{key}"), cx),
            text: self.text,
            words: self.words,
            kind: self.kind,
        }
    }
}

struct Line {
    id: ElementId,
    text: SharedString,
    words: Option<SharedString>,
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
            Kind::News => Role::Status,
        })
    }

    fn write_a11y_info(&self, node: &mut Node) {
        let words = self.words.as_ref().unwrap_or(&self.text).to_string();
        match self.kind {
            Kind::Text => node.set_value(words),
            Kind::Heading(level) => {
                node.set_label(words);
                node.set_level(level);
            }
            Kind::News => {
                node.set_live(Live::Polite);
                // A Mac reads the value, other systems the name.
                node.set_label(words.clone());
                node.set_value(words);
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
