// Text of rows and the small marks in them.
use std::fmt;
use std::panic::Location;

use gpui_kit::component::ElementExt;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::keys::Stop;
use crate::said::{apart, done_mark, said};
use crate::theme::Theme;
use crate::tip::{Cut, shown_around};
use crate::{icons, tokens};

/// The column of a time or a number at the end of a row.
pub const END_W: Pixels = px(112.);

// What a screen reader calls something that shows a count beside its name.
pub(crate) fn counted(name: &SharedString, count: Option<usize>) -> SharedString {
    count.map_or_else(|| name.clone(), |n| format!("{name}, {n}").into())
}

/// A tooltip, which [`Hooks::tooltip_mark`](crate::Hooks::tooltip_mark) can mark for tests. Give every icon button one.
///
/// ```
/// # use gpui_kit::*;
/// use tilework_gpui::prelude::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::icon_button("copy", "Copy", "copy", c).tip("Copy")
/// # }
/// ```
pub trait Tip {
    /// Shows this text while the pointer rests on the element, and while it has the focus from the keyboard. Escape, a press
    /// or leaving hides it.
    fn tip(self, text: impl Into<SharedString>) -> Self;
}

impl Tip for Stateful<Div> {
    fn tip(self, text: impl Into<SharedString>) -> Self {
        crate::tip::tip(self, text.into())
    }
}

impl Tip for Stop {
    fn tip(self, text: impl Into<SharedString>) -> Self {
        self.map_row(|row| row.tip(text))
    }
}

/// A codicon by its name, such as "check", or one of our own marks: `mark-empty`, `-dashed`, `-working`, `-half`,
/// `-question`, `-done`, `-failed`, `-minus` and `-dot`, `hexagon`, `hexagon-quarter`, `-half`, `-most` and `-done`, and `panels`.
/// File icons are in [`file_icon`](crate::file_icon).
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::icon("check", tokens::ICON, c.ok)
/// # }
/// ```
pub fn icon(name: &str, size: Pixels, color: Hsla) -> Svg {
    svg().path(icons::path(name)).size(size).flex_none().text_color(color)
}

/// The name of the hexagon that shows how far a project is, for [`icon`]. Only 100 is done.
///
/// ```
/// # use tilework_gpui::*;
/// assert_eq!(kit::hexagon(40), "hexagon-half");
/// ```
#[must_use]
pub const fn hexagon(percent: u8) -> &'static str {
    match percent {
        0 => "hexagon",
        1..=37 => "hexagon-quarter",
        38..=62 => "hexagon-half",
        63..=99 => "hexagon-most",
        _ => "hexagon-done",
    }
}

/// The first thing in a row: plain text, which shows in full in a tooltip where it is cut, or an element.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// // Text, or an element such as a name with a mark.
/// div()
///     .child(kit::lines("Oslo", None, c))
///     .child(kit::lines(div().child("Bergen").child(Badge::dot("New")), None, c))
/// # }
/// ```
#[non_exhaustive]
pub enum Title {
    /// Plain text.
    Text(SharedString),
    /// An element that draws itself.
    Drawn(AnyElement),
}

impl fmt::Debug for Title {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(text) => f.debug_tuple("Text").field(text).finish(),
            Self::Drawn(_) => f.write_str("Drawn(..)"),
        }
    }
}

impl From<&'static str> for Title {
    fn from(text: &'static str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for Title {
    fn from(text: String) -> Self {
        Self::Text(text.into())
    }
}

impl From<SharedString> for Title {
    fn from(text: SharedString) -> Self {
        Self::Text(text)
    }
}

impl From<Div> for Title {
    fn from(el: Div) -> Self {
        Self::Drawn(el.into_any_element())
    }
}

impl From<StyledText> for Title {
    fn from(el: StyledText) -> Self {
        Self::Drawn(el.into_any_element())
    }
}

// Text with an ellipsis where `is_cut` finds it too long for its width, and then the full text in a tooltip.
pub(super) fn shortened(
    id: impl Into<ElementId>,
    text: SharedString,
    shown: impl IntoElement,
    is_cut: IsCut,
) -> Stateful<Div> {
    div()
        .id(id)
        .overflow_hidden()
        .text_ellipsis()
        .child(shown)
        .child(full_if(text, is_cut))
}

type IsCut = fn(&SharedString, Pixels, &mut Window) -> bool;

/// Shows the whole `text` under the pointer where one line of it is cut. The last child of the part that cuts it.
pub(crate) fn full(text: impl Into<SharedString>) -> impl IntoElement {
    full_if(text.into(), too_wide)
}

// Has a tooltip only where the text is cut, so that it never hides the one of a row around it.
fn full_if(text: SharedString, is_cut: IsCut) -> impl IntoElement {
    canvas(
        move |b, window, cx| {
            if !is_cut(&text, b.size.width, window) {
                return None;
            }
            let id = apart(format!("cut {text}"), cx);
            let over = div().id(id).size_full().tooltip(move |window, cx| {
                // One is enough.
                if shown_around(b, cx) {
                    cx.new(|_| EmptyView).into()
                } else {
                    Tooltip::new(text.clone()).build(window, cx)
                }
            });
            let mut over = over.into_any_element();
            over.prepaint_as_root(b.origin, b.size.map(AvailableSpace::Definite), window, cx);
            Some(over)
        },
        |_, over, window, cx| {
            if let Some(mut over) = over {
                over.paint(window, cx);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn too_wide(text: &SharedString, room: Pixels, window: &mut Window) -> bool {
    let size = window.text_style().font_size.to_pixels(window.rem_size());
    // A line cannot be shaped with a break in it.
    line_width(text.replace('\n', " ").into(), size, window) > room + px(0.5)
}

pub(crate) fn line_width(line: SharedString, size: Pixels, window: &Window) -> Pixels {
    let run = window.text_style().to_run(line.len());
    window.text_system().shape_line(line, size, &[run], None).width()
}

// Buttons that leave the words beside them less room than this go below them.
pub(crate) const WORDS_W: Pixels = px(160.);

// The least room for a long name while others beside it can go.
pub(crate) const NAME_W: Pixels = px(96.);

// The least room for a long value at the end of a row, and for the text of a pill, which give way to the name. With both
// there is room for the name in a row of 240px, and a count of three digits stays whole.
const VALUE_W: Pixels = px(50.);
const PILL_W: Pixels = px(24.);

// One line of text that asks for all its width, and at least for `least` of it where a row has no room. A flex item around
// it gets no narrower than that. GPUI alone never lets a text on one line ask for less than all.
struct Line {
    text: SharedString,
    least: Pixels,
    shown: AnyElement,
}

impl Line {
    fn new(text: SharedString, least: Pixels, shown: Stateful<Div>) -> Self {
        let shown = shown.size_full().into_any_element();
        Self { text, least, shown }
    }
}

impl Element for Line {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let style = window.text_style();
        let font = style.font_size.to_pixels(window.rem_size());
        // As GPUI has it for a text.
        let line = window.pixel_snap(style.line_height.to_pixels(style.font_size, window.rem_size()));
        let widths = self.text.lines().map(|l| line_width(l.to_owned().into(), font, window));
        let whole = widths.fold(px(0.), Pixels::max).ceil();
        let high = line * self.text.split('\n').count() as f32;
        let least = whole.min(self.least);
        let id = window.request_measured_layout(Style::default(), move |known, room, _, _| {
            let wide = match room.width {
                AvailableSpace::MinContent => least,
                AvailableSpace::MaxContent => whole,
                AvailableSpace::Definite(room) => whole.min(room),
            };
            size(known.width.unwrap_or(wide), known.height.unwrap_or(high))
        });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let room = bounds.size.map(AvailableSpace::Definite);
        self.shown.prepaint_as_root(bounds.origin, room, window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.shown.paint(window, cx);
    }
}

/// The least width of a small text beside its buttons, in a part that is only as wide as its text.
pub(crate) fn least_width(text: &str, window: &Window) -> Pixels {
    let lines = text
        .lines()
        .map(|l| line_width(l.to_owned().into(), tokens::TEXT_SMALL, window));
    lines.fold(px(0.), Pixels::max).ceil().min(WORDS_W)
}

/// Words with their buttons at the right, or below them where the words would get less than `least`.
pub(crate) fn with_buttons<B: IntoElement>(words: Div, least: Pixels, buttons: Vec<B>) -> Div {
    let row = div().flex().flex_wrap().items_center().min_w_0().gap(tokens::SPACE_8);
    row.child(words.flex_grow_1().flex_basis(least).min_w_0())
        .when(!buttons.is_empty(), |d| {
            let row = div().flex().flex_wrap().items_center().max_w_full();
            d.child(row.gap(tokens::SPACE_8).children(buttons))
        })
}

/// The name in a row whose tooltip is made with `tip_if` or `tip_row`: one line, which tells `cut` whether it is cut.
pub(crate) fn name_in(text: SharedString, cut: &Cut) -> Div {
    let (seen, measured) = (cut.clone(), text.clone());
    div()
        .min_w_0()
        .truncate()
        .child(text)
        .on_prepaint(move |b, window, _| seen.set(too_wide(&measured, b.size.width, window)))
}

/// One line of text with an ellipsis where it is too long, and then the full text in a tooltip.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// kit::cut("A title that can be longer than its row")
/// # }
/// ```
pub fn cut(text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    cut_as(text.clone(), said(text))
}

/// [`cut`] that asks for no width of its own, so that the parts beside it stay in view in a bar that grows with its content.
pub(crate) fn cut_first(text: SharedString) -> impl IntoElement {
    Line::new(text.clone(), px(0.), cut(text))
}

/// One line of text in a control with a name of its own, which asks for no width where there is none and tells `cut`
/// whether it is cut. With a `tip` it then shows in full under the pointer.
pub(crate) fn name_first(text: SharedString, cut: &Cut, tip: bool) -> impl IntoElement {
    let shown = name_in(text.clone(), cut).when(tip, |d| d.child(full(text.clone())));
    Line {
        text,
        least: px(0.),
        shown: shown.size_full().into_any_element(),
    }
}

// From the largest to the smallest.
const NUMBER_SIZES: [Pixels; 6] = [
    tokens::TEXT_LARGE_TITLE,
    tokens::TEXT_HEADING,
    tokens::TEXT_TITLE,
    tokens::TEXT_BODY,
    tokens::TEXT_SMALL,
    tokens::TEXT_META,
];
const NUMBER_LINE: f32 = 1.2;

/// A large number on one line, in smaller letters where it has no room: half of it would read as another number. It is as
/// high in all sizes, so that what stands under it lines up with its neighbours.
pub(crate) fn large_number(text: SharedString) -> Div {
    let shown = text.clone();
    let shown = canvas(
        move |b, window, cx| {
            let line: SharedString = shown.replace('\n', " ").into();
            let fits = |size: &Pixels| line_width(line.clone(), *size, window) <= b.size.width + px(0.5);
            let size = NUMBER_SIZES.into_iter().find(fits);
            let number = div()
                .flex()
                .flex_col()
                .justify_end()
                .size_full()
                .text_size(size.unwrap_or(tokens::TEXT_META))
                // What is too long for the smallest letters goes over more lines.
                .when(size.is_some(), |d| d.whitespace_nowrap())
                .child(said(shown));
            let mut number = number.into_any_element();
            number.prepaint_as_root(b.origin, b.size.map(AvailableSpace::Definite), window, cx);
            number
        },
        |_, mut number, window, cx| number.paint(window, cx),
    );
    div()
        .text_size(NUMBER_SIZES[0])
        .line_height(relative(NUMBER_LINE))
        .child(Line {
            text,
            least: px(0.),
            shown: shown.size_full().into_any_element(),
        })
}

// `cut` in a part whose own name says the text.
pub(crate) fn cut_named(text: SharedString) -> Stateful<Div> {
    cut_as(text.clone(), text)
}

/// [`cut`] for the title of a page, which a screen reader finds as a heading of level 1.
pub(crate) fn cut_heading(text: SharedString) -> Stateful<Div> {
    cut_as(text.clone(), crate::said::heading(text, 1))
}

fn cut_as(text: SharedString, shown: impl IntoElement) -> Stateful<Div> {
    shortened(ElementId::Name(text.clone()), text, shown, too_wide).whitespace_nowrap()
}

/// A title over a muted line, filling the row. In a narrow row the title keeps 96px, or all of a shorter one, and the
/// other parts are cut. Plain text shows in full in a tooltip where it is cut. A
/// [`row`](crate::kit::row) without an `aria_label` takes a plain title as its name.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::row("oslo", c).child(kit::lines("Oslo", Some("3 nights".into()), c))
/// # }
/// ```
pub fn lines(title: impl Into<Title>, meta: Option<String>, c: &Colors) -> Div {
    let title = title.into();
    let drawn = matches!(title, Title::Drawn(_));
    let title = match title {
        Title::Text(text) => {
            let shown = cut_as(text.clone(), said(text.clone()).naming()).text_color(c.fg_strong);
            Line::new(text, NAME_W, shown).into_any_element()
        }
        Title::Drawn(el) => div()
            .text_color(c.fg_strong)
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .child(el)
            .into_any_element(),
    };
    div()
        .flex()
        .flex_col()
        .flex_1()
        // Without one it is that of the title.
        .when(drawn, |d| d.min_w(NAME_W))
        .gap(px(1.))
        .child(title)
        .children(meta.filter(|m| !m.is_empty()).map(|m| {
            div()
                .text_size(tokens::TEXT_SMALL)
                .text_color(c.fg_muted)
                .child(Line::new(m.clone().into(), px(0.), cut(m)))
        }))
}

/// Trailing muted text in a row, which leaves the title most of the width and gives way in a narrow row. It shows in full in a tooltip where it is cut.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::meta("3 nights", c.fg_muted)
/// # }
/// ```
pub fn meta(text: impl Into<SharedString>, color: Hsla) -> Div {
    let text = text.into();
    div()
        .flex_grow_0()
        .flex_shrink_1()
        .max_w(relative(0.4))
        .text_size(tokens::TEXT_SMALL)
        .text_color(color)
        .child(Line::new(text.clone(), VALUE_W, cut(text)))
}

/// The time or number at the end of a row, in a column of one width so that the rows line up.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::end("22 Dec", c.fg_muted)
/// # }
/// ```
pub fn end(text: impl Into<SharedString>, color: Hsla) -> Div {
    meta(text, color)
        .w(END_W)
        // The empty part of the column goes before a mark beside it is cut.
        .flex_shrink(50.)
        .text_right()
        .font_features(tokens::even_digits())
}

/// A tinted capsule: status, counts, schedules. It shows in full in a tooltip where a narrow row cuts it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::pill("Booked", c.ok)
/// # }
/// ```
pub fn pill(text: impl Into<SharedString>, tone: Hsla) -> Div {
    let text = text.into();
    div()
        .flex()
        .items_center()
        .h(px(20.))
        .px(tokens::SPACE_8)
        .rounded_full()
        .bg(tone.opacity(0.1))
        .text_size(tokens::TEXT_META)
        .font_weight(FontWeight::MEDIUM)
        .text_color(tone)
        .child(Line::new(text.clone(), PILL_W, cut(text)))
}

/// The round check of a task row; done fills it with the primary colour and a tick. A screen reader is told the state
/// with the row around it, unless that row has an `aria_toggled`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(done: bool, c: &Colors) -> impl IntoElement {
/// kit::check(done, c)
/// # }
/// ```
pub fn check(done: bool, c: &Colors) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(18.))
        .rounded_full()
        .border(px(1.5))
        .relative()
        .child(done_mark(done))
        .when(done, |d| {
            d.bg(c.primary)
                .border_color(c.primary)
                .child(icon("check", px(12.), c.on_primary))
        })
        .when(!done, |d| d.border_color(c.control).hover(|d| d.border_color(c.accent)))
}

/// The mark before an answer in a card of its own: round, or with `several` a box that others can be on beside. The card
/// tells a screen reader whether it is picked. In a form, use `Choices::radio` or a `Checkbox`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(picked: bool, c: &Colors) -> impl IntoElement {
/// kit::pick_mark(picked, false, c)
/// # }
/// ```
pub fn pick_mark(on: bool, several: bool, c: &Colors) -> Div {
    let mark = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(tokens::MARK)
        .border_color(if on { c.primary } else { c.control });
    if several {
        return mark.rounded(tokens::R_ROW).border_1().when(on, |d| {
            d.bg(c.primary).child(icon("check", tokens::ICON_SMALL, c.on_primary))
        });
    }
    mark.rounded_full().border(if on { px(5.) } else { tokens::LINE })
}

/// What follows the pointer while a row or card is dragged: its name in a small card. Return it from `on_drag`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::row("oslo", c)
///     .child("Oslo")
///     .on_drag("oslo", |_, _, _, cx| cx.new(|_| kit::Dragged::new("Oslo")))
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct Dragged(SharedString);

impl Dragged {
    /// The name of what is dragged.
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self(name.into())
    }
}

impl Render for Dragged {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        div()
            .max_w(tokens::W_LIST)
            .px(tokens::SPACE_12)
            .py(tokens::SPACE_6)
            .rounded(tokens::R_CARD)
            .border_1()
            .border_color(c.border_strong)
            .bg(c.surf_overlay)
            .shadow_md()
            .text_size(tokens::TEXT_SMALL)
            .text_color(c.fg_strong)
            .truncate()
            .child(self.0.clone())
    }
}

/// A small square icon tile leading a row.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::tile("calendar", c.hue_teal)
/// # }
/// ```
pub fn tile(name: &str, tone: Hsla) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded(px(7.))
        .bg(tone.opacity(0.14))
        .child(icon(name, px(15.), tone))
}
