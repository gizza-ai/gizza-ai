//! The picture: the curve, and the shaded area between it and the x-axis.
use crate::show::short;

const W: f64 = 720.0;
const H: f64 = 400.0;
const LEFT: f64 = 64.0;
const RIGHT: f64 = 16.0;
const TOP: f64 = 40.0;
const BOTTOM: f64 = 36.0;

pub struct Picture<'a> {
    pub title: &'a str,
    /// In order of x; NaN where there is no value.
    pub curve: &'a [(f64, f64)],
    /// Only this part is shaded; may be infinite.
    pub shaded: (f64, f64),
    pub dots: bool,
    pub marks: &'a [f64],
}

fn escape(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Round numbers between `lo` and `hi`.
fn ticks(lo: f64, hi: f64, about: f64) -> Vec<f64> {
    let raw = (hi - lo) / about;
    let p = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].iter().map(|m| m * p).find(|s| *s >= raw).unwrap_or(10.0 * p);
    let first = (lo / step).ceil();
    (0..40).map(|i| (first + i as f64) * step).take_while(|t| *t <= hi + 1e-9 * step).map(|t| if t.abs() < 1e-9 * step { 0.0 } else { t }).collect()
}

/// Range of y that shows the shape, although a pole or a peak may be much higher.
fn range(curve: &[(f64, f64)]) -> (f64, f64) {
    let mut v: Vec<f64> = curve.iter().map(|p| p.1).filter(|y| y.is_finite()).collect();
    v.sort_by(f64::total_cmp);
    if v.is_empty() {
        return (-1.0, 1.0);
    }
    let n = v.len() - 1;
    let (mut lo, mut hi) = (v[0].min(0.0), v[n].max(0.0));
    let (low, high) = (v[n / 20].min(0.0), v[n - n / 20].max(0.0));
    let usual = high - low;
    if usual > 0.0 {
        hi = hi.min(high + 3.0 * usual);
        lo = lo.max(low - 3.0 * usual);
    }
    if hi - lo <= 0.0 || !(hi - lo).is_finite() {
        return (-1.0, 1.0);
    }
    let pad = 0.06 * (hi - lo);
    (if lo < 0.0 { lo - pad } else { lo }, if hi > 0.0 { hi + pad } else { hi })
}

/// How often the curve visibly turns up or down.
pub fn turns(curve: &[(f64, f64)]) -> usize {
    let (y0, y1) = range(curve);
    let visible = 0.004 * (y1 - y0);
    let (mut low, mut high, mut up, mut n) = (f64::INFINITY, f64::NEG_INFINITY, None, 0);
    for y in curve.iter().map(|q| q.1.clamp(y0, y1)).filter(|y| !y.is_nan()) {
        (low, high) = (low.min(y), high.max(y));
        if up != Some(true) && y > low + visible {
            (up, high, n) = (Some(true), y, n + 1);
        } else if up != Some(false) && y < high - visible {
            (up, low, n) = (Some(false), y, n + 1);
        }
        if up == Some(true) { low = y } else if up == Some(false) { high = y }
    }
    n
}

pub fn svg(p: &Picture) -> String {
    let (x0, x1) = match (p.curve.first(), p.curve.last()) {
        (Some(a), Some(b)) if b.0 > a.0 => (a.0, b.0),
        _ => (0.0, 1.0),
    };
    // Room for the whole first and last dot
    let (x0, x1) = if p.dots { (x0 - 0.015 * (x1 - x0), x1 + 0.015 * (x1 - x0)) } else { (x0, x1) };
    let (y0, y1) = range(p.curve);
    let sx = |x: f64| LEFT + (x - x0) / (x1 - x0) * (W - LEFT - RIGHT);
    // Beyond the frame, but not so far that a viewer has trouble
    let sy = |y: f64| (H - BOTTOM - (y - y0) / (y1 - y0) * (H - TOP - BOTTOM)).clamp(-H, 2.0 * H);
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {W} {H}\" font-family=\"system-ui, sans-serif\" font-size=\"12\"><title>{}</title><rect width=\"{W}\" height=\"{H}\" fill=\"#fff\"/><clipPath id=\"auc\"><rect x=\"{LEFT}\" y=\"{TOP}\" width=\"{}\" height=\"{}\"/></clipPath>", escape(p.title), W - LEFT - RIGHT, H - TOP - BOTTOM);
    s += &format!("<text x=\"{LEFT}\" y=\"16\" font-size=\"13\" font-weight=\"600\" fill=\"#1f2933\">{}</text>", escape(p.title));
    for (t, step) in ticks(x0, x1, 8.0).into_iter().map(|t| (t, sx(t))) {
        s += &format!("<path d=\"M{step:.1} {TOP}V{:.1}\" stroke=\"#e4e7eb\"/><text x=\"{step:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#52606d\">{}</text>", H - BOTTOM, H - BOTTOM + 18.0, short(t, (x1 - x0) / 8.0));
    }
    for (t, step) in ticks(y0, y1, 6.0).into_iter().map(|t| (t, sy(t))) {
        s += &format!("<path d=\"M{LEFT} {step:.1}H{:.1}\" stroke=\"#e4e7eb\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"#52606d\">{}</text>", W - RIGHT, LEFT - 8.0, step + 4.0, short(t, (y1 - y0) / 6.0));
    }
    s += "<g clip-path=\"url(#auc)\">";
    // Shaded pieces, cut where the curve crosses the axis
    let zero = sy(0.0);
    let (mut up, mut down) = (String::new(), String::new());
    let mut piece: Vec<(f64, f64)> = Vec::new();
    let close = |piece: &mut Vec<(f64, f64)>, up: &mut String, down: &mut String| {
        if piece.len() > 1 {
            let positive = piece.iter().map(|q| q.1).sum::<f64>() > 0.0;
            let d = if positive { up } else { down };
            *d += &format!("M{:.1} {zero:.1}", sx(piece[0].0));
            for q in piece.iter() {
                *d += &format!("L{:.1} {:.1}", sx(q.0), sy(q.1));
            }
            *d += &format!("V{zero:.1}Z");
        }
        piece.clear();
    };
    for q in p.curve {
        if q.0 < p.shaded.0 || q.0 > p.shaded.1 || !q.1.is_finite() {
            close(&mut piece, &mut up, &mut down);
            continue;
        }
        if let Some(last) = piece.last().copied() {
            if last.1 * q.1 < 0.0 {
                let x = last.0 + (q.0 - last.0) * (last.1 / (last.1 - q.1));
                let jump = sy(last.1).min(sy(q.1)) < TOP && sy(last.1).max(sy(q.1)) > H - BOTTOM;
                piece.push((if jump { last.0 } else { x }, 0.0));
                close(&mut piece, &mut up, &mut down);
                piece.push((if jump { q.0 } else { x }, 0.0));
            }
        }
        piece.push(*q);
    }
    close(&mut piece, &mut up, &mut down);
    for (d, color) in [(&up, "#2f80d0"), (&down, "#d9730d")] {
        if !d.is_empty() {
            s += &format!("<path d=\"{d}\" fill=\"{color}\" fill-opacity=\"0.35\"/>");
        }
    }
    let inside = |v: f64, a: f64, b: f64| v > a && v < b;
    if inside(0.0, x0, x1) {
        s += &format!("<path d=\"M{:.1} {TOP}V{:.1}\" stroke=\"#7b8794\"/>", sx(0.0), H - BOTTOM);
    }
    s += &format!("<path d=\"M{LEFT} {zero:.1}H{:.1}\" stroke=\"#1f2933\"/>", W - RIGHT);
    for m in p.marks.iter().filter(|m| inside(**m, x0, x1)) {
        s += &format!("<path d=\"M{0:.1} {TOP}V{1:.1}\" stroke=\"#1f2933\" stroke-dasharray=\"4 4\"/>", sx(*m), H - BOTTOM);
    }
    let mut d = String::new();
    let mut last: Option<f64> = None;
    for q in p.curve {
        if !q.1.is_finite() {
            last = None;
            continue;
        }
        let y = sy(q.1);
        // No line from one side of a pole to the other
        let pole = last.is_some_and(|l| (l < TOP && y > H - BOTTOM) || (l > H - BOTTOM && y < TOP));
        d += &format!("{}{:.1} {y:.1}", if last.is_none() || pole { "M" } else { "L" }, sx(q.0));
        last = Some(y);
    }
    s += &format!("<path d=\"{d}\" fill=\"none\" stroke=\"#1f2933\" stroke-width=\"2\" stroke-linejoin=\"round\"/>");
    if p.dots {
        for q in p.curve {
            s += &format!("<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3.5\" fill=\"#1f2933\"/>", sx(q.0), sy(q.1));
        }
    }
    s += "</g>";
    let mut x = LEFT;
    for (d, color, label) in [(&up, "#2f80d0", "above the axis"), (&down, "#d9730d", "below the axis")] {
        if !d.is_empty() {
            s += &format!("<rect x=\"{x}\" y=\"23\" width=\"12\" height=\"12\" fill=\"{color}\" fill-opacity=\"0.5\"/><text x=\"{}\" y=\"33\" fill=\"#1f2933\">{label}</text>", x + 17.0);
            x += 125.0;
        }
    }
    s + "</svg>"
}

/// At most about 3000 points that look the same: first, lowest, highest and last of each step.
pub fn thin(p: &[(f64, f64)]) -> Vec<(f64, f64)> {
    if p.len() <= 3000 {
        return p.to_vec();
    }
    p.chunks(p.len().div_ceil(700))
        .flat_map(|c| {
            let by = |f: fn(&f64, &f64) -> std::cmp::Ordering, max: bool| (0..c.len()).reduce(|a, b| if f(&c[b].1, &c[a].1).is_gt() == max { b } else { a }).unwrap_or(0);
            let mut i = vec![0, by(f64::total_cmp, true), by(f64::total_cmp, false), c.len() - 1];
            i.sort_unstable();
            i.dedup();
            i.into_iter().map(|i| c[i]).collect::<Vec<_>>()
        })
        .collect()
}
