//! The scatter plot as SVG.
use gizza_ai_number_text::{plain, shorten};

const W: f64 = 640.0;
const H: f64 = 440.0;
const LEFT: f64 = 92.0;
const RIGHT: f64 = 20.0;
const TOP: f64 = 44.0;
const BOTTOM: f64 = 62.0;

pub struct Picture<'a> {
    pub points: &'a [(f64, f64)],
    pub names: [&'a str; 2],
    pub title: &'a str,
    /// Gets a ring and a label.
    pub marked: Option<(usize, &'a str)>,
}

fn escape(t: &str) -> String {
    let t: String = t.chars().filter(|c| !c.is_control()).collect();
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

struct Axis {
    low: f64,
    high: f64,
    step: f64,
}

impl Axis {
    fn new(values: impl Iterator<Item = f64> + Clone) -> Axis {
        let low = values.clone().fold(f64::INFINITY, f64::min);
        let high = values.fold(f64::NEG_INFINITY, f64::max);
        // Values that differ only after the 15th digit
        let size = (high - low).max(low.abs().max(high.abs()) * 1e-14);
        let (low, high) = (low - 0.05 * size, high + 0.05 * size);
        let raw = (high - low) / 6.0;
        let p = 10f64.powf(raw.log10().floor());
        let step = [1.0, 2.0, 5.0].iter().map(|m| m * p).find(|s| *s >= raw).unwrap_or(10.0 * p);
        Axis { low, high, step }
    }

    fn ticks(&self) -> Vec<(f64, String)> {
        let first = (self.low / self.step).ceil();
        let v: Vec<f64> = (0..12).map(|i| (first + f64::from(i)) * self.step).take_while(|t| *t <= self.high).map(|t| if t.abs() < 1e-9 * self.step { 0.0 } else { t }).collect();
        let largest = v.iter().fold(self.step, |m, t| m.max(t.abs()));
        let digits = ((largest / self.step).log10().floor() as usize + 2).min(16);
        let power = largest.log10().floor() as i32;
        let label = |t: f64| {
            if t == 0.0 || (-4..6).contains(&power) {
                return plain(t, digits);
            }
            format!("{}e{power}", plain(t / 10f64.powi(power), digits))
        };
        v.iter().map(|t| (*t, label(*t))).collect()
    }

    /// 0 to 1
    fn place(&self, v: f64) -> f64 {
        (v - self.low) / (self.high - self.low)
    }
}

pub fn svg(p: &Picture) -> String {
    let (ax, ay) = (Axis::new(p.points.iter().map(|p| p.0)), Axis::new(p.points.iter().map(|p| p.1)));
    let (w, h) = (W - LEFT - RIGHT, H - TOP - BOTTOM);
    let px = |x: f64| LEFT + w * ax.place(x);
    let py = |y: f64| H - BOTTOM - h * ay.place(y);
    let name = |i: usize| escape(&shorten(p.names[i], 60));
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {W} {H}\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#333\"><title>{} against {}: {}</title><rect width=\"{W}\" height=\"{H}\" fill=\"#fff\"/><text x=\"{LEFT}\" y=\"26\" font-size=\"18\" font-weight=\"bold\">{}</text>",
        name(1), name(0), escape(p.title), escape(p.title)
    );
    let bottom = H - BOTTOM;
    for (t, label) in ax.ticks() {
        let x = px(t);
        s += &format!("<path d=\"M{x:.1} {TOP}V{bottom}\" stroke=\"#e4e4e4\"/><text x=\"{x:.1}\" y=\"{}\" text-anchor=\"middle\">{label}</text>", bottom + 21.0);
    }
    for (t, label) in ay.ticks() {
        let y = py(t);
        s += &format!("<path d=\"M{LEFT} {y:.1}H{}\" stroke=\"#e4e4e4\"/><text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\">{label}</text>", W - RIGHT, LEFT - 8.0, y + 5.5);
    }
    s += &format!("<path d=\"M{LEFT} {TOP}V{bottom}H{}\" fill=\"none\" stroke=\"#888\"/>", W - RIGHT);
    s += &format!("<text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>", LEFT + w / 2.0, H - 14.0, name(0));
    s += &format!("<text transform=\"translate(19 {}) rotate(-90)\" text-anchor=\"middle\">{}</text>", TOP + h / 2.0, name(1));
    // One path with a dot per point. Points in the same place are drawn once.
    let mut dots: Vec<(i64, i64)> = p.points.iter().map(|(x, y)| ((px(*x) * 2.0).round() as i64, (py(*y) * 2.0).round() as i64)).collect();
    dots.sort_unstable();
    dots.dedup();
    let (size, opacity) = match dots.len() {
        0..=60 => (9, 0.8),
        61..=500 => (6, 0.65),
        _ => (4, 0.4),
    };
    s += &format!("<path fill=\"none\" stroke=\"#1f5fbf\" stroke-linecap=\"round\" stroke-width=\"{size}\" stroke-opacity=\"{opacity}\" d=\"");
    for (x, y) in dots {
        s += &format!("M{} {}h0", x as f64 / 2.0, y as f64 / 2.0);
    }
    s += "\"/>";
    if let Some((i, label)) = p.marked {
        let (x, y) = (px(p.points[i].0), py(p.points[i].1));
        let (anchor, dx) = if x > LEFT + w / 2.0 { ("end", -12.0) } else { ("start", 12.0) };
        s += &format!("<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"8.5\" fill=\"none\" stroke=\"#c2410c\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" fill=\"#c2410c\">{}</text>", x + dx, y + 4.5, escape(label));
    }
    s + "</svg>"
}
