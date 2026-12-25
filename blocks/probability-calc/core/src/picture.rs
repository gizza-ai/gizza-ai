//! The distribution as an SVG picture with the asked area shaded.

use crate::dist::{Dist, Prob};
use crate::{sig, Report};

const W: f64 = 720.0;
const H: f64 = 320.0;
const LEFT: f64 = 64.0;
const RIGHT: f64 = 20.0;
const TOP: f64 = 66.0;
const BOTTOM: f64 = 48.0;
const INK: &str = "#0b0b0b";
const MUTED: &str = "#52514e";
const GRID: &str = "#e4e3df";
const SHADED: &str = "#2a78d6";
const PLAIN: &str = "#c9c7c0";
/// More counts than this are drawn as a curve instead of bars.
const MAX_BARS: f64 = 60.0;
const POINTS: usize = 240;

/// Round numbers from lo to hi, about `count` of them.
fn ticks(lo: f64, hi: f64, count: f64, whole: bool) -> Vec<f64> {
    let raw = (hi - lo) / count;
    let power = 10f64.powf(raw.log10().floor());
    let mut step = [1.0, 2.0, 5.0, 10.0].iter().map(|m| m * power).find(|s| *s >= raw).unwrap_or(10.0 * power);
    if whole {
        step = step.max(1.0);
    }
    let first = (lo / step).ceil();
    (0..30).map(|i| (first + i as f64) * step).take_while(|v| *v <= hi + step * 1e-9).collect()
}

/// The part of the axis to draw: nearly everything, but not the far ends of
/// heavy tails, which would squeeze the rest into a spike.
fn window(d: &Dist) -> Option<(f64, f64)> {
    let q = |p: f64| d.quantile(Prob::new(p, 1.0 - p));
    let (low, q1, mid, q3, high) = (q(0.0005)?, q(0.25)?, q(0.5)?, q(0.75)?, q(0.9995)?);
    let reach = 6.0 * (q3 - q1);
    let (lo, hi) = if reach > 0.0 { (low.max(mid - reach), high.min(mid + reach)) } else { (low, high) };
    // Start at 0 if that is close anyway.
    let lo = if lo > 0.0 && d.support().0 == 0.0 && lo < 0.25 * (hi - lo) { 0.0 } else { lo };
    if d.discrete() {
        Some((lo.floor() - 1.0, hi.ceil() + 1.0))
    } else {
        (hi > lo).then_some((lo, hi))
    }
}

impl Report {
    /// Empty if the distribution cannot be drawn at a readable scale.
    pub fn svg(&self) -> String {
        let d = &self.dist;
        let Some((lo, hi)) = window(d) else { return String::new() };
        let bars = d.discrete() && hi - lo <= MAX_BARS;
        let xs: Vec<f64> = if bars {
            (0..=(hi - lo) as usize).map(|i| lo + i as f64).collect()
        } else {
            (0..=POINTS).map(|i| lo + (hi - lo) * i as f64 / POINTS as f64).map(|x| if d.discrete() { x.round() } else { x }).collect()
        };
        // A curve that goes to infinity at 0 is cut off at the top.
        let low = if d.density(d.support().0.max(lo)).is_finite() { lo } else { d.quantile(Prob::new(0.25, 0.75)).unwrap_or(lo) };
        let top = xs.iter().filter(|x| **x >= low).map(|x| d.density(*x)).fold(d.density(low), f64::max);
        if !top.is_finite() || top <= 0.0 {
            return String::new();
        }
        let y_max = top * 1.08;
        let (pw, ph) = (W - LEFT - RIGHT, H - TOP - BOTTOM);
        let px = |x: f64| LEFT + (x - lo) / (hi - lo) * pw;
        let py = |y: f64| TOP + ph * (1.0 - (y / y_max).min(1.0));
        let base = py(0.0);

        let text = |x: f64, y: f64, size: u32, anchor: &str, color: &str, body: &str| {
            let body = body.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
            format!("<text x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"{size}\" text-anchor=\"{anchor}\" fill=\"{color}\">{body}</text>")
        };
        let title = self.distribution.replace('&', "&amp;").replace('<', "&lt;");
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {W} {H}\" width=\"{W}\" height=\"{H}\" role=\"img\" font-family=\"system-ui, -apple-system, 'Segoe UI', Roboto, 'DejaVu Sans', sans-serif\"><title>{title}</title><rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>"
        );
        out += &format!("<g font-weight=\"600\">{}</g>", text(20.0, 26.0, 15, "start", INK, &self.distribution));
        for v in ticks(0.0, y_max, 4.0, false) {
            out += &format!("<path d=\"M{LEFT} {:.1}H{:.1}\" stroke=\"{GRID}\"/>", py(v), W - RIGHT);
            out += &text(LEFT - 8.0, py(v) + 4.0, 12, "end", MUTED, &sig(v, 6));
        }
        for v in ticks(lo, hi, 8.0, d.discrete()) {
            if v >= d.support().0 {
                out += &text(px(v), base + 18.0, 12, "middle", MUTED, &sig(v, 10));
            }
        }
        let y_name = if d.discrete() { "P(X = x)" } else { "Density" };
        out += &text(LEFT + pw / 2.0, H - 10.0, 12, "middle", MUTED, "x");
        out += &text(20.0, TOP - 8.0, 12, "start", MUTED, y_name);

        let inside = |x: f64| self.shaded.iter().any(|(a, b)| *a <= x && x <= *b);
        let mut visible = false;
        if bars {
            let width = (pw / (hi - lo) - 2.0).clamp(2.0, 40.0);
            for x in &xs {
                let y = py(d.density(*x));
                visible |= inside(*x) && base - y > 0.1;
                let color = if inside(*x) { SHADED } else { PLAIN };
                if base - y > 0.05 {
                    out += &format!("<rect x=\"{:.1}\" y=\"{y:.1}\" width=\"{width:.1}\" height=\"{:.1}\" fill=\"{color}\"/>", px(*x) - width / 2.0, base - y);
                }
            }
        } else {
            let area = |points: &[f64]| -> String {
                let mut p = format!("M{:.1} {base:.1}", px(points[0]));
                for x in points {
                    p += &format!("L{:.1} {:.1}", px(*x), py(d.density(*x)));
                }
                p + &format!("L{:.1} {base:.1}Z", px(points[points.len() - 1]))
            };
            out += &format!("<path d=\"{}\" fill=\"{PLAIN}\" fill-opacity=\"0.45\"/>", area(&xs));
            for (a, b) in &self.shaded {
                let (a, b) = (a.max(lo), b.min(hi));
                if a > b {
                    continue;
                }
                visible = true;
                let mut points = vec![a];
                points.extend(xs.iter().copied().filter(|x| *x > a && *x < b));
                points.push(b);
                // At least a thin line for a single count.
                out += &format!("<path d=\"{}\" fill=\"{SHADED}\" stroke=\"{SHADED}\" stroke-width=\"1\"/>", area(&points));
            }
            let curve: Vec<String> = xs.iter().map(|x| format!("{:.1} {:.1}", px(*x), py(d.density(*x)))).collect();
            out += &format!("<path d=\"M{}\" fill=\"none\" stroke=\"{INK}\" stroke-width=\"1.5\"/>", curve.join("L"));
        }
        out += &format!("<path d=\"M{LEFT} {base:.1}H{:.1}\" stroke=\"{MUTED}\"/>", W - RIGHT);

        let short = self.answer.split([',', ':']).next().unwrap_or("");
        let answer = if self.quantiles.is_some() { short.trim().to_string() } else { self.answer.split(" (").next().unwrap_or("").to_string() };
        let caption = match (self.shaded.is_empty(), visible) {
            (true, _) => String::new(),
            (_, true) => format!("Blue: {answer}"),
            (_, false) => format!("{answer}: too small or too far out to see here"),
        };
        out += &text(W - RIGHT, 48.0, 13, "end", INK, &caption);
        out + "</svg>"
    }
}
