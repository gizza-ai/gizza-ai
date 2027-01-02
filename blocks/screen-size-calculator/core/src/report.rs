//! Rounded numbers and the text result.
use crate::read::{Length, Ratio, Unit};
use crate::{Comparison, Outcome, Screen, Size, CM};
use gizza_ai_number_text::{fixed, group, plain};

/// A number as it is shown, and that same rounded number as a value.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// With a point and without separators.
    pub text: String,
    pub value: f64,
}

fn shown(text: String) -> Shown {
    Shown { value: text.parse().unwrap_or(f64::NAN), text }
}

/// This many decimals, or more if fewer than 3 digits would be left: 47.94, but 0.0872.
pub fn at_least_3_digits(v: f64, decimals: usize) -> Shown {
    let mut decimals = decimals;
    while decimals < 12 && v * 10f64.powi(decimals as i32) < 99.5 {
        decimals += 1;
    }
    shown(fixed(v, decimals))
}

/// Inches and centimeters of a calculated length.
pub fn derived(inches: f64) -> (Shown, Shown) {
    (at_least_3_digits(inches, 2), at_least_3_digits(inches * CM, 1))
}

/// The number that was typed stays as it is.
pub fn given(l: &Length) -> (Shown, Shown) {
    let (inches, cm) = derived(l.inches);
    let typed = shown(l.text.clone());
    match l.unit {
        Unit::Bare | Unit::Inch => (typed, cm),
        Unit::Cm => (inches, typed),
        Unit::Mm => (inches, shown(plain(l.value / 10.0, 12))),
    }
}

/// From one to two, with one decimal. More decimals if it would look like no change at
/// all, or like a loss of everything. Differences below a billionth are rounding noise.
pub fn percent(one: f64, two: f64) -> Shown {
    let p = (two / one - 1.0) * 100.0;
    if p.abs() < 1e-9 {
        return Shown { text: "0".into(), value: 0.0 };
    }
    let mut decimals = 1;
    loop {
        let s = shown(fixed(p, decimals));
        if (s.value != 0.0 && s.value != -100.0) || decimals >= 12 {
            return s;
        }
        decimals += 1;
    }
}

/// "16:9 (1.778:1)", but "2.39:1" alone.
pub fn ratio(r: &Ratio) -> String {
    with_value(&r.label, &at_least_3_digits(r.a / r.b, 3).text)
}

fn with_value(label: &str, value: &str) -> String {
    if label.ends_with(":1") { label.to_string() } else { format!("{label} ({value}:1)") }
}

fn both(inches: &Shown, cm: &Shown) -> String {
    format!("{} in ({} cm)", group(&inches.text), group(&cm.text))
}

pub(crate) fn summary(size: &Size, s: &Screen) -> String {
    let sides = format!("{} × {} in ({} × {} cm)", group(&s.width_in.text), group(&s.height_in.text), group(&s.width_cm.text), group(&s.height_cm.text));
    let ppi = s.pixels.as_ref().map_or(String::new(), |p| format!(", {} PPI", group(&p.ppi.text)));
    match size {
        Size::Diagonal(d) => format!("{}, {}: {sides}{ppi}", d.shown(), s.ratio),
        Size::Width(l) => format!("{} wide, {}: diagonal {}{ppi}", l.shown(), s.ratio, both(&s.diagonal_in, &s.diagonal_cm)),
        Size::Height(l) => format!("{} high, {}: diagonal {}{ppi}", l.shown(), s.ratio, both(&s.diagonal_in, &s.diagonal_cm)),
        Size::Sides(w, h) => format!("{} × {}: diagonal {}", w.shown(), h.shown(), both(&s.diagonal_in, &s.diagonal_cm)),
    }
}

fn change(p: &Shown, more: &str, less: &str, same: &str) -> String {
    let text = group(p.text.trim_start_matches('-'));
    match p.value {
        v if v > 0.0 => format!("{text}% {more}"),
        v if v < 0.0 => format!("{text}% {less}"),
        _ => same.to_string(),
    }
}

pub fn compared(c: &Comparison) -> String {
    let area = change(&c.area, "more area than", "less area than", "the same area as");
    let width = change(&c.width, "wider", "narrower", "equally wide");
    format!("Screen 2 has {area} screen 1 and is {width}")
}

fn signed(p: &Shown) -> String {
    let text = group(&p.text).replace('-', "−");
    match p.value {
        v if v > 0.0 => format!("+{text}%"),
        v if v < 0.0 => format!("{text}%"),
        _ => "the same".into(),
    }
}

fn table(s: &Screen) -> Vec<String> {
    let pair = |name: &str, a: &Shown, u: &str, b: &Shown, v: &str| {
        let first = format!("{} {u}", group(&a.text));
        format!("{name:<12}{first:<14}{} {v}", group(&b.text))
    };
    let mut lines = vec![
        pair("Width", &s.width_in, "in", &s.width_cm, "cm"),
        pair("Height", &s.height_in, "in", &s.height_cm, "cm"),
        pair("Diagonal", &s.diagonal_in, "in", &s.diagonal_cm, "cm"),
        pair("Area", &s.area_sq_in, "in²", &s.area_sq_cm, "cm²"),
        format!("{:<12}{}", "Ratio", with_value(&s.ratio, &s.ratio_value.text)),
    ];
    if let Some(p) = &s.pixels {
        lines.push(format!("{:<12}{} × {} ({} megapixels)", "Resolution", p.width, p.height, group(&p.megapixels.text)));
        lines.push(format!("{:<12}{} PPI", "Density", group(&p.ppi.text)));
        lines.push(format!("{:<12}{} mm", "Dot pitch", p.dot_pitch_mm.text));
    }
    lines
}

impl Outcome {
    pub fn report(&self) -> String {
        let mut lines = vec![self.summary.clone()];
        for (i, s) in self.screens.iter().enumerate() {
            lines.push(String::new());
            if self.screens.len() > 1 {
                lines.push(format!("Screen {}", i + 1));
            }
            lines.extend(table(s));
        }
        if let Some(c) = &self.comparison {
            lines.push(String::new());
            lines.push("Screen 2 compared with screen 1".into());
            for (name, p) in [("Area", Some(&c.area)), ("Width", Some(&c.width)), ("Height", Some(&c.height)), ("Diagonal", Some(&c.diagonal)), ("Density", c.ppi.as_ref())] {
                if let Some(p) = p {
                    lines.push(format!("{name:<12}{}", signed(p)));
                }
            }
        }
        for (title, list) in [("Steps", &self.steps), ("Notes", &self.notes)] {
            if !list.is_empty() {
                lines.push(String::new());
                lines.push(title.into());
                lines.extend(list.iter().map(|s| format!("- {s}")));
            }
        }
        lines.join("\n")
    }
}
