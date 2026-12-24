//! The result as text, and the diagrams as an SVG picture.
use crate::beam::{Extreme, Kind, Load, Support};
use crate::parse::{sig, Units, FOOT, INCH, POUND, PSI};
use crate::{Limit, Solution};

const INK: &str = "#191919";
const MUTED: &str = "#666666";
const GRID: &str = "#e6e6e6";
const W: f64 = 720.0;
const LEFT: f64 = 60.0;
const RIGHT: f64 = 660.0;

/// Notes about the result, not about how the input was read.
pub fn remarks(s: &mut Solution, notes: &mut Vec<String>) {
    let mut seen = Vec::new();
    notes.retain(|n| !seen.contains(n) && { seen.push(n.clone()); true });
    let known = s.stiffness().is_some();
    let simple = s.beam.support == Support::Simple;
    for (force, name, rests) in [(s.beam.left_force, "left support", simple), (s.beam.right_force, if simple { "right support" } else { "roller" }, simple || s.beam.support == Support::Propped)] {
        if force < 0.0 && rests {
            notes.push(format!("The {name} has to hold the beam down. A beam that only rests on it would lift off."));
        }
    }
    if s.largest(Kind::Moment, 0.0, s.beam.total) == 0.0 {
        notes.push("The loads are directly on the supports, so the beam does not bend.".into());
    }
    if known && s.regions().iter().any(|(_, lo, hi)| s.largest(Kind::Deflection, *lo, *hi) > 0.1 * (hi - lo) * s.span.value) {
        notes.push("The deflection is more than a tenth of the length. The formulas are for small deflections, so this result is not realistic. Check the units of the load, elastic_modulus and section.".into());
    }
    if let Some(depth) = s.section.as_ref().and_then(|x| x.depth) {
        if depth * 10.0 > s.span.value {
            notes.push("The span is less than 10 times the depth. Shear, which is ignored here, adds noticeably to the deflection of such a short beam.".into());
        }
    }
    if matches!(s.limit, Some(Limit::Part(_))) && (s.beam.support == Support::Cantilever || s.beam.total > 1.0) {
        notes.push("limit: L is the length of the cantilever or overhang itself. Some building codes, such as the IBC, use twice this length for cantilevers.".into());
    }
    if s.limit.is_some() && !known {
        notes.push("The limit was not checked, because that needs elastic_modulus and section.".into());
    }
}

impl Solution {
    /// Name and ends, in spans, of the parts that a deflection limit is for.
    fn regions(&self) -> Vec<(&'static str, f64, f64)> {
        let mut out = vec![("span", 0.0, 1.0)];
        if self.beam.total > 1.0 {
            out.push(("overhang", 1.0, self.beam.total));
        }
        out
    }

    fn metric(&self) -> bool {
        self.units == Units::Metric
    }

    /// Unit of force: its size in N and its name.
    fn force_unit(&self) -> (f64, &'static str) {
        let largest = self
            .beam
            .loads
            .iter()
            .map(|l| match *l {
                Load::Force { p, .. } => p.abs(),
                Load::Spread { w1, w2, .. } => w1.abs().max(w2.abs()) / self.span.value,
                Load::Couple { m, .. } => m.abs(),
            })
            .fold(self.beam.left_force.abs().max(self.beam.right_force.abs()), f64::max);
        match (self.metric(), largest) {
            (true, v) if v < 1000.0 => (1.0, "N"),
            (true, _) => (1000.0, "kN"),
            (false, v) if v < 10_000.0 * POUND => (POUND, "lb"),
            (false, _) => (POUND * 1000.0, "kip"),
        }
    }

    /// Unit of position: its size in m and its name.
    fn long_unit(&self) -> (f64, &'static str) {
        if self.metric() { (1.0, "m") } else { (FOOT, "ft") }
    }

    fn unit(&self, kind: Kind) -> (f64, String) {
        let ((force, f), (long, l)) = (self.force_unit(), self.long_unit());
        let known = self.stiffness().is_some();
        match kind {
            Kind::Load => (force / long, format!("{f}/{l}")),
            Kind::Shear => (force, f.into()),
            Kind::Moment => (force * long, format!("{f}·{l}")),
            Kind::Slope if known => (1.0, "rad".into()),
            Kind::Slope => (force * long * long, format!("{f}·{l}² / EI")),
            Kind::Deflection if known => if self.metric() { (0.001, "mm".into()) } else { (INCH, "in".into()) },
            Kind::Deflection => (force * long.powi(3), format!("{f}·{l}³ / EI")),
        }
    }

    fn show(&self, kind: Kind, si: f64) -> String {
        let (size, name) = self.unit(kind);
        format!("{} {name}", sig(si / size))
    }

    fn long(&self, m: f64) -> String {
        let (size, name) = self.long_unit();
        format!("{} {name}", sig(m / size))
    }

    fn places(&self, e: &Extreme) -> String {
        let one = |p: &(f64, f64)| {
            let (a, b) = (self.long(p.0), self.long(p.1));
            if a == b { format!("at {a}") } else { format!("from {a} to {b}") }
        };
        e.places.iter().map(one).collect::<Vec<_>>().join(" and ")
    }

    fn stress_text(&self, pa: f64) -> String {
        if self.metric() { format!("{} MPa", sig(pa / 1e6)) } else if pa < PSI * 1e4 { format!("{} psi", sig(pa / PSI)) } else { format!("{} ksi", sig(pa / PSI / 1e3)) }
    }

    fn slope_text(&self, si: f64) -> String {
        if si == 0.0 {
            return "0".into();
        }
        let degrees = if self.stiffness().is_some() { format!(" ({}°)", sig(si.abs().to_degrees())) } else { String::new() };
        format!("{}{degrees} {}", self.show(Kind::Slope, si.abs()), if si < 0.0 { "clockwise" } else { "counterclockwise" })
    }

    fn deflection_text(&self, si: f64) -> String {
        if si == 0.0 { "0".into() } else { format!("{} {}", self.show(Kind::Deflection, si.abs()), if si < 0.0 { "down" } else { "up" }) }
    }

    fn at(&self, kind: Kind, x: f64, after: bool) -> f64 {
        self.beam.value(kind, x, after) * self.factor(kind)
    }

    fn deflections(&self) -> Vec<String> {
        let mut out = Vec::new();
        let regions = self.regions();
        for (name, lo, hi) in &regions {
            let place = if regions.len() == 1 { String::new() } else if *name == "span" { " between the supports".into() } else { " of the overhang".into() };
            let length = (hi - lo) * self.span.value;
            let mut both: Vec<Extreme> = [false, true].iter().filter_map(|up| self.extreme_in(Kind::Deflection, *up, *lo, *hi)).collect();
            both.sort_by(|a, b| b.value.abs().total_cmp(&a.value.abs()));
            if both.is_empty() {
                out.push(format!("Largest deflection{place}: 0"));
            }
            for (i, e) in both.iter().enumerate() {
                let title = if i == 0 { "Largest deflection" } else { "Largest deflection the other way" };
                let ratio = if i == 0 && self.stiffness().is_some() { format!(" ({name}/{})", sig((length / e.value.abs()).round())) } else { String::new() };
                out.push(format!("{title}{place}: {}, {}{ratio}", self.deflection_text(e.value), self.places(e)));
            }
            if let (Some(limit), Some(_)) = (self.limit, self.stiffness()) {
                let most = both.first().map_or(0.0, |e| e.value.abs());
                let (allowed, how) = match limit {
                    Limit::Part(n) => (length / n, format!("L/{} = ", sig(n))),
                    Limit::Length(l) => (l, String::new()),
                };
                // Exactly at the limit is allowed, also after rounding.
                let verdict = if most <= allowed * (1.0 + 1e-9) { "met" } else { "exceeded" };
                out.push(format!("Limit{place} {how}{}: {verdict}, the deflection is {:.1}% of it", self.show(Kind::Deflection, allowed), most / allowed * 100.0));
            }
        }
        out
    }

    fn support_names(&self) -> (&'static str, &'static str) {
        match self.beam.support {
            Support::Simple => ("left support", "right support"),
            Support::Cantilever => ("fixed end", "free end"),
            Support::Fixed => ("left end", "right end"),
            Support::Propped => ("fixed end", "roller"),
        }
    }

    fn load_text(&self, l: &Load) -> String {
        let span = self.span.value;
        let way = |v: f64| if v < 0.0 { "up" } else { "down" };
        match *l {
            Load::Force { p, at } => format!("{} {} at {}", self.show(Kind::Shear, p.abs()), way(p), self.long(at * span)),
            Load::Couple { m, at } => format!("moment {} {} at {}", self.show(Kind::Moment, m.abs() * span), if m < 0.0 { "counterclockwise" } else { "clockwise" }, self.long(at * span)),
            Load::Spread { from, to, w1, w2 } => {
                let (a, b) = (self.long(from * span), self.long(to * span));
                let show = |w: f64| self.show(Kind::Load, w.abs() / span);
                if w1 == w2 {
                    format!("{} {} from {a} to {b}", show(w1), way(w1))
                } else {
                    format!("{} at {a} to {} at {b}, {}", show(w1), show(w2), way(w1 + w2))
                }
            }
        }
    }

    pub fn report(&self) -> String {
        let b = &self.beam;
        let known = self.stiffness().is_some();
        let mut out = self.deflections();
        if !known {
            let missing = match (&self.modulus, &self.section) {
                (None, None) => "elastic_modulus and section",
                (None, _) => "elastic_modulus",
                _ => "section",
            };
            out.push(format!("For a deflection in {}, also enter {missing}.", if self.metric() { "mm" } else { "in" }));
        }
        for (positive, name) in [(true, "sagging"), (false, "hogging")] {
            if let Some(e) = self.extreme(Kind::Moment, positive) {
                out.push(format!("Largest {name} moment: {}, {}", self.show(Kind::Moment, e.value), self.places(&e)));
            }
        }
        for (positive, name) in [(true, "positive"), (false, "negative")] {
            if let Some(e) = self.extreme(Kind::Shear, positive) {
                out.push(format!("Largest {name} shear: {}, {}", self.show(Kind::Shear, e.value), self.places(&e)));
            }
        }
        if let Some(stress) = self.stress(self.largest(Kind::Moment, 0.0, b.total)) {
            out.push(format!("Largest bending stress: {}", self.stress_text(stress)));
        } else if self.section.is_some() {
            out.push("Bending stress: also enter depth to get it".into());
        }
        out.push(String::new());
        let (left, right) = self.support_names();
        let reaction = |force: f64, moment: f64, fixed: bool, turn: f64| {
            let way = if force < 0.0 { " down" } else if force > 0.0 { " up" } else { "" };
            let force = format!("{}{way}", self.show(Kind::Shear, force.abs()));
            if !fixed {
                return force;
            }
            let moment = moment * self.factor(Kind::Moment);
            let way = if moment == 0.0 { "" } else if moment * turn > 0.0 { " clockwise" } else { " counterclockwise" };
            format!("{force}, moment {}{way}", self.show(Kind::Moment, moment.abs()))
        };
        // A sagging moment is clockwise on the left end of the beam.
        out.push(format!("Reaction at the {left}: {}", reaction(b.left_force, b.left_moment, b.support != Support::Simple, 1.0)));
        if b.support != Support::Cantilever {
            out.push(format!("Reaction at the {right}: {}", reaction(b.right_force, b.right_moment, b.support == Support::Fixed, -1.0)));
        }
        let mut slopes = Vec::new();
        if b.support == Support::Simple {
            slopes.push((left, 0.0));
        }
        if b.support != Support::Fixed {
            slopes.push((right, 1.0));
        }
        if b.total > 1.0 {
            slopes.push(("end of the overhang", b.total));
        }
        out.extend(slopes.iter().map(|(name, x)| format!("Slope at the {name}: {}", self.slope_text(self.at(Kind::Slope, *x, true)))));
        if let Some(x) = self.position {
            out.push(String::new());
            out.push(format!("At {}", self.long(x * self.span.value)));
            out.push(format!("Deflection: {}", self.deflection_text(self.at(Kind::Deflection, x, true))));
            let mut worst: f64 = 0.0;
            for (kind, name) in [(Kind::Moment, "Moment"), (Kind::Shear, "Shear")] {
                // Outside the beam there is nothing to compare with.
                let (l, r) = (self.at(kind, x, x == 0.0), self.at(kind, x, x < b.total));
                if kind == Kind::Moment {
                    worst = l.abs().max(r.abs());
                }
                let (l, r) = (self.show(kind, l), self.show(kind, r));
                out.push(if l == r { format!("{name}: {l}") } else { format!("{name}: {l} just to the left, {r} just to the right") });
            }
            out.push(format!("Slope: {}", self.slope_text(self.at(Kind::Slope, x, true))));
            if let Some(stress) = self.stress(worst) {
                out.push(format!("Bending stress: {}", self.stress_text(stress)));
            }
        }

        out.push(String::new());
        out.push("Used for this result".into());
        let given = |q: &crate::parse::Quantity, shown: String| match &q.given {
            Some(g) if *g != shown => format!("{shown} ({g})"),
            _ => shown,
        };
        let kind = match b.support {
            Support::Simple if b.total > 1.0 => "simply supported, with an overhang on the right",
            Support::Simple => "simply supported at both ends",
            Support::Cantilever => "cantilever, fixed at 0, free at the other end",
            Support::Fixed => "fixed at both ends",
            Support::Propped => "propped cantilever, fixed at 0, on a roller at the other end",
        };
        out.push(format!("Beam: {kind}"));
        out.push(format!("Span: {}", given(&self.span, self.long(self.span.value))));
        if b.total > 1.0 {
            out.push(format!("Overhang: {}", given(&self.overhang, self.long(self.overhang.value))));
        }
        out.extend(b.loads.iter().map(|l| format!("Load: {}", self.load_text(l))));
        if let Some(e) = &self.modulus {
            out.push(format!("Elastic modulus E: {}", given(e, if self.metric() { format!("{} GPa", sig(e.value / 1e9)) } else { format!("{} ksi", sig(e.value / PSI / 1e3)) })));
        }
        if let Some(s) = &self.section {
            let i = if self.metric() { format!("{} cm⁴", sig(s.inertia * 1e8)) } else { format!("{} in⁴", sig(s.inertia / INCH.powi(4))) };
            out.push(if s.shape { format!("Section: {}\nSecond moment of area I: {i}", s.given) } else { format!("Second moment of area I: {i}") });
            if let (Some(d), false) = (s.depth, s.shape) {
                let d = if self.metric() { format!("{} mm", sig(d * 1e3)) } else { format!("{} in", sig(d / INCH)) };
                out.push(format!("Depth: {d}, bending axis at half of it"));
            }
        }
        out.push(format!("Positions are distances from the {left}. Shear is positive where the forces to the left push up, and sagging moments are positive."));
        out.push("Self-weight is not included. Shear deformation is ignored.".into());
        if !self.notes.is_empty() {
            out.push(String::new());
            out.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        }
        out.join("\n")
    }

    fn px(&self, x: f64) -> f64 {
        LEFT + (RIGHT - LEFT) * x / self.beam.total
    }

    pub fn svg(&self) -> String {
        let kind = match self.beam.support {
            Support::Simple if self.beam.total > 1.0 => "Beam with an overhang",
            Support::Simple => "Simply supported beam",
            Support::Cantilever => "Cantilever",
            Support::Fixed => "Beam fixed at both ends",
            Support::Propped => "Propped cantilever",
        };
        let title = format!("{kind}, {}", self.long(self.total()));
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {W} 670\" width=\"{W}\" height=\"670\" role=\"img\" font-family=\"system-ui, -apple-system, 'Segoe UI', Roboto, 'DejaVu Sans', sans-serif\"><title>{title}: loads, shear, bending moment and deflection</title><rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>"
        );
        out += &format!("<g font-weight=\"600\">{}</g>", text(20.0, 28.0, 16, "start", INK, &title));
        out += &self.sketch();
        out += &self.panel(Kind::Shear, "Shear", "#257de0", 235.0);
        out += &self.panel(Kind::Moment, "Bending moment, sagging is up", "#c2410c", 375.0);
        out += &self.panel(Kind::Deflection, "Deflection, exaggerated", "#15803d", 515.0);
        for (v, label) in ticks(self.total() / self.long_unit().0, 6) {
            out += &text(self.px(v * self.long_unit().0 / self.span.value), 652.0, 12, "middle", MUTED, &label);
        }
        out += &text(700.0, 652.0, 12, "end", MUTED, self.long_unit().1);
        out + "</svg>"
    }

    /// The beam with its supports, loads and reactions.
    fn sketch(&self) -> String {
        const Y: f64 = 160.0;
        let b = &self.beam;
        let mut out = String::new();
        let mut labels: Vec<(f64, String)> = Vec::new();
        let most = b.loads.iter().map(|l| if let Load::Spread { w1, w2, .. } = l { w1.abs().max(w2.abs()) } else { 0.0 }).fold(0.0, f64::max);
        let arrow = |x: f64, top: f64, up: bool, width: f64| {
            let (tip, back) = if up { (top, top + 7.0) } else { (Y - 3.0, Y - 10.0) };
            format!("<path d=\"M{x:.1} {top:.1}V{:.1}M{:.1} {back:.1}L{x:.1} {tip:.1}L{:.1} {back:.1}\" fill=\"none\" stroke=\"{INK}\" stroke-width=\"{width}\"/>", Y - 3.0, x - 4.0, x + 4.0)
        };
        // Point loads and moments are drawn over the others.
        let (spread, single): (Vec<&Load>, Vec<&Load>) = b.loads.iter().partition(|l| matches!(l, Load::Spread { .. }));
        for l in spread.into_iter().chain(single) {
            match *l {
                Load::Spread { from, to, w1, w2 } => {
                    let (x1, x2) = (self.px(from), self.px(to));
                    let height = |w: f64| 28.0 * w.abs() / most.max(f64::MIN_POSITIVE);
                    let (h1, h2) = (height(w1), height(w2));
                    out += &format!("<path d=\"M{x1:.1} {:.1}L{x1:.1} {:.1}L{x2:.1} {:.1}L{x2:.1} {:.1}Z\" fill=\"#257de0\" fill-opacity=\"0.12\" stroke=\"#257de0\"/>", Y - 3.0, Y - 3.0 - h1, Y - 3.0 - h2, Y - 3.0);
                    let n = ((x2 - x1) / 40.0).ceil().max(1.0);
                    for i in 0..=n as usize {
                        let t = i as f64 / n;
                        let h = h1 + (h2 - h1) * t;
                        if h > 9.0 {
                            out += &arrow(x1 + (x2 - x1) * t, Y - 3.0 - h, w1 + w2 < 0.0, 1.0);
                        }
                    }
                    let show = |w: f64| self.show(Kind::Load, w.abs() / self.span.value);
                    labels.push(((x1 + x2) / 2.0, if w1 == w2 { show(w1) } else { format!("{} to {}", show(w1), show(w2)) }));
                }
                Load::Force { p, at } => {
                    let x = self.px(at);
                    out += &arrow(x, Y - 50.0, p < 0.0, 2.0);
                    labels.push((x, self.show(Kind::Shear, p.abs())));
                }
                Load::Couple { m, at } => {
                    // Over the top from left to right is clockwise.
                    let (x, side) = (self.px(at), if m < 0.0 { -1.0 } else { 1.0 });
                    let end = x + 14.0 * side;
                    out += &format!(
                        "<path d=\"M{:.1} {Y}A14 14 0 0 {} {end:.1} {Y}M{:.1} {:.1}L{end:.1} {Y}L{:.1} {:.1}\" fill=\"none\" stroke=\"{INK}\" stroke-width=\"2\"/>",
                        x - 14.0 * side,
                        u8::from(m >= 0.0),
                        end - 5.0,
                        Y - 7.0,
                        end + 4.0,
                        Y - 7.0
                    );
                    labels.push((x, self.show(Kind::Moment, m.abs() * self.span.value)));
                }
            }
        }
        out += &format!("<path d=\"M{LEFT} {Y}H{RIGHT}\" stroke=\"{INK}\" stroke-width=\"6\"/>");
        // Labels that do not fit in three rows are only in the text.
        labels.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut ends = [0.0f64; 3];
        for (x, label) in &labels {
            let half = label.chars().count() as f64 * 3.6 + 4.0;
            let x = x.clamp(half, W - half);
            if let Some(row) = ends.iter().position(|e| *e <= x - half) {
                ends[row] = x + half;
                out += &text(x, Y - 58.0 - 16.0 * row as f64, 12, "middle", INK, label);
            }
        }
        let wall = |x: f64, side: f64| {
            let mut d = format!("M{x:.1} {:.1}V{:.1}", Y - 24.0, Y + 24.0);
            for i in 0..6 {
                let y = Y - 24.0 + 8.0 * f64::from(i);
                d += &format!("M{x:.1} {y:.1}l{:.1} 8", 8.0 * side);
            }
            format!("<path d=\"{d}\" fill=\"none\" stroke=\"{MUTED}\" stroke-width=\"1.5\"/>")
        };
        let pin = |x: f64, roller: bool| {
            let mut s = format!("<path d=\"M{x:.1} {:.1}l-9 15h18Z\" fill=\"#ffffff\" stroke=\"{MUTED}\" stroke-width=\"1.5\"/>", Y + 3.0);
            if roller {
                s += &format!("<path d=\"M{:.1} {:.1}h24\" stroke=\"{MUTED}\" stroke-width=\"1.5\"/>", x - 12.0, Y + 22.0);
            }
            s
        };
        let right = self.px(1.0);
        out += &if b.support == Support::Simple { pin(LEFT, false) } else { wall(LEFT, -1.0) };
        out += &match b.support {
            Support::Simple | Support::Propped => pin(right, true),
            Support::Fixed => wall(right, 1.0),
            Support::Cantilever => String::new(),
        };
        let reaction = |x: f64, force: f64, anchor: &str| {
            let way = if force < 0.0 { "↓" } else { "↑" };
            text(x, Y + 42.0, 12, anchor, MUTED, &format!("{way} {}", self.show(Kind::Shear, force.abs())))
        };
        out += &reaction(20.0, b.left_force, "start");
        if b.support != Support::Cantilever {
            out += &reaction(right.max(230.0), b.right_force, "middle");
        }
        out
    }

    /// One diagram; `top` is the y of its title.
    fn panel(&self, kind: Kind, name: &str, color: &str, top: f64) -> String {
        let (y0, height) = (top + 26.0, 82.0);
        let (up, down) = (self.extreme(kind, true), self.extreme(kind, false));
        let high = up.as_ref().map_or(0.0, |e| e.value);
        let low = down.as_ref().map_or(0.0, |e| e.value);
        let range = high - low;
        let py = |v: f64| if range > 0.0 { y0 + height * (high - v) / range } else { y0 + height / 2.0 };
        let mut d = format!("M{LEFT} {:.1}", py(0.0));
        for (a, b) in self.beam.stretches() {
            let n = (120.0 * (b - a) / self.beam.total).ceil().max(2.0);
            for i in 0..=n as usize {
                let last = i as f64 == n;
                let x = if last { b } else { a + (b - a) * i as f64 / n };
                d += &format!("L{:.1} {:.1}", self.px(x), py(self.at(kind, x, !last)));
            }
        }
        d += &format!("L{RIGHT} {:.1}", py(0.0));
        let mut out = format!("<path d=\"M{LEFT} {:.1}V{:.1}M{RIGHT} {:.1}V{:.1}\" stroke=\"{GRID}\"/>", y0, y0 + height, y0, y0 + height);
        out += &format!("<path d=\"{d}Z\" fill=\"{color}\" fill-opacity=\"0.12\"/><path d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2\" stroke-linejoin=\"round\"/>");
        out += &format!("<path d=\"M{LEFT} {0:.1}H{RIGHT}\" stroke=\"{INK}\"/>", py(0.0));
        out += &format!("<g font-weight=\"600\">{}</g>", text(20.0, top, 13, "start", INK, name));
        for (e, dy) in [(up, -6.0), (down, 15.0)] {
            let Some(e) = e else { continue };
            let Some(place) = e.places.first() else { continue };
            let x = self.px((place.0 + place.1) / 2.0 / self.span.value);
            let value = if kind == Kind::Deflection { e.value.abs() } else { e.value };
            let label = self.show(kind, value);
            let half = label.chars().count() as f64 * 3.6 + 4.0;
            out += &format!("<circle cx=\"{x:.1}\" cy=\"{:.1}\" r=\"3.5\" fill=\"{color}\"/>", py(e.value));
            // Next to the title, which is as high as a label at the top.
            let least = if dy < 0.0 { 20.0 + name.chars().count() as f64 * 7.5 + half } else { half };
            out += &text(x.clamp(least, W - half), py(e.value) + dy, 12, "middle", INK, &label);
        }
        out
    }
}

fn text(x: f64, y: f64, size: u32, anchor: &str, color: &str, body: &str) -> String {
    format!("<text x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"{size}\" text-anchor=\"{anchor}\" fill=\"{color}\">{body}</text>")
}

/// Round values from 0 to the end, about n of them.
fn ticks(end: f64, n: u32) -> Vec<(f64, String)> {
    let raw = end / f64::from(n);
    let power = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].iter().map(|m| m * power).find(|s| *s >= raw * 0.999).unwrap_or(raw);
    (0..=n + 1).map(|i| f64::from(i) * step).take_while(|v| *v <= end * (1.0 + 1e-9)).map(|v| (v, sig(v))).collect()
}
