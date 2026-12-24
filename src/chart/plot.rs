use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::Cursor;
use super::axis::{Edge, Scale, between, dates, log_range, log_steps, range, steps};
use super::series::{Series, Stroke, pointed};
use crate::colours::Colors;
use crate::hooks::hooks;
use crate::tokens;

// From this width the chart is higher and has more dates.
const WIDE: Pixels = px(700.);
const TEXT_H: Pixels = px(16.);
const DATES_H: Pixels = px(24.);
const GUTTER: Pixels = px(8.);
// How close to a trade's triangle the mouse points at it.
const TRADE: Pixels = px(6.);
const AREA: f32 = 0.18;
const LINE: f32 = 2.;
// Half an arrow at the edge, with its ring.
const ARROW: Pixels = px(7.);
// Between two arrows of a line at one edge, at least.
const ARROWS: Pixels = px(16.);
// How far from the edge a trade stands when its value is past it: below the arrow.
const TRADE_IN: Pixels = px(16.);
// The piece of a line in the legend.
const KEY_W: Pixels = px(28.);
const KEY_H: Pixels = px(8.);

/// The small line of a table row: green or red by the direction, muted when it is unknown. It leaves out what is not a
/// finite number. A screen reader does not find it, so put the number or the change beside it as text.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::chart;
/// # fn example(c: &Colors) -> impl IntoElement {
/// chart::spark(&[1., 3., 2., 5.], Some(true), c)
/// # }
/// ```
pub fn spark(closes: &[f64], up: Option<bool>, c: &Colors) -> AnyElement {
    let closes: Vec<f64> = closes.iter().copied().filter(|v| v.is_finite()).collect();
    let color = match up {
        Some(true) => c.gain,
        Some(false) => c.loss,
        None => c.fg_muted,
    };
    canvas(
        |_, _, _| {},
        move |b, (), window, _| {
            let lo = closes.iter().copied().fold(f64::INFINITY, f64::min);
            let hi = closes.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let room = b.size.height - px(4.);
            let n = closes.len().saturating_sub(1).max(1);
            let at = |(i, v): (usize, &f64)| {
                // A flat line runs through the middle.
                let span = hi / 2. - lo / 2.;
                let up = if span > 0. { (v / 2. - lo / 2.) / span } else { 0.5 };
                point(
                    b.left() + b.size.width * (i as f32 / n as f32),
                    b.bottom() - px(2.) - room * up as f32,
                )
            };
            let points: Vec<_> = closes.iter().enumerate().map(at).collect();
            line(&points, 1.5, color, window);
        },
    )
    .flex_none()
    .w(px(64.))
    .h(px(24.))
    .into_any_element()
}

fn line(points: &[Point<Pixels>], width: f32, color: Hsla, window: &mut Window) {
    let Some((first, rest)) = points.split_first().filter(|(_, r)| !r.is_empty()) else {
        return;
    };
    let mut path = PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(StrokeOptions {
        line_width: width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    }));
    path.move_to(*first);
    for p in rest {
        path.line_to(*p);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

// A line in its stroke.
fn stroked(points: &[Point<Pixels>], stroke: Stroke, color: Hsla, window: &mut Window) {
    let pattern = stroke.pattern();
    if pattern.is_empty() {
        return line(points, LINE, color, window);
    }
    let seen = window.content_mask().bounds;
    let mut path = PathBuilder::stroke(px(LINE)).with_style(PathStyle::Stroke(StrokeOptions {
        line_width: LINE,
        line_join: LineJoin::Round,
        ..Default::default()
    }));
    for dash in dashes(points, pattern, seen.top(), seen.bottom()) {
        path.move_to(dash[0]);
        for p in &dash[1..] {
            path.line_to(*p);
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

// The dashes along a line, measured on the line itself: they go on over its points, however close these are. Between
// `top` and `bottom` only, since a value far outside the chart would have dashes without end.
fn dashes(points: &[Point<Pixels>], pattern: &[f32], top: Pixels, bottom: Pixels) -> Vec<Vec<Point<Pixels>>> {
    let whole: f32 = pattern.iter().sum();
    let (mut part, mut left) = (0, pattern[0]);
    let mut out: Vec<Vec<Point<Pixels>>> = vec![];
    // Whether the last dash goes on.
    let mut open = false;
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let (dx, dy) = (f32::from(b.x - a.x), f32::from(b.y - a.y));
        let long = dx.hypot(dy);
        if !long.is_finite() {
            open = false;
            continue;
        }
        let (from, to) = if dy == 0. {
            (0., 1.)
        } else {
            let (s, t) = ((top - a.y) / px(dy), (bottom - a.y) / px(dy));
            (s.min(t).clamp(0., 1.), s.max(t).clamp(0., 1.))
        };
        // First what lies before the part in view, then that part, then the rest.
        let shown = ((to - from) * long).min(dx.abs() + f32::from(bottom - top).abs());
        for (start, length, draws) in [
            (0., from * long % whole, false),
            (from * long, shown, true),
            (0., (1. - to) * long % whole, false),
        ] {
            let at = |d: f32| point(a.x + px(dx * (d / long)), a.y + px(dy * (d / long)));
            let mut done = 0.;
            while done < length {
                let step = left.min(length - done);
                if draws && part % 2 == 0 {
                    if !open {
                        out.push(vec![at(start + done)]);
                    }
                    if let Some(dash) = out.last_mut() {
                        dash.push(at(start + done + step));
                    }
                }
                open = draws && part % 2 == 0 && step < left;
                done += step;
                if step < left {
                    left -= step;
                } else {
                    part = (part + 1) % pattern.len();
                    left = pattern[part];
                }
            }
        }
    }
    out
}

// The piece of a line that stands before its name in the legend.
pub(super) fn key(stroke: Stroke, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, (), window, _| {
            let y = b.center().y;
            stroked(&[point(b.left(), y), point(b.right(), y)], stroke, color, window);
        },
    )
    .flex_none()
    .w(KEY_W)
    .h(KEY_H)
}

fn dot(at: Point<Pixels>, r: Pixels, color: Hsla, window: &mut Window) {
    let bounds = Bounds::new(point(at.x - r, at.y - r), size(r * 2., r * 2.));
    window.paint_quad(fill(bounds, color).corner_radii(r));
}

// A trade: a triangle with a ring in the page's colour.
fn triangle(at: Point<Pixels>, up: bool, c: &Colors, window: &mut Window) {
    let way = if up { 1. } else { -1. };
    let corner = |x: f32, y: f32| point(at.x + px(x), at.y + px(y * way));
    let corners = [corner(0., -5.), corner(5., 4.), corner(-5., 4.)];
    line(&[corners[0], corners[1], corners[2], corners[0]], 4., c.surf_bg, window);
    let mut path = PathBuilder::fill();
    path.add_polygon(&corners, true);
    if let Ok(path) = path.build() {
        window.paint_path(path, c.fg);
    }
}

// An arrow inside the edge that a line goes past, with a ring in the page's colour. `tip` is on the edge.
fn arrow(tip: Point<Pixels>, edge: Edge, color: Hsla, c: &Colors, window: &mut Window) {
    let way = if edge == Edge::Top { 1. } else { -1. };
    let corner = |x: f32, y: f32| point(tip.x + px(x), tip.y + px(y * way));
    let corners = [corner(-4., 7.), corner(0., 3.), corner(4., 7.)];
    line(&corners, 6., c.surf_bg, window);
    line(&corners, LINE, color, window);
}

// A line held between two heights: what lies past one is flat on it.
fn held(points: &[Point<Pixels>], top: Pixels, bottom: Pixels) -> Vec<Point<Pixels>> {
    let mut out: Vec<Point<Pixels>> = vec![];
    for (i, b) in points.iter().enumerate() {
        if let Some(a) = i.checked_sub(1).map(|i| points[i]) {
            let edges = if a.y < b.y { [top, bottom] } else { [bottom, top] };
            for y in edges {
                if (a.y < y && y < b.y) || (b.y < y && y < a.y) {
                    out.push(point(a.x + (b.x - a.x) * ((y - a.y) / (b.y - a.y)), y));
                }
            }
        }
        out.push(point(b.x, b.y.max(top).min(bottom)));
    }
    out
}

// `even` is for numbers that stand under each other.
fn shape(text: String, font_size: Pixels, color: Hsla, even: bool, window: &Window) -> ShapedLine {
    let mut run = window.text_style().to_run(text.len());
    run.color = color;
    if even {
        run.font.features = tokens::even_digits();
    }
    window.text_system().shape_line(text.into(), font_size, &[run], None)
}

// The drawing. An element of its own, since its height and dates depend on the width it gets.
pub(super) struct Plot {
    pub cursor: Entity<Cursor>,
    pub series: Vec<Series>,
    pub strokes: Vec<Stroke>,
    pub days: Rc<[i64]>,
    pub day: Option<i64>,
    pub format: fn(f64) -> String,
    pub percent: bool,
    pub baseline: Option<f64>,
    pub within: Option<(f64, f64)>,
    pub log: bool,
    pub marks: Vec<(i64, bool)>,
    pub c: Colors,
}

pub(super) struct Frame {
    scale: Scale,
    hitbox: Hitbox,
    values: Vec<(f64, ShapedLine)>,
    dates: Vec<(i64, ShapedLine)>,
}

impl Plot {
    // The area between a line and `base`, on one side of it.
    fn area(&self, s: &Series, scale: &Scale, base: f64, up: bool, window: &mut Window) {
        if !s.points.iter().any(|p| if up { p.1 > base } else { p.1 < base }) {
            return;
        }
        let (top, bottom) = (scale.plot.top(), scale.plot.bottom());
        let base = scale.at(0., base).y.max(top).min(bottom);
        let (top, bottom) = if up { (top, base) } else { (base, bottom) };
        if top >= bottom {
            return;
        }
        let mut path = PathBuilder::fill();
        for run in s.runs().filter(|r| r.len() > 1) {
            let points: Vec<_> = run.iter().map(|p| scale.at(p.0 as f64, p.1)).collect();
            path.move_to(point(points[0].x, base));
            for p in held(&points, top, bottom) {
                path.line_to(p);
            }
            path.line_to(point(points[points.len() - 1].x, base));
            path.close();
        }
        // The first stop is at the bottom.
        let (low, high) = if up { (0., AREA) } else { (AREA, 0.) };
        let shade = linear_gradient(
            0.,
            linear_color_stop(s.color.opacity(low), 0.),
            linear_color_stop(s.color.opacity(high), 1.),
        );
        if let Ok(path) = path.build() {
            window.paint_path(path, shade);
        }
    }

    fn series(&self, s: &Series, stroke: Stroke, scale: &Scale, window: &mut Window) {
        let at = |p: &(i64, f64)| scale.at(p.0 as f64, p.1);
        let runs: Vec<_> = s.runs().collect();
        // Room for the width of a line on the edge.
        let mut seen = scale.plot.dilate(px(LINE / 2.));
        seen.origin.x -= GUTTER;
        seen.size.width += GUTTER * 2.;
        window.with_content_mask(Some(ContentMask { bounds: seen }), |window| {
            for pair in runs.windows(2) {
                let mut dash = PathBuilder::stroke(px(2.)).dash_array(&[px(4.), px(4.)]);
                dash.move_to(at(&pair[0][pair[0].len() - 1]));
                dash.line_to(at(&pair[1][0]));
                if let Ok(path) = dash.build() {
                    window.paint_path(path, self.c.chart_grid);
                }
            }
            for run in runs.iter().filter(|r| r.len() > 1) {
                stroked(&run.iter().map(at).collect::<Vec<_>>(), stroke, s.color, window);
            }
        });
        for run in runs {
            if let [one] = run
                && scale.past(one.1).is_none()
            {
                dot(at(one), px(if s.points.len() == 1 { 4. } else { 2. }), s.color, window);
            }
        }
    }

    // Where a line goes on past an edge: at the pointed day, and at the farthest value of each stretch out there.
    fn arrows(&self, s: &Series, scale: &Scale) -> Vec<(Point<Pixels>, Edge)> {
        let far = |v: f64| (v - scale.hi).max(scale.lo - v);
        let stretches = s.points.chunk_by(|a, b| scale.past(a.1) == scale.past(b.1));
        let farthest = stretches.filter_map(|part| part.iter().copied().max_by(|a, b| far(a.1).total_cmp(&far(b.1))));
        let mut out: Vec<(Point<Pixels>, Edge)> = vec![];
        for (day, v) in self.day.and_then(|day| s.at(day)).into_iter().chain(farthest) {
            let Some(edge) = scale.past(v) else { continue };
            let y = match edge {
                Edge::Top => scale.plot.top(),
                Edge::Foot => scale.plot.bottom(),
            };
            // Whole at the first and the last day too.
            let (left, right) = (scale.plot.left() + ARROW, scale.plot.right() - ARROW);
            let tip = point(scale.at(day as f64, v).x.min(right).max(left), y);
            if out.iter().all(|(p, e)| *e != edge || (p.x - tip.x).abs() >= ARROWS) {
                out.push((tip, edge));
            }
        }
        out
    }
}

impl Element for Plot {
    type RequestLayoutState = ();
    type PrepaintState = Option<Frame>;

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
    ) -> (LayoutId, ()) {
        let mut style = Style {
            flex_shrink: 0.,
            ..Default::default()
        };
        style.size.width = relative(1.).into();
        let id = window.request_measured_layout(style, |known, room, _, _| {
            let w = known.width.unwrap_or(match room.width {
                AvailableSpace::Definite(w) => w,
                _ => px(0.),
            });
            size(w, px(if w >= WIDE { 240. } else { 180. }) + DATES_H)
        });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Frame> {
        // A day left behind when the page scrolled, changed or lost the keys.
        let k = self.cursor.read(cx);
        let held = if k.keys {
            k.focus.is_focused(window)
        } else {
            bounds.contains(&window.mouse_position())
        };
        if k.day.is_some() && !held {
            let cursor = self.cursor.clone();
            window.defer(cx, move |_, cx| cursor.update(cx, |k, cx| k.set(None, false, cx)));
        }
        let (first, last) = (*self.days.first()?, *self.days.last()?);
        let points = self.series.iter().flat_map(|s| s.points.iter().map(|p| p.1));
        let shown: Vec<f64> = points.chain(self.baseline).collect();
        let within = self.within.filter(|(lo, hi)| lo.is_finite() && hi.is_finite());
        let on_log = match within {
            _ if !self.log => None,
            Some(ends) => between(ends, self.percent, true),
            None => log_range(shown.iter().copied()),
        };
        let log = on_log.is_some();
        let (lo, hi) = on_log
            .or_else(|| between(within?, self.percent, false))
            .or_else(|| range(shown, self.percent))?;
        let lines = if log {
            log_steps(lo, hi)
        } else {
            steps(lo, hi, self.percent)
        };
        let text = |t: String, even| shape(t, tokens::TEXT_META, self.c.fg_muted, even, window);
        let values: Vec<_> = lines.into_iter().map(|v| (v, text((self.format)(v), true))).collect();
        let gutter = values.iter().map(|(_, t)| t.width()).fold(px(0.), Pixels::max) + GUTTER;
        let n = if bounds.size.width >= WIDE { 5 } else { 3 };
        let dates = dates(first, last, n)
            .into_iter()
            .map(|(d, t)| (d, text(t, false)))
            .collect();
        let plot = size(
            (bounds.size.width - gutter).max(px(0.)),
            (bounds.size.height - DATES_H).max(px(0.)),
        );
        Some(Frame {
            scale: Scale {
                plot: Bounds::new(bounds.origin, plot),
                first,
                last,
                lo,
                hi,
                log,
            },
            hitbox: window.insert_hitbox(bounds, HitboxBehavior::Normal),
            values,
            dates,
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        frame: &mut Option<Frame>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let c = self.c;
        let Some(f) = frame.take() else {
            let text = shape(
                hooks().strings.no_values.into(),
                tokens::TEXT_SMALL,
                c.fg_muted,
                false,
                window,
            );
            let at = point(bounds.center().x - text.width() / 2., bounds.center().y - TEXT_H / 2.);
            let _ = text.paint(at, TEXT_H, TextAlign::Left, None, window, cx);
            return;
        };
        let (scale, plot) = (f.scale, f.scale.plot);
        let rule = |v: f64, window: &mut Window| {
            let y = scale.at(0., v).y.round();
            let bounds = Bounds::new(point(plot.left(), y), size(plot.size.width, px(1.)));
            window.paint_quad(fill(bounds, c.chart_grid));
        };
        for (v, text) in &f.values {
            rule(*v, window);
            let at = point(plot.right() + GUTTER, scale.at(0., *v).y - TEXT_H / 2.);
            let _ = text.paint(at, TEXT_H, TextAlign::Left, None, window, cx);
        }
        if let Some(v) = self.baseline.filter(|v| scale.past(*v).is_none()) {
            rule(v, window);
        }
        for (day, text) in &f.dates {
            let end = (plot.right() - text.width()).max(plot.left());
            let x = (scale.at(*day as f64, 0.).x - text.width() / 2.)
                .max(plot.left())
                .min(end);
            let at = point(x, bounds.bottom() - TEXT_H);
            let _ = text.paint(at, TEXT_H, TextAlign::Left, None, window, cx);
        }
        if let [s] = &self.series[..] {
            if self.percent {
                self.area(s, &scale, 0., true, window);
                self.area(s, &scale, 0., false, window);
            } else {
                self.area(s, &scale, scale.lo, true, window);
            }
        }
        for (s, stroke) in self.series.iter().zip(&self.strokes) {
            self.series(s, *stroke, &scale, window);
        }
        if let Some(day) = self.day {
            let x = scale.at(day as f64, 0.).x.round();
            let bounds = Bounds::new(point(x, plot.top()), size(px(1.), plot.size.height));
            window.paint_quad(fill(bounds, c.fg_muted));
            for s in &self.series {
                if let Some((d, v)) = s.at(day).filter(|p| scale.past(p.1).is_none()) {
                    let at = scale.at(d as f64, v);
                    dot(at, px(6.), c.surf_bg, window);
                    dot(at, px(4.), s.color, window);
                }
            }
        }
        for s in &self.series {
            for (tip, edge) in self.arrows(s, &scale) {
                arrow(tip, edge, s.color, &c, window);
            }
        }
        // Over the pointed day's dot, so a trade stays visible while it is read.
        let mut trades = vec![];
        if let Some(s) = self.series.first() {
            for (day, up) in &self.marks {
                if let Some(p) = s.points.iter().find(|p| p.0 >= *day) {
                    let mut at = scale.at(p.0 as f64, p.1);
                    match scale.past(p.1) {
                        Some(Edge::Top) => at.y = plot.top() + TRADE_IN,
                        Some(Edge::Foot) => at.y = plot.bottom() - TRADE_IN,
                        None => {}
                    }
                    triangle(at, *up, &c, window);
                    trades.push(p.0);
                }
            }
        }
        let (cursor, days, hitbox) = (self.cursor.clone(), self.days.clone(), f.hitbox);
        window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            let over = hitbox.is_hovered(window);
            let at = scale.day(ev.position.x);
            let reach = scale.day(ev.position.x + TRADE) - at;
            let day = over.then(|| pointed(&days, &trades, at, reach)).flatten();
            cursor.update(cx, |k, cx| {
                if day.is_some() || !k.keys {
                    k.set(day, false, cx);
                }
            });
        });
        let cursor = self.cursor.clone();
        window.on_mouse_event(move |_: &MouseExitEvent, _, _, cx| {
            cursor.update(cx, |k, cx| {
                if !k.keys {
                    k.set(None, false, cx);
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use super::*;

    const PATTERN: [f32; 2] = [11., 6.];

    fn long(dash: &[Point<Pixels>]) -> f32 {
        let step = |w: &[Point<Pixels>]| f32::from(w[1].x - w[0].x).hypot(f32::from(w[1].y - w[0].y));
        dash.windows(2).map(step).sum()
    }

    #[test]
    fn dashes_keep_their_length_over_close_points_and_steep_parts() {
        // Points less than a pixel apart, then a steep zigzag.
        let flat = (0..400).map(|i| point(px(i as f32 * 0.3), px(50.)));
        let steep = (0..40).map(|i| point(px(120. + i as f32), px(if i % 2 == 0 { 50. } else { 10. })));
        let points: Vec<_> = flat.chain(steep).collect();
        let found = dashes(&points, &PATTERN, px(0.), px(100.));
        let (last, whole) = found.split_last().unwrap();
        for dash in whole {
            assert!((long(dash) - PATTERN[0]).abs() < 0.05, "{}", long(dash));
        }
        assert!(long(last) <= PATTERN[0] + 0.05);
        let all = long(&points) / (PATTERN[0] + PATTERN[1]);
        assert_eq!(found.len(), all.ceil() as usize);
        // The gap between two on the flat part.
        let gap = whole[1][0].x - whole[0].last().unwrap().x;
        assert!((f32::from(gap) - PATTERN[1]).abs() < 0.05, "{gap}");
    }

    #[test]
    fn an_area_is_cut_where_its_line_crosses_an_edge() {
        let line = |points: &[(f32, f32)]| points.iter().map(|(x, y)| point(px(*x), px(*y))).collect::<Vec<_>>();
        let of = |points: &[(f32, f32)]| held(&line(points), px(0.), px(10.));
        assert_eq!(of(&[(0., 5.), (4., 15.)]), line(&[(0., 5.), (2., 10.), (4., 10.)]));
        assert_eq!(
            of(&[(0., 15.), (4., -5.)]),
            line(&[(0., 10.), (1., 10.), (3., 0.), (4., 0.)])
        );
        assert_eq!(of(&[(0., 0.), (4., 10.)]), line(&[(0., 0.), (4., 10.)]));
    }

    #[test]
    fn a_value_far_outside_the_chart_has_few_dashes() {
        for far in [1e6, 1e12, 1e30, f32::MAX, f32::INFINITY] {
            let points = [(0., 50.), (10., -far), (20., 50.), (30., 50.)].map(|(x, y)| point(px(x), px(y)));
            let found = dashes(&points, &PATTERN, px(0.), px(100.));
            assert!((1..30).contains(&found.len()), "{far}: {}", found.len());
            assert!(found.iter().flatten().all(|p| f32::from(p.y).is_finite()), "{far}");
        }
    }
}
