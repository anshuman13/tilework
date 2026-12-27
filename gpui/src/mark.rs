// Small things that say something and are not pressed: badges, tags, avatars, progress, keys and facts.
use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::A11yDisabledExt;
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::hooks::hooks;
use crate::keys::same_row;
use crate::kit::{self, icon};
use crate::press::pressed;
use crate::said::{Said, apart, said, say_plain};
use crate::theme::Theme;
use crate::tip::tip_stop;
use crate::tokens;
use crate::tone::Tone;

// One turn of the ring, and one way of the bar.
const TURN: Duration = Duration::from_millis(1000);
// The part of the track the bar fills while nobody knows how far it is.
const UNKNOWN: f32 = 0.3;

/// A turning ring for work that is short or whose length is unknown. It does not move when
/// the system asks for less motion.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// Spinner::new().size(tokens::ICON_SMALL).color(c.accent)
/// # }
/// ```
#[derive(Clone, Debug, IntoElement)]
#[must_use]
pub struct Spinner {
    color: Option<Hsla>,
    size: Pixels,
}

impl Default for Spinner {
    fn default() -> Self {
        Self {
            color: None,
            size: tokens::ICON,
        }
    }
}

impl Spinner {
    /// A muted ring of the size of a button's icon.
    pub fn new() -> Self {
        Self::default()
    }

    /// Another colour of the theme.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Another size of the tokens.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(Theme::of(cx).c.fg_muted);
        div()
            .id(apart("spinner", cx))
            .role(Role::ProgressIndicator)
            .aria_label(hooks().strings.loading)
            .flex_none()
            .child(icon("loading", self.size, color).with_animation(
                "turn",
                Animation::new(TURN).repeat(),
                |ring, at| ring.with_transformation(Transformation::rotate(percentage(at.clamp(0., 1.)))),
            ))
    }
}

/// How far something is, as a thin bar over the width it gets.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// Progress::new("copy", "Copying photos").done(0.4)
/// # }
/// ```
#[derive(Clone, Debug, IntoElement)]
#[must_use]
pub struct Progress {
    id: ElementId,
    label: SharedString,
    done: Option<f32>,
    tone: Option<Tone>,
}

impl Progress {
    /// A bar that moves without an end. `label` is what a screen reader says, such as "Copying photos".
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            done: None,
            tone: None,
        }
    }

    /// The part that is done, from 0 to 1. Without a number the bar moves without an end.
    pub fn done(mut self, part: impl Into<Option<f32>>) -> Self {
        self.done = part.into().filter(|p| p.is_finite()).map(|p| p.clamp(0., 1.));
        self
    }

    /// The colour of the bar, such as [`Tone::Err`](crate::Tone::Err) when it stopped.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let fill = self.tone.map_or(c.accent, |t| t.color(&c));
        let bar = div().h_full().rounded_full().bg(fill);
        div()
            .id(self.id)
            .role(Role::ProgressIndicator)
            .aria_label(self.label)
            .w_full()
            .h(tokens::SPACE_4)
            .rounded_full()
            .overflow_hidden()
            .bg(c.border_card)
            .map(|d| match self.done {
                Some(part) => d
                    .aria_min_numeric_value(0.)
                    .aria_max_numeric_value(100.)
                    .aria_numeric_value(f64::from(part * 100.).round())
                    .child(bar.w(relative(part))),
                None => d.child(bar.w(relative(UNKNOWN)).relative().with_animation(
                    "run",
                    Animation::new(TURN * 2).repeat().with_easing(pulsating_between(0., 1.)),
                    |bar, at| bar.left(relative(at * (1. - UNKNOWN))),
                )),
            })
    }
}

/// A muted shape in place of something that is still loading. For whole rows use
/// [`kit::loading`](crate::kit::loading).
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// div().flex().gap(tokens::SPACE_8).child(Skeleton::avatar()).child(Skeleton::line(relative(0.4)))
/// # }
/// ```
#[derive(Clone, Debug, IntoElement)]
#[must_use]
pub struct Skeleton {
    w: DefiniteLength,
    h: Pixels,
    round: bool,
}

impl Skeleton {
    /// A line of text of this width, such as `relative(0.4)`.
    pub fn line(w: impl Into<DefiniteLength>) -> Self {
        Self {
            w: w.into(),
            h: tokens::SPACE_12,
            round: false,
        }
    }

    /// A picture or card of this size.
    pub fn block(w: impl Into<DefiniteLength>, h: Pixels) -> Self {
        Self { h, ..Self::line(w) }
    }

    /// An avatar.
    pub fn avatar() -> Self {
        Self {
            w: tokens::H_CONTROL.into(),
            h: tokens::H_CONTROL,
            round: true,
        }
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        div()
            .flex_none()
            .w(self.w)
            .h(self.h)
            .rounded(tokens::R_ROW)
            .when(self.round, |d| d.rounded_full())
            .bg(c.list_hover)
            .with_animation(
                "breathe",
                Animation::new(TURN * 2)
                    .repeat()
                    .with_easing(pulsating_between(0.5, 1.)),
                |d, at| d.opacity(at),
            )
    }
}

/// How many of something, or a dot that says there is something new.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// div().child(Badge::count(12)).child(Badge::dot("Unread").tone(Tone::Info))
/// # }
/// ```
#[derive(Clone, Debug, IntoElement)]
#[must_use]
pub struct Badge {
    count: Option<usize>,
    label: Option<SharedString>,
    tone: Tone,
}

// More than this is not counted out.
const MOST: usize = 99;

fn count_text(n: usize) -> String {
    if n > MOST { format!("{MOST}+") } else { n.to_string() }
}

impl Badge {
    /// A number, written "99+" above 99.
    pub fn count(n: usize) -> Self {
        Self {
            count: Some(n),
            label: None,
            tone: Tone::Neutral,
        }
    }

    /// A dot. `label` is what a screen reader says, such as "Unread".
    pub fn dot(label: impl Into<SharedString>) -> Self {
        Self {
            count: None,
            label: Some(label.into()),
            tone: Tone::Info,
        }
    }

    /// What it is about, which gives its colour.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.tone.color(&Theme::of(cx).c);
        match self.count {
            Some(n) => kit::pill(count_text(n), color)
                .min_w(tokens::H_PILL)
                .justify_center()
                .font_features(tokens::even_digits())
                .into_any_element(),
            None => div()
                .id(apart("dot", cx))
                .role(Role::Image)
                .when_some(self.label, |d, label| d.aria_label(label))
                .flex_none()
                .size(tokens::SPACE_8)
                .rounded_full()
                .bg(color)
                .into_any_element(),
        }
    }
}

type Take = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

// The crosses of the tags that are drawn.
#[derive(Default)]
struct Crosses(Vec<WeakFocusHandle>);

impl Global for Crosses {}

struct Cross {
    focus: FocusHandle,
    // The crosses after and before it as it was pressed.
    beside: Vec<FocusHandle>,
}

impl Cross {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let crosses = &mut cx.default_global::<Crosses>().0;
        crosses.retain(|cross| cross.upgrade().is_some());
        crosses.push(focus.downgrade());
        cx.on_release_in(window, |this, window, cx| {
            // Not when the app moved the focus.
            if this.focus.is_focused(window)
                && let Some(next) = this.beside.iter().find(|cross| cross.is_rendered(window))
            {
                next.focus(window, cx);
            }
        })
        .detach();
        Self { focus, beside: vec![] }
    }

    // Looks for them in the order of Tab, with no other control between.
    fn look(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let had = window.focused(cx);
        let mut step = |from: Option<&FocusHandle>, go: fn(&mut Window, &mut App)| {
            match from {
                Some(from) => from.focus(window, cx),
                None => window.blur(cx),
            }
            go(window, cx);
            window.focused(cx)
        };
        let own = &self.focus;
        let (first, next) = (step(None, Window::focus_next), step(Some(own), Window::focus_next));
        let (last, before) = (step(None, Window::focus_prev), step(Some(own), Window::focus_prev));
        // Tab goes round at the ends.
        let found = [(next, first), (before, last)].map(|(part, end)| part.filter(|part| Some(part) != end.as_ref()));
        self.beside.clear();
        for part in found.into_iter().flatten() {
            let is_cross = cx.global::<Crosses>().0.contains(&part.downgrade());
            if is_cross && same_row(&part, &self.focus, window, cx) {
                self.beside.push(part);
            }
        }
        match had {
            Some(had) => had.focus(window, cx),
            None => window.blur(cx),
        }
    }
}

/// A word put on something, which can be taken away again when it has `on_remove`. When it goes with the focus on its cross,
/// the focus goes to the tag after it, or to the one before when it was the last.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// Tag::new("garden", "Garden").on_remove(|_, _, _| println!("removed"))
/// # }
/// ```
#[derive(Clone, IntoElement)]
#[must_use]
pub struct Tag {
    id: ElementId,
    text: SharedString,
    tone: Tone,
    disabled: bool,
    remove: Option<Take>,
}

impl fmt::Debug for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tag")
            .field("id", &self.id)
            .field("text", &self.text)
            .finish_non_exhaustive()
    }
}

impl Tag {
    /// A tag with this text.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            tone: Tone::Neutral,
            disabled: false,
            remove: None,
        }
    }

    /// What it is about, which gives its colour.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Cannot be taken away now.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Adds a button that takes it away.
    pub fn on_remove(mut self, take: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.remove = Some(Rc::new(take));
        self
    }
}

impl RenderOnce for Tag {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let color = self.tone.color(&c);
        let label = (hooks().strings.remove)(&self.text);
        let key = ElementId::from((self.id.clone(), "cross"));
        let off = self.disabled;
        let button = self.remove.map(|take| {
            let cross = window.use_keyed_state(key.clone(), cx, Cross::new);
            let focus = cross.read(cx).focus.clone();
            let button = div()
                .id("remove")
                .role(Role::Button)
                .aria_label(label)
                .flex_none()
                .rounded_full()
                .border_1()
                .border_color(transparent_black())
                .child(icon("close", tokens::ICON_SMALL, color))
                .focus_visible(move |d| d.border_color(c.focus))
                .when(!off, |d| {
                    d.cursor_pointer()
                        .hover(move |d| d.bg(color.opacity(tokens::TINT)))
                        .active(pressed(color.opacity(tokens::TINT), &c))
                        .on_click(move |e, w, cx| {
                            cross.update(cx, |cross, cx| cross.look(w, cx));
                            take(e, w, cx);
                        })
                });
            tip_stop(button, &key, None, Some(focus), off, window, cx).a11y_disabled(off)
        });
        div()
            .id(self.id)
            .flex()
            .min_w_0()
            .items_center()
            .gap(tokens::SPACE_4)
            .h(tokens::H_PILL)
            .px(tokens::SPACE_8)
            .when(button.is_some(), |d| d.pr(tokens::SPACE_4))
            .rounded_full()
            .bg(color.opacity(tokens::TINT))
            .text_size(tokens::TEXT_META)
            .font_weight(FontWeight::MEDIUM)
            .text_color(color)
            .when(off, |d| d.opacity(tokens::OFF))
            .child(kit::cut(self.text))
            .children(button)
    }
}

/// A person or a thing as a circle: its picture, or the first letters of its name.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// Avatar::new("Ada Example").small()
/// # }
/// ```
#[derive(Clone, IntoElement)]
#[must_use]
pub struct Avatar {
    name: SharedString,
    picture: Option<ImageSource>,
    size: Pixels,
}

impl fmt::Debug for Avatar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Avatar")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

// The first letters of the first and the last word.
fn initials(name: &str) -> String {
    let mut words = name
        .split_whitespace()
        .filter_map(|w| w.chars().find(|c| c.is_alphanumeric()));
    let first = words.next();
    let last = words.next_back();
    first.into_iter().chain(last).flat_map(char::to_uppercase).collect()
}

impl Avatar {
    /// The letters of this name, which is also the tooltip.
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            picture: None,
            size: tokens::H_CONTROL,
        }
    }

    /// A picture, such as a path or an `Arc<Image>`. The letters show until it loads, and if it fails to.
    pub fn picture(mut self, picture: impl Into<ImageSource>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    /// As small as a pill, for a row of text.
    pub fn small(mut self) -> Self {
        self.size = tokens::H_PILL;
        self
    }
}

impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let size = self.size;
        let letters = initials(&self.name);
        let face = move || {
            div()
                .flex()
                .items_center()
                .justify_center()
                .size_full()
                .rounded_full()
                // Seen on a card, a row under the pointer and a popover.
                .bg(c.surf_overlay.blend(c.border_card))
                .text_size(tokens::TEXT_META)
                .when(size < tokens::H_CONTROL, |d| d.text_size(size * 0.45))
                .font_weight(FontWeight::MEDIUM)
                .text_color(c.fg)
                .child(letters.clone())
                .into_any_element()
        };
        let name = self.name.clone();
        div()
            .id(apart(self.name.clone(), cx))
            .role(Role::Image)
            .aria_label(self.name)
            .flex_none()
            .size(size)
            .rounded_full()
            .tooltip(move |w, cx| Tooltip::new(name.clone()).build(w, cx))
            .child(match self.picture {
                Some(picture) => img(picture)
                    .size_full()
                    .rounded_full()
                    .object_fit(ObjectFit::Cover)
                    .with_loading(face.clone())
                    .with_fallback(face)
                    .into_any_element(),
                None => face(),
            })
    }
}

/// Avatars over each other, at most `most` of them and then how many more there are. In a narrow place it shows as many as
/// fit, and at least one.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// avatars(["Ada Example", "Bo Example", "Cy Example"].map(Avatar::new), 2, c)
/// # }
/// ```
pub fn avatars(people: impl IntoIterator<Item = Avatar>, most: usize, c: &Colors) -> Div {
    let people = Pile {
        people: people.into_iter().collect(),
        most,
        ground: c.surf_bg,
        muted: c.fg_muted,
    };
    div().flex().flex_none().max_w_full().items_center().child(people)
}

const RIM: Pixels = tokens::SPACE_2;
const OVERLAP: Pixels = tokens::SPACE_8;

// Avatars over each other, laid out once their room is known.
struct Pile {
    people: Vec<Avatar>,
    most: usize,
    ground: Hsla,
    muted: Hsla,
}

impl Pile {
    fn more(&self, shown: usize) -> Option<String> {
        let more = self.people.len() - shown;
        (more > 0).then(|| format!("+{more}"))
    }

    // How wide it is with each number of avatars that can show, from the fewest.
    fn widths(&self, window: &Window) -> Vec<(usize, Pixels)> {
        let most = self.most.min(self.people.len());
        let width = |shown: usize| {
            let sizes = self.people[..shown].iter().map(|a| a.size + RIM * 2.);
            let faces = sizes.fold(Pixels::ZERO, |all, size| all + size) - OVERLAP * shown.saturating_sub(1) as f32;
            let more = self.more(shown).map_or(Pixels::ZERO, |more| {
                tokens::SPACE_4 + kit::line_width(more.into(), tokens::TEXT_META, window).ceil()
            });
            (shown, faces + more)
        };
        (most.min(1)..=most).map(width).collect()
    }

    fn row(&mut self, shown: usize) -> Div {
        let more = self.more(shown);
        let ground = self.ground;
        let faces = self.people.drain(..).take(shown).enumerate().map(|(i, face)| {
            div()
                .flex_none()
                .p(RIM)
                .rounded_full()
                .bg(ground)
                .when(i > 0, |d| d.ml(-OVERLAP))
                .child(face)
        });
        let row = div().flex().items_center().size_full().children(faces);
        row.children(more.map(|more| {
            div()
                .flex_none()
                .pl(tokens::SPACE_4)
                .text_size(tokens::TEXT_META)
                .text_color(self.muted)
                .child(said(more))
        }))
    }
}

impl Element for Pile {
    type RequestLayoutState = Vec<(usize, Pixels)>;
    type PrepaintState = AnyElement;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, Vec<(usize, Pixels)>) {
        let widths = self.widths(window);
        let (least, whole) = (widths[0].1, widths[widths.len() - 1].1);
        let faces = self.people.iter().take(self.most).map(|a| a.size + RIM * 2.);
        let line = window
            .text_style()
            .line_height
            .to_pixels(tokens::TEXT_META.into(), window.rem_size());
        let high = faces.fold(window.pixel_snap(line), Pixels::max);
        let mut style = Style::default();
        style.min_size.width = Pixels::ZERO.into();
        let id = window.request_measured_layout(style, move |known, room, _, _| {
            let wide = match room.width {
                AvailableSpace::MinContent => least,
                AvailableSpace::MaxContent => whole,
                AvailableSpace::Definite(room) => whole.min(room),
            };
            size(known.width.unwrap_or(wide), known.height.unwrap_or(high))
        });
        (id, widths)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        widths: &mut Vec<(usize, Pixels)>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let fits = |(_, wide): &&(usize, Pixels)| *wide <= bounds.size.width + tokens::LINE / 2.;
        let (shown, _) = widths.iter().rev().find(fits).unwrap_or(&widths[0]);
        let mut row = self.row(*shown).into_any_element();
        row.prepaint_as_root(bounds.origin, bounds.size.map(AvailableSpace::Definite), window, cx);
        row
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Vec<(usize, Pixels)>,
        row: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        row.paint(window, cx);
    }
}

/// A line between things: across, with a text in it when it has one, or `upright` in a row.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// Divider::new().label("or")
/// # }
/// ```
#[derive(Clone, Debug, Default, IntoElement)]
#[must_use]
pub struct Divider {
    label: Option<SharedString>,
    upright: bool,
}

impl Divider {
    /// A line across.
    pub fn new() -> Self {
        Self::default()
    }

    /// A short text in the middle of the line.
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.label = Some(text.into());
        self
    }

    /// A line from top to bottom, for a flex row.
    pub fn upright(mut self) -> Self {
        self.upright = true;
        self
    }
}

impl RenderOnce for Divider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        if self.upright {
            return div().flex_none().self_stretch().w(tokens::LINE).bg(c.border);
        }
        let line = || div().flex_1().h(tokens::LINE).bg(c.border);
        div()
            .flex()
            .w_full()
            .items_center()
            .gap(tokens::SPACE_8)
            .child(line())
            .when_some(self.label, |d, text| {
                d.child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(tokens::TEXT_META)
                        .text_color(c.fg_muted)
                        .child(said(text)),
                )
                .child(line())
            })
    }
}

#[cfg(target_os = "macos")]
const OS: OperatingSystem = OperatingSystem::Mac;
#[cfg(target_os = "windows")]
const OS: OperatingSystem = OperatingSystem::Windows;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const OS: OperatingSystem = OperatingSystem::Linux;

/// The keys of a shortcut as the system writes them: "cmd-shift-k" is ⇧⌘K on a Mac, and "secondary-k" is ⌘K there and
/// Ctrl+K elsewhere. A space separates two strokes. A text that names no keys is shown as it is. A screen reader gets the
/// names of the keys, such as "Command K".
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kbd("secondary-k", c)
/// # }
/// ```
pub fn kbd(keys: &str, c: &Colors) -> Div {
    keycap(c).child(key_hint(keys))
}

// The same with a frame around each key.
pub(crate) fn kbd_each(keys: &str, c: &Colors) -> Div {
    let text = signs(keys);
    let boxes = apart_keys(&text);
    div()
        .flex()
        .flex_none()
        .gap(tokens::SPACE_2 + tokens::LINE)
        .relative()
        .child(
            div()
                .absolute()
                .size_0()
                .overflow_hidden()
                .child(said("").words(key_names(keys, OS))),
        )
        .children(boxes.into_iter().map(|sign| keycap(c).child(SharedString::from(sign))))
}

// "⇧⌘M" and "Ctrl+Shift+M" as their keys.
fn apart_keys(signs: &str) -> Vec<String> {
    let mut keys = vec![];
    for stroke in signs.split(' ') {
        let rest = stroke.trim_start_matches(['⌃', '⌥', '⇧', '⌘']);
        let lead = &stroke[..stroke.len() - rest.len()];
        keys.extend(lead.chars().map(String::from));
        if rest.len() > 1 && rest.contains('+') {
            keys.extend(
                rest.split('+')
                    .map(|key| if key.is_empty() { "+" } else { key }.to_owned()),
            );
        } else if !rest.is_empty() {
            keys.push(rest.to_owned());
        }
    }
    keys
}

/// The frame around the signs of keys.
pub(crate) fn keycap(c: &Colors) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(tokens::H_PILL)
        .min_w(tokens::H_PILL)
        .px(tokens::SPACE_4)
        .rounded(tokens::R_ROW)
        .border_1()
        .border_color(c.border_card)
        .text_size(tokens::TEXT_META)
        .text_color(c.fg_muted)
}

/// The signs of these keys, which a screen reader gets as names.
pub(crate) fn key_hint(keys: &str) -> Said {
    said(signs(keys)).words(key_names(keys, OS))
}

// "Command Shift F", with a comma between two strokes.
fn key_names(keys: &str, os: OperatingSystem) -> String {
    let mac = matches!(os, OperatingSystem::Mac);
    let (command, option) = if mac { ("command", "option") } else { ("windows", "alt") };
    let name = hooks().strings.key;
    let strokes: Vec<String> = keys
        .split_whitespace()
        .map(|stroke| {
            let Ok(Keystroke { modifiers, key, .. }) = Keystroke::parse_with_os(stroke, os) else {
                return stroke.to_owned();
            };
            // A key such as Shift can also stand alone.
            let key = match key.as_str() {
                "cmd" => command,
                "alt" => option,
                "ctrl" => "control",
                "fn" => "function",
                key => key,
            };
            let held = [
                (modifiers.function, "function"),
                (modifiers.platform, command),
                (modifiers.control, "control"),
                (modifiers.alt, option),
                (modifiers.shift, "shift"),
            ];
            let held = held.into_iter().filter_map(|(on, key)| on.then_some(key));
            held.chain([key]).map(name).collect::<Vec<_>>().join(" ")
        })
        .collect();
    strokes.join(", ")
}

pub(crate) fn signs(keys: &str) -> SharedString {
    let text: Vec<String> = keys
        .split_whitespace()
        .map(|k| Keystroke::parse_with_os(k, OS).map_or_else(|_| k.to_owned(), |k| Kbd::format(&k)))
        .collect();
    text.join(" ").into()
}

/// Names and what they are, in two columns: "Size" and "2.1 MB". A long value goes over more lines, and a
/// long name is cut and shows in full in a tooltip.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// facts([("Size", "2.1 MB"), ("Changed", "22 Dec")], c)
/// # }
/// ```
pub fn facts<N, V>(rows: impl IntoIterator<Item = (N, V)>, c: &Colors) -> Div
where
    N: Into<SharedString>,
    V: IntoElement,
{
    let rows = rows.into_iter().map(|(name, value)| {
        let name = name.into();
        div()
            .flex()
            .gap(tokens::SPACE_16)
            .child(
                div()
                    .flex_none()
                    .w(kit::END_W)
                    .text_color(c.fg_muted)
                    .truncate()
                    .child(said(name.clone()))
                    .child(kit::full(name)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(c.fg_strong)
                    .child(say_plain(value.into_any_element())),
            )
    });
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .text_size(tokens::TEXT_SMALL)
        .children(rows)
}

/// A number that a page is about: what it counts, the number, and how it changed when that is known. The number stays on
/// one line, in smaller letters where it has no room.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// stat("Nights this year", "42", Some(("6 more than last year".into(), Tone::Ok)), c)
/// # }
/// ```
pub fn stat(
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    change: Option<(String, Tone)>,
    c: &Colors,
) -> Div {
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .gap(tokens::SPACE_2)
        .text_size(tokens::TEXT_SMALL)
        .child(div().text_color(c.fg_muted).child(said(label)))
        .child(
            kit::large_number(value.into())
                .font_weight(FontWeight::MEDIUM)
                .text_color(c.fg_strong),
        )
        .children(change.map(|(text, tone)| div().text_color(tone.color(c)).child(said(text))))
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn a_name_gives_at_most_two_letters() {
        for (name, letters) in [
            ("Kim Berg", "KB"),
            ("kim", "K"),
            ("Kim van den Berg", "KB"),
            ("(Kim) Øst", "KØ"),
            ("", ""),
            (" - ", ""),
        ] {
            assert_eq!(initials(name), letters, "{name}");
        }
    }

    #[test]
    fn a_large_count_is_not_counted_out() {
        assert_eq!(
            (count_text(0), count_text(99), count_text(100)),
            ("0".into(), "99".into(), "99+".into())
        );
    }

    #[test]
    fn a_part_that_is_no_number_moves_without_an_end() {
        assert_eq!(Progress::new("a", "Copy").done(f32::NAN).done, None);
        assert_eq!(Progress::new("a", "Copy").done(7.).done, Some(1.));
    }

    #[test]
    fn keys_have_names_on_a_mac_and_elsewhere() {
        for (keys, mac, other) in [
            ("secondary-shift-f", "Command Shift F", "Control Shift F"),
            ("cmd-alt-ctrl-k", "Command Control Option K", "Windows Control Alt K"),
            ("fn-f2", "Function F2", "Function F2"),
            ("g t", "G, T", "G, T"),
            ("secondary-,", "Command Comma", "Control Comma"),
            ("secondary--", "Command Minus", "Control Minus"),
            ("escape", "Escape", "Escape"),
            ("alt-pageup", "Option Page Up", "Alt Page Up"),
        ] {
            assert_eq!(key_names(keys, OperatingSystem::Mac), mac);
            for os in [OperatingSystem::Windows, OperatingSystem::Linux] {
                assert_eq!(key_names(keys, os), other);
            }
        }
    }
}
