// Text that a screen reader finds. GPUI leaves a plain string out of the accessibility tree.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::panic::Location;
use std::rc::{Rc, Weak};
use std::time::Duration;

use gpui_kit::accesskit::{Live, Node};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::hooks::hooks;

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
    // Whether it names the row around it.
    names: bool,
}

pub(crate) fn said(text: impl Into<SharedString>) -> Said {
    Said {
        text: text.into(),
        words: None,
        kind: Kind::Text,
        names: false,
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

/// The text of an element that is a plain string.
pub(crate) fn plain(el: &mut AnyElement) -> Option<SharedString> {
    match el.downcast_mut::<SharedString>() {
        Some(text) => Some(text.clone()),
        None => el.downcast_mut::<&'static str>().map(|text| (*text).into()),
    }
}

/// Gives a plain string its node, and leaves any other element as it is.
pub(crate) fn say_plain(mut el: AnyElement) -> AnyElement {
    plain(&mut el).map_or(el, |text| said(text).into_any_element())
}

impl Said {
    pub(crate) fn words(mut self, words: impl Into<SharedString>) -> Self {
        self.words = Some(words.into());
        self
    }

    /// Names the `heard` row around it, if that has no name of its own.
    pub(crate) fn naming(mut self) -> Self {
        self.names = true;
        self
    }
}

// What the parts of a row tell about it, and its place in a `LongList`.
#[derive(Default)]
struct Heard {
    name: RefCell<Option<SharedString>>,
    done: Cell<Option<bool>>,
    place: Cell<Option<Place>>,
}

#[derive(Clone, Copy)]
struct Place {
    i: usize,
    n: usize,
}

impl Heard {
    fn tell(&self, node: &mut Node) {
        // The cells of a table name their row.
        if node.label().is_none()
            && node.role() != Role::Row
            && let Some(name) = self.name.take()
        {
            node.set_label(name.to_string());
        }
        if node.toggled().is_none()
            && let Some(done) = self.done.get()
        {
            let word = done_word(done);
            let words = match node.description() {
                Some(more) => format!("{more}, {word}"),
                None => word.to_owned(),
            };
            node.set_description(words);
        }
        if node.role() == Role::ListItem
            && node.position_in_set().is_none()
            && let Some(Place { i, n }) = self.place.get()
        {
            node.set_position_in_set(i + 1);
            node.set_size_of_set(n);
        }
    }
}

fn done_word(done: bool) -> &'static str {
    let words = hooks().strings;
    if done { words.done } else { words.not_done }
}

#[derive(Default)]
struct Hearing {
    // The rows being laid out, the innermost last. A row is dropped once its parts are.
    rows: Vec<Weak<Heard>>,
    // For the first row in the part of a `LongList` that is being laid out.
    place: Option<Place>,
}

impl Global for Hearing {}

fn row_around(cx: &mut App) -> Option<Rc<Heard>> {
    cx.default_global::<Hearing>().rows.iter().rev().find_map(Weak::upgrade)
}

// Does something when its turn to be laid out comes, while a screen reader runs.
fn mark(run: impl FnOnce(&mut App) + 'static) -> impl IntoElement {
    let run = move |_, window: &mut Window, cx: &mut App| {
        if window.is_a11y_active() {
            run(cx);
        }
    };
    canvas(run, |_, (), _, _| {}).absolute().size_0()
}

/// A row that takes its name from a `naming` text in it and its state from a `done_mark`, unless it tells them itself.
/// Call it before the row has children.
pub(crate) fn heard(row: Stateful<Div>) -> Stateful<Div> {
    let heard = Rc::new(Heard::default());
    let open = Rc::downgrade(&heard);
    row.child(mark(move |cx| {
        let hearing = cx.default_global::<Hearing>();
        hearing.rows.retain(|row| row.strong_count() > 0);
        if let Some(row) = open.upgrade() {
            row.place.set(hearing.place.take());
            hearing.rows.push(open);
        }
    }))
    .a11y_synthetic_children(move |tree| heard.tell(tree.parent_node()))
}

/// Gives the first `heard` row in `row` its place `i` of `n`, unless a list of its own is around that row.
pub(crate) fn placed_in_list(area: Div, row: AnyElement, i: usize, n: usize) -> Div {
    let place = |place| mark(move |cx| cx.default_global::<Hearing>().place = place);
    area.child(place(Some(Place { i, n }))).child(row).child(place(None))
}

/// Tells the `heard` row around it whether it is done, or says it itself without one.
pub(crate) fn done_mark(done: bool) -> impl IntoElement {
    canvas(
        move |b, window, cx| {
            if !window.is_a11y_active() {
                return None;
            }
            if let Some(row) = row_around(cx) {
                row.done.set(Some(done));
                return None;
            }
            let id = apart("done", cx);
            let word = div().id(id).role(Role::Label).aria_value(done_word(done)).size_full();
            let mut word = word.into_any_element();
            word.prepaint_as_root(b.origin, b.size.map(AvailableSpace::Definite), window, cx);
            Some(word)
        },
        |_, word, window, cx| {
            if let Some(mut word) = word {
                word.paint(window, cx);
            }
        },
    )
    .absolute()
    .size_full()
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

// A part that was drawn: its number and what tells it from the others. For a list that is the ids of its rows.
struct Known {
    n: u64,
    rows: Vec<ElementId>,
    // Lives as long as the elements of its frame, which GPUI drops before it draws the next one.
    frame: Weak<()>,
}

// The parts that one place in the code draws in one parent.
#[derive(Default)]
struct Numbers {
    // Of the frame before, and of this one.
    last: Vec<Known>,
    now: Vec<Known>,
}

impl Numbers {
    // The number a part had in the frame before, when it shares a row with it. Parts without rows go by their order.
    fn of(&mut self, rows: Vec<ElementId>, frame: &Rc<()>) -> u64 {
        if self.now.iter().all(|list| list.frame.strong_count() == 0) && !self.now.is_empty() {
            self.last = std::mem::take(&mut self.now);
        }
        let free = |n: u64| self.now.iter().all(|list| list.n != n);
        let same = |old: &[ElementId]| {
            if rows.is_empty() {
                old.is_empty()
            } else {
                old.iter().any(|id| rows.contains(id))
            }
        };
        let kept = self.last.iter().find(|old| free(old.n) && same(&old.rows));
        let new = |n: &u64| free(*n) && self.last.iter().all(|old| old.n != *n);
        let n = kept.map_or_else(|| (1..).find(new).unwrap_or_default(), |old| old.n);
        let frame = Rc::downgrade(frame);
        self.now.push(Known { n, rows, frame });
        n
    }
}

/// An id that stays the same while other parts come and go, for one that a function without an id makes. `at` is the call
/// that made it, and `rows` tell it from the others which that call makes in the same parent; those that share them go by
/// their order. Draw the part with [`framed`] and the `Rc`.
pub(crate) fn numbered(
    name: &str,
    at: &'static Location<'static>,
    rows: Vec<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> (ElementId, Rc<()>) {
    let place = SharedString::from(format!("{name}-{at}"));
    let numbers = window.use_keyed_state(place.clone(), cx, |_, _| Numbers::default());
    let frame = Rc::new(());
    let n = numbers.update(cx, |numbers, _| numbers.of(rows, &frame));
    (ElementId::NamedInteger(place, n), frame)
}

pub(crate) fn framed(body: Stateful<Div>, frame: Rc<()>) -> impl IntoElement {
    Framed {
        body,
        lists: false,
        _frame: frame,
    }
}

/// Rows that a screen reader finds as one list with their number, or parts it finds as one group.
#[derive(IntoElement)]
pub(crate) struct Listed {
    body: Div,
    role: Role,
    size: usize,
    // The ids of the rows that have one.
    rows: Vec<ElementId>,
    at: &'static Location<'static>,
}

/// `body` holds the rows, and `at` is the call that made the list. What is inside a list loses the focus when the id of
/// the list changes, so the id comes from that call and from the rows.
pub(crate) fn listed(body: Div, size: usize, rows: Vec<ElementId>, at: &'static Location<'static>) -> Listed {
    let role = Role::List;
    Listed {
        body,
        role,
        size,
        rows,
        at,
    }
}

impl Listed {
    pub(crate) fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }
}

impl RenderOnce for Listed {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (id, frame) = numbered("list", self.at, self.rows, window, cx);
        let body = self.body.id(id);
        Framed {
            body: body
                .role(self.role)
                .aria_size_of_set(self.size)
                .when(self.role == Role::RadioGroup, |d| {
                    d.aria_orientation(Orientation::Horizontal)
                }),
            lists: true,
            _frame: frame,
        }
    }
}

// `body`, and what tells that its frame is still being drawn.
struct Framed {
    body: Stateful<Div>,
    // Whether it has rows with places of their own.
    lists: bool,
    _frame: Rc<()>,
}

impl Element for Framed {
    type RequestLayoutState = <Stateful<Div> as Element>::RequestLayoutState;
    type PrepaintState = <Stateful<Div> as Element>::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        Element::id(&self.body)
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        self.body.source_location()
    }

    fn a11y_role(&self) -> Option<Role> {
        self.body.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut Node) {
        self.body.write_a11y_info(node);
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.body.request_layout(id, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        if self.lists {
            cx.default_global::<Hearing>().place = None;
        }
        self.body.prepaint(id, inspector, bounds, layout, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.body.paint(id, inspector, bounds, layout, prepaint, window, cx);
    }
}

// How long the words stay the same before they are said, so that a count is not said at every letter.
const PAUSE: Duration = Duration::from_millis(700);

struct Told {
    // What the user knows: what stood there as the page opened, or was said last.
    known: SharedString,
    words: SharedString,
    // Whether `known` was said.
    said: bool,
    wait: Option<Task<()>>,
}

#[derive(IntoElement)]
struct Tell {
    id: ElementId,
    words: SharedString,
}

/// Has a screen reader say `words` when they change, such as the number of results while someone types. It draws nothing,
/// is silent as the page opens, and waits until the words stay the same for a moment. Keep it on the page also when
/// nothing is found. Put it beside the text that shows the same.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(count: String, c: &Colors) -> impl IntoElement {
/// kit::section(count.clone(), c).child(kit::tell("count", count))
/// # }
/// ```
pub fn tell(id: impl Into<ElementId>, words: impl Into<SharedString>) -> impl IntoElement {
    Tell {
        id: id.into(),
        words: words.into(),
    }
}

/// Has a screen reader say `words` as soon as this is drawn, and not again while it stays. It draws nothing.
pub(crate) fn say_now(id: impl Into<ElementId>, words: impl Into<SharedString>) -> impl IntoElement {
    let line = Line {
        id: id.into(),
        text: SharedString::default(),
        words: Some(words.into()),
        kind: Kind::News,
        names: false,
    };
    div().absolute().size_0().overflow_hidden().child(line)
}

impl RenderOnce for Tell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, words } = self;
        let told = window.use_keyed_state(id.clone(), cx, |_, _| Told {
            known: words.clone(),
            words: words.clone(),
            said: false,
            wait: None,
        });
        if told.read(cx).words != words {
            told.update(cx, |told, cx| {
                told.words = words;
                told.wait = Some(cx.spawn(async move |told, cx| {
                    cx.background_executor().timer(PAUSE).await;
                    let _ = told.update(cx, |told, cx| {
                        if told.known != told.words {
                            told.known = told.words.clone();
                            told.said = true;
                            cx.notify();
                        }
                    });
                }));
            });
        }
        let told = told.read(cx);
        div()
            .absolute()
            .size_0()
            .children(told.said.then(|| say_now(id, told.known.clone())))
    }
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
            names: self.names,
        }
    }
}

struct Line {
    id: ElementId,
    text: SharedString,
    words: Option<SharedString>,
    kind: Kind,
    names: bool,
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
        if self.names
            && window.is_a11y_active()
            && let Some(row) = row_around(cx)
        {
            row.name.borrow_mut().get_or_insert_with(|| self.text.clone());
        }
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
