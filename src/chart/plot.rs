use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::Cursor;
use super::axis::{Scale, between, dates, log_range, log_steps, range, steps};
use super::series::{GAP, Series, one_side, pointed, runs};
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

/// The small line of a table row: green or red by the direction, muted when it is unknown. It leaves out what is not a
/// finite number.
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

fn shape(text: String, font_size: Pixels, color: Hsla, window: &Window) -> ShapedLine {
    let mut run = window.text_style().to_run(text.len());
    run.color = color;
    window.text_system().shape_line(text.into(), font_size, &[run], None)
}

// The drawing. An element of its own, since its height and dates depend on the width it gets.
pub(super) struct Plot {
    pub cursor: Entity<Cursor>,
    pub series: Vec<Series>,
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
    fn area(&self, s: &Series, scale: &Scale, base: f64, up: bool, window: &mut Window) {
        if !s.points.iter().any(|p| if up { p.1 > base } else { p.1 < base }) {
            return;
        }
        let mut path = PathBuilder::fill();
        for run in runs(&s.points).filter(|r| r.len() > 1) {
            path.move_to(scale.at(run[0].0 as f64, base));
            for (day, v) in one_side(run, base, up) {
                path.line_to(scale.at(day, v));
            }
            path.line_to(scale.at(run[run.len() - 1].0 as f64, base));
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

    fn series(&self, s: &Series, scale: &Scale, window: &mut Window) {
        let at = |p: &(i64, f64)| scale.at(p.0 as f64, p.1);
        for pair in s.points.windows(2).filter(|w| w[1].0 - w[0].0 > GAP) {
            let mut dash = PathBuilder::stroke(px(2.)).dash_array(&[px(4.), px(4.)]);
            dash.move_to(at(&pair[0]));
            dash.line_to(at(&pair[1]));
            if let Ok(path) = dash.build() {
                window.paint_path(path, self.c.chart_grid);
            }
        }
        for run in runs(&s.points) {
            match run {
                [one] => dot(at(one), px(if s.points.len() == 1 { 4. } else { 2. }), s.color, window),
                _ => line(&run.iter().map(at).collect::<Vec<_>>(), 2., s.color, window),
            }
        }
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
        let on_log = self.log.then(|| log_range(shown.iter().copied())).flatten();
        let log = on_log.is_some();
        let (lo, hi) = on_log
            .or_else(|| self.within.and_then(|w| between(w, self.percent)))
            .or_else(|| range(shown, self.percent))?;
        let lines = if log {
            log_steps(lo, hi)
        } else {
            steps(lo, hi, self.percent)
        };
        let text = |t: String| shape(t, tokens::TEXT_META, self.c.fg_muted, window);
        let values: Vec<_> = lines.into_iter().map(|v| (v, text((self.format)(v)))).collect();
        let gutter = values.iter().map(|(_, t)| t.width()).fold(px(0.), Pixels::max) + GUTTER;
        let n = if bounds.size.width >= WIDE { 5 } else { 3 };
        let dates = dates(first, last, n).into_iter().map(|(d, t)| (d, text(t))).collect();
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
            let text = shape(hooks().strings.no_values.into(), tokens::TEXT_SMALL, c.fg_muted, window);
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
        if let Some(v) = self.baseline {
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
        for s in &self.series {
            self.series(s, &scale, window);
        }
        if let Some(day) = self.day {
            let x = scale.at(day as f64, 0.).x.round();
            let bounds = Bounds::new(point(x, plot.top()), size(px(1.), plot.size.height));
            window.paint_quad(fill(bounds, c.fg_muted));
            for s in &self.series {
                if let Some((d, v)) = s.at(day) {
                    let at = scale.at(d as f64, v);
                    dot(at, px(6.), c.surf_bg, window);
                    dot(at, px(4.), s.color, window);
                }
            }
        }
        // Over the pointed day's dot, so a trade stays visible while it is read.
        let mut trades = vec![];
        if let Some(s) = self.series.first() {
            for (day, up) in &self.marks {
                if let Some(p) = s.points.iter().find(|p| p.0 >= *day) {
                    triangle(scale.at(p.0 as f64, p.1), *up, &c, window);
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
