//! The result as text, and the path as an SVG picture.
use crate::{sig, At, Path, Solution, Solved};

const COLORS: [&str; 2] = ["#257de0", "#f47230"];
const INK: &str = "#191919";
const MUTED: &str = "#666666";
const GRID: &str = "#e6e6e6";
const W: f64 = 720.0;
const H: f64 = 440.0;

impl Solution {
    fn len(&self, meters: f64) -> String {
        format!("{} {}", sig(meters / self.units.meters()), self.units.length())
    }

    fn speed_text(&self, v: f64) -> String {
        format!("{} {}/s", sig(v / self.units.meters()), self.units.length())
    }

    /// Rounding noise next to a number of this size is 0.
    fn quiet(v: f64, size: f64) -> f64 {
        if v.abs() < 1e-9 * size.abs() { 0.0 } else { v }
    }

    fn with_given(shown: String, given: Option<&String>) -> String {
        match given {
            Some(g) => format!("{shown} ({g})"),
            None => shown,
        }
    }

    fn flight(&self, p: &Path) -> Vec<String> {
        let (h, landing) = (self.height.value, self.landing.value);
        let target = self.solved != Solved::Nothing;
        let mut out = vec![format!("{}: {}", if target { "Distance to the target" } else { "Range" }, self.len(p.range))];
        let top = self.len(p.top);
        let rise = p.top - h;
        out.push(if p.top_time == 0.0 {
            format!("Maximum height: {top}, at the launch (it only goes down)")
        } else {
            let above = if h == 0.0 { String::new() } else { format!(" ({} above the launch)", self.len(rise)) };
            format!("Maximum height: {top}{above}, after {} s at a distance of {}", sig(p.top_time), self.len(p.vx * p.top_time))
        });
        out.push(format!("Flight time: {} s", sig(p.time)));
        match self.at {
            Some(At::Height { y, time, vy }) => {
                let d = self.distance.as_ref().map_or(0.0, |d| d.value);
                let y = Self::quiet(y, p.top.abs().max(h.abs()).max(landing.abs()).max(rise));
                let way = if vy.abs() <= 1e-9 * p.speed { "at the top" } else if vy > 0.0 { "going up" } else { "coming down" };
                out.push(format!("At a distance of {}: height {} after {} s, {way}", self.len(d), self.len(y), sig(time)));
            }
            Some(At::LandedBefore) => {
                let d = self.distance.as_ref().map_or(0.0, |d| d.value);
                out.push(format!("At a distance of {}: not reached, it lands before that", self.len(d)));
            }
            Some(At::Vertical) => out.push("At the distance entered: not reached, the path is vertical".into()),
            None => {}
        }
        let end_vy = Self::quiet(p.end_vy, p.speed);
        let slope = Self::quiet(end_vy.abs().atan2(p.vx).to_degrees(), 1.0);
        let side = if end_vy == 0.0 { "" } else if end_vy < 0.0 { " below the horizontal" } else { " above the horizontal" };
        out.push(format!("Impact: {} at {}°{side}", self.speed_text(p.vx.hypot(end_vy)), sig(slope)));
        out.push(format!("Velocity at launch: horizontal {}, vertical {}", self.speed_text(p.vx), self.speed_text(p.vy)));
        out.push(format!("Velocity at impact: horizontal {}, vertical {}", self.speed_text(p.vx), self.speed_text(end_vy)));
        out.push(format!("Path: {}", self.equation(p)));
        if p.rising() {
            let apex = h + p.vy * p.vy / (2.0 * self.gravity.value);
            out.push(format!("It hits the target on the way up. Without the target it would rise to {}.", self.len(apex)));
        }
        out
    }

    fn equation(&self, p: &Path) -> String {
        if p.vx == 0.0 {
            return "x = 0 (vertical)".into();
        }
        let unit = self.units.meters();
        let slope = p.vy / p.vx;
        let bend = self.gravity.value * unit / (2.0 * p.vx * p.vx);
        let mut out = String::from("y =");
        if self.height.value != 0.0 {
            out += &format!(" {}", sig(self.height.value / unit));
        }
        if slope != 0.0 {
            let sign = match (out.len() > 3, slope < 0.0) {
                (true, true) => " - ",
                (true, false) => " + ",
                (false, true) => " -",
                (false, false) => " ",
            };
            let size = sig(slope.abs());
            out += &format!("{sign}{}x", if size == "1" { "" } else { &size });
        }
        out += if out.len() > 3 { " - " } else { " -" };
        format!("{out}{}x² (x and y in {})", sig(bend), self.units.length())
    }

    fn table(&self, p: &Path) -> String {
        let l = self.units.length();
        let mut out = format!("time_s,x_{l},y_{l},vx_{l}_per_s,vy_{l}_per_s,speed_{l}_per_s\n");
        let last = self.table_points - 1;
        let unit = self.units.meters();
        let size = p.top.abs().max(self.height.value.abs()).max(self.landing.value.abs());
        for i in 0..=last {
            let t = p.time * f64::from(i) / f64::from(last);
            let y = if i == last { self.landing.value } else { p.y(self.height.value, self.gravity.value, t) };
            let vy = Self::quiet(if i == last { p.end_vy } else { p.vy - self.gravity.value * t }, p.speed.max(p.end_vy.abs()));
            let row = [t, p.vx * t / unit, Self::quiet(y, size) / unit, p.vx / unit, vy / unit, p.vx.hypot(vy) / unit];
            out += &row.map(sig).join(",");
            out.push('\n');
        }
        out
    }

    pub fn report(&self) -> String {
        let mut out: Vec<String> = Vec::new();
        let first = &self.paths[0];
        match self.solved {
            Solved::Nothing => {}
            Solved::Speed => out.push(format!("Launch speed needed: {}", self.speed_text(first.speed))),
            Solved::Angle => out.push(match self.paths.get(1) {
                Some(high) => format!("Launch angle needed: {}° (low path) or {}° (high path)", sig(first.angle), sig(high.angle)),
                None => format!("Launch angle needed: {}°", sig(first.angle)),
            }),
        }
        for (i, p) in self.paths.iter().enumerate() {
            if self.paths.len() > 1 {
                out.push(String::new());
                out.push(format!("{} path, {}°", if i == 0 { "Low" } else { "High" }, sig(p.angle)));
            }
            out.extend(self.flight(p));
        }
        out.push(String::new());
        out.push("Used for this result".into());
        if let Some(v) = &self.speed {
            out.push(format!("Launch speed: {}", Self::with_given(self.speed_text(v.value), v.given.as_ref())));
        }
        if let Some(a) = &self.angle {
            let side = if a.value < 0.0 { ", below the horizontal" } else { "" };
            out.push(format!("Launch angle: {}{side}", Self::with_given(format!("{}°", sig(a.value)), a.given.as_ref())));
        }
        out.push(format!("Launch height: {}", Self::with_given(self.len(self.height.value), self.height.given.as_ref())));
        out.push(format!(
            "{} height: {}",
            if self.solved == Solved::Nothing { "Landing" } else { "Target" },
            Self::with_given(self.len(self.landing.value), self.landing.given.as_ref())
        ));
        if let Some(d) = &self.distance {
            out.push(format!("Distance: {}", Self::with_given(self.len(d.value), d.given.as_ref())));
        }
        let g = format!("{} {}/s²", sig(self.gravity.value / self.units.meters()), self.units.length());
        let g = match self.body {
            Some(body) => format!("{g} ({body})"),
            None => Self::with_given(g, self.gravity.given.as_ref()),
        };
        out.push(format!("Gravity: {g}"));
        out.push("Air resistance, wind and spin are ignored.".into());
        if let Some((angle, range)) = self.farthest {
            out.push(String::new());
            out.push(format!("Farthest possible at this speed: {}, at {}°", self.len(range), sig(angle)));
        }
        if !self.notes.is_empty() {
            out.push(String::new());
            out.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        }
        if self.table_points > 0 {
            for (i, p) in self.paths.iter().enumerate() {
                out.push(String::new());
                if self.paths.len() > 1 {
                    out.push(format!("Points of the {} path", if i == 0 { "low" } else { "high" }));
                }
                out.push(self.table(p).trim_end().into());
            }
        }
        out.join("\n")
    }

    pub fn svg(&self) -> String {
        let unit = self.units.meters();
        let l = self.units.length();
        let (left, right, top, bottom) = (76.0, 110.0, 84.0, 64.0);
        let (pw, ph) = (W - left - right, H - top - bottom);
        let (h, landing) = (self.height.value / unit, self.landing.value / unit);
        let asked = match self.at {
            Some(At::Height { .. } | At::LandedBefore) => self.distance.as_ref().map(|d| d.value / unit),
            _ => None,
        };
        let x_max = self.paths.iter().map(|p| p.range / unit).fold(asked.unwrap_or(0.0), f64::max);
        let y_min = h.min(landing);
        let y_max = self.paths.iter().map(|p| p.top / unit).fold(h.max(landing), f64::max);
        let (sx, sy) = (pw / x_max, ph / (y_max - y_min).max(1e-12 * x_max));
        let vertical = self.paths.iter().all(|p| p.vx == 0.0);
        // The same scale on both axes shows the real angle, but a very flat or
        // steep path would be a line then.
        let equal = sx.min(sy);
        let real = vertical || (equal >= 0.2 * sx && equal >= 0.2 * sy);
        let (sx, sy) = if vertical { (sy, sy) } else if real { (equal, equal) } else { (sx, sy) };
        let x0 = if vertical { -pw / 2.0 / sx } else { 0.0 };
        let px = |x: f64| left + (x - x0) * sx;
        let py = |y: f64| top + ph - (y - y_min) * sy;

        let text = |x: f64, y: f64, size: u32, anchor: &str, color: &str, body: &str| {
            format!("<text x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"{size}\" text-anchor=\"{anchor}\" fill=\"{color}\">{body}</text>")
        };
        let line = |x1: f64, y1: f64, x2: f64, y2: f64, style: &str| format!("<path d=\"M{x1:.1} {y1:.1}L{x2:.1} {y2:.1}\" {style}/>");
        let dot = |x: f64, y: f64, color: &str| {
            format!("<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"5\" fill=\"{color}\" stroke=\"#ffffff\" stroke-width=\"2\"/>")
        };
        let title = match self.paths.as_slice() {
            [low, high] => format!("Projectile paths: {} at {}° or {}°", self.speed_text(low.speed), sig(low.angle), sig(high.angle)),
            _ => format!("Projectile path: {} at {}°", self.speed_text(self.paths[0].speed), sig(self.paths[0].angle)),
        };
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {W} {H}\" width=\"{W}\" height=\"{H}\" role=\"img\" font-family=\"system-ui, -apple-system, 'Segoe UI', Roboto, 'DejaVu Sans', sans-serif\"><title>{title}</title><rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>"
        );
        out += &format!("<g font-weight=\"600\">{}</g>", text(20.0, 28.0, 16, "start", INK, &title));
        if self.paths.len() == 1 {
            let p = &self.paths[0];
            let name = if self.solved == Solved::Nothing { "Range" } else { "Distance" };
            let line = format!("{name} {}, maximum height {}, flight time {} s", self.len(p.range), self.len(p.top), sig(p.time));
            out += &text(20.0, 49.0, 13, "start", MUTED, &line);
        } else {
            for (i, p) in self.paths.iter().enumerate() {
                let x = 20.0 + 340.0 * i as f64;
                out += &line(x, 45.0, x + 18.0, 45.0, &format!("stroke=\"{}\" stroke-width=\"2\"", COLORS[i]));
                let name = if i == 0 { "Low" } else { "High" };
                out += &text(x + 25.0, 49.0, 13, "start", MUTED, &format!("{name}: {}°, top {}, {} s", sig(p.angle), self.len(p.top), sig(p.time)));
            }
        }

        let grid = format!("stroke=\"{GRID}\" stroke-width=\"1\"");
        let (x_power, x_unit) = power(x0 + pw / sx, l);
        let (y_power, y_unit) = power((y_min + ph / sy).max(-y_min), l);
        for (v, label) in ticks(x0, x0 + pw / sx, 6, x_power) {
            out += &line(px(v), top, px(v), top + ph, &grid);
            out += &text(px(v), top + ph + 18.0, 12, "middle", MUTED, &label);
        }
        for (v, label) in ticks(y_min, y_min + ph / sy, 5, y_power) {
            out += &line(left, py(v), left + pw, py(v), &grid);
            out += &text(left - 8.0, py(v) + 4.0, 12, "end", MUTED, &label);
        }
        out += &text(left + pw / 2.0, H - 24.0, 12, "middle", MUTED, &format!("Distance ({x_unit})"));
        let middle = top + ph / 2.0;
        out += &format!("<g transform=\"rotate(-90 18 {middle:.1})\">{}</g>", text(18.0, middle, 12, "middle", MUTED, &format!("Height ({y_unit})")));
        let scale = if real { "Both axes have the same scale" } else { "The axes have different scales, so angles look different" };
        out += &text(W - 20.0, H - 8.0, 11, "end", MUTED, scale);
        // The landing height.
        out += &line(left, py(landing), left + pw, py(landing), &format!("stroke=\"{MUTED}\" stroke-width=\"1.5\""));
        if let Some(d) = asked {
            out += &line(px(d), top, px(d), top + ph, &format!("stroke=\"{MUTED}\" stroke-width=\"1.5\" stroke-dasharray=\"6 4\""));
            out += &text(px(d), top - 7.0, 12, "middle", INK, &format!("{} {l}", sig(d)));
        }

        for (i, p) in self.paths.iter().enumerate() {
            let (vx, vy, t) = (p.vx / unit, p.vy / unit, p.time);
            let end = (px(vx * t), py(landing));
            // A parabola is one quadratic curve: its control point is where the
            // tangents at both ends meet, at half the time. A vertical path is
            // drawn as a line to its highest point.
            let d = if vertical {
                format!("M{:.2} {:.2}V{:.2}V{:.2}", px(0.0), py(h), py(p.top / unit), end.1)
            } else {
                format!("M{:.2} {:.2}Q{:.2} {:.2} {:.2} {:.2}", px(0.0), py(h), px(vx * t / 2.0), py(h + vy * t / 2.0), end.0, end.1)
            };
            out += &format!("<path d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>", COLORS[i]);
        }
        for (i, p) in self.paths.iter().enumerate() {
            if p.top_time > 0.0 && !p.rising() {
                let (x, y) = (px(p.vx * p.top_time / unit), py(p.top / unit));
                out += &dot(x, y, COLORS[i]);
                // The dashed line has its own label up there.
                let near = asked.is_some_and(|d| (px(d) - x).abs() < 90.0);
                let (lx, ly, anchor) = if vertical {
                    (x + 12.0, y + 4.0, "start")
                } else if near || x < left + 50.0 {
                    (x, y + 20.0, if x < left + 50.0 { "start" } else { "middle" })
                } else {
                    (x, y - 10.0, "middle")
                };
                out += &text(lx, ly, 12, anchor, INK, &self.len(p.top));
            }
        }
        if let (Some(d), Some(At::Height { y, .. })) = (asked, self.at) {
            out += &dot(px(d), py(y / unit), COLORS[0]);
            out += &text(px(d) + 9.0, py(y / unit) - 9.0, 12, "start", INK, &self.len(Self::quiet(y, self.paths[0].top)));
        }
        let color = if self.paths.len() > 1 { INK } else { COLORS[0] };
        out += &dot(px(0.0), py(h), color);
        let end = &self.paths[0];
        out += &dot(px(end.range / unit), py(landing), color);
        let label = self.len(end.range);
        // A longer label would leave the picture; the line below the title has it.
        if asked.is_none() && !vertical && label.chars().count() <= 14 {
            out += &text(px(end.range / unit) + 9.0, py(landing) - 9.0, 12, "start", INK, &label);
        }
        out + "</svg>"
    }
}

/// The power of 1000 to divide very large or small axis labels by, and the
/// unit with it.
fn power(largest: f64, unit: &str) -> (f64, String) {
    let thousands = (largest.log10() / 3.0).floor() as i32;
    if (0.001..100_000.0).contains(&largest) || thousands == 0 {
        return (1.0, unit.into());
    }
    let digits: String = (thousands * 3)
        .to_string()
        .chars()
        .map(|c| match c {
            '-' => '⁻',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            c => char::from_u32(0x2070 + c.to_digit(10).unwrap_or(0)).unwrap_or(c),
        })
        .collect();
    (1000f64.powi(thousands), format!("10{digits} {unit}"))
}

/// Round values between lo and hi, about n of them, with labels in units of
/// `power`.
fn ticks(lo: f64, hi: f64, n: u32, power_of_unit: f64) -> Vec<(f64, String)> {
    let raw = (hi - lo) / f64::from(n);
    let power = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].iter().map(|m| m * power).find(|s| *s >= raw * 0.999).unwrap_or(raw);
    if !(step.is_finite() && step > 0.0) {
        return Vec::new();
    }
    let first = (lo / step - 1e-9).ceil();
    // At most n + 1 values; the cap guards against rounding at extreme sizes.
    (0..=n + 1)
        .map(|i| (first + f64::from(i)) * step)
        .take_while(|v| *v <= hi + step * 1e-9)
        .map(|v| {
            let label = sig(if v.abs() < step * 1e-6 { 0.0 } else { v / power_of_unit });
            (v, label)
        })
        .collect()
}
