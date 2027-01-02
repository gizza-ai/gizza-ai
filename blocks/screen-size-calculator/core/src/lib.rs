//! screen-size-calculator core: width, height, area and pixel density of a flat screen with
//! square pixels, and the comparison of two screens. Shared by the skill block and the page.
mod read;
mod report;

pub use report::Shown;

use gizza_ai_number_text::plain;
use read::{Length, Ratio, Resolution, Unit};
use report::{at_least_3_digits, given};

pub const CM: f64 = 2.54;
/// How far the ratio that was typed may be from that of the resolution. "21:9" monitors are
/// up to 2.9% off; the nearest different shapes, such as 16:10 and 5:3, are 4% apart.
const SAME_SHAPE: f64 = 0.03;
/// How far a measured side may be from the one that follows from the diagonal.
const SAME_SIDE: f64 = 0.01;

/// The arguments as text; an empty text is not given.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input<'a> {
    pub diagonal: &'a str,
    pub aspect_ratio: &'a str,
    pub resolution: &'a str,
    pub width: &'a str,
    pub height: &'a str,
    pub diagonal_2: &'a str,
    pub aspect_ratio_2: &'a str,
    pub resolution_2: &'a str,
}

#[derive(Clone, Debug)]
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub megapixels: Shown,
    pub ppi: Shown,
    pub dot_pitch_mm: Shown,
}

/// Every number with the digits that are shown, so that text and JSON agree.
#[derive(Clone, Debug)]
pub struct Screen {
    /// "16:9", or "1.768:1" from two sides.
    pub ratio: String,
    /// Width divided by height.
    pub ratio_value: Shown,
    pub diagonal_in: Shown,
    pub diagonal_cm: Shown,
    pub width_in: Shown,
    pub width_cm: Shown,
    pub height_in: Shown,
    pub height_cm: Shown,
    pub area_sq_in: Shown,
    pub area_sq_cm: Shown,
    pub pixels: Option<Pixels>,
}

/// Screen 2 compared with screen 1, in percent of screen 1.
#[derive(Clone, Debug)]
pub struct Comparison {
    pub area: Shown,
    pub width: Shown,
    pub height: Shown,
    pub diagonal: Shown,
    /// Only if both screens have a resolution.
    pub ppi: Option<Shown>,
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub summary: String,
    pub screens: Vec<Screen>,
    pub comparison: Option<Comparison>,
    pub steps: Vec<String>,
    pub notes: Vec<String>,
}

/// What was given for the size of a screen.
enum Size {
    Diagonal(Length),
    Width(Length),
    Height(Length),
    Sides(Length, Length),
}

/// The exact numbers, in inches, next to the rounded ones.
struct Built {
    screen: Screen,
    width: f64,
    height: f64,
    diagonal: f64,
    ppi: Option<f64>,
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    let mut notes = Vec::new();
    let n = &mut notes;
    let diagonal = read::length("diagonal", input.diagonal, n)?;
    let width = read::length("width", input.width, n)?;
    let height = read::length("height", input.height, n)?;
    let diagonal_2 = read::length("diagonal_2", input.diagonal_2, n)?;
    let mut ratio = read::ratio("aspect_ratio", input.aspect_ratio, n)?;
    let mut ratio_2 = read::ratio("aspect_ratio_2", input.aspect_ratio_2, n)?;
    let resolution = read::resolution("resolution", input.resolution, n)?;
    let resolution_2 = read::resolution("resolution_2", input.resolution_2, n)?;

    let lengths = [("diagonal", &diagonal), ("width", &width), ("height", &height), ("diagonal_2", &diagonal_2)];
    check_units(&lengths)?;
    for (_, length) in lengths {
        if let Some(Length { text, unit: Unit::Bare, .. }) = length {
            notes.push(format!("{text} has no unit and was read as inches. For centimeters write {text} cm."));
        }
    }

    let mut measured = Vec::new();
    let size = match (diagonal, width, height) {
        (Some(d), w, h) => {
            measured.extend(w.map(|l| ("width", l)));
            measured.extend(h.map(|l| ("height", l)));
            Size::Diagonal(d)
        }
        (None, Some(w), None) => Size::Width(w),
        (None, None, Some(h)) => Size::Height(h),
        (None, Some(w), Some(h)) => {
            if ratio.is_some() || resolution.is_some() {
                return Err("width and height together already give the shape. With an aspect ratio or a resolution, give only one of them: leave out height.".into());
            }
            let value = w.inches / h.inches;
            if !(0.1..=10.0).contains(&value) {
                return Err(format!("width {} and height {}: one side is more than 10 times the other. Check the numbers and the units, for example width 121.8 cm and height 68.5 cm.", w.shown(), h.shown()));
            }
            ratio = Some(Ratio { a: w.inches, b: h.inches, label: format!("{}:1", plain(value, 4)) });
            Size::Sides(w, h)
        }
        (None, None, None) => {
            return Err("The size of the screen is missing. Give the diagonal, such as 55 in, or the width or the height. For an aspect ratio or a resolution without a size, use the tool aspect-ratio-calc.".into());
        }
    };
    if diagonal_2.is_none() && (ratio_2.is_some() || resolution_2.is_some()) {
        return Err("diagonal_2 is missing. The second screen needs a diagonal, such as 65 in.".into());
    }

    let assumed = ratio.is_none() && resolution.is_none();
    let shape = shape("", ratio, &resolution, &mut notes)?;
    let mut steps = Vec::new();
    let two = diagonal_2.is_some();
    let first = build(&size, shape, resolution, if two { "Screen 1: " } else { "" }, &mut steps);
    for (name, l) in measured {
        let s = &first.screen;
        let (exact, inches, cm) = if name == "width" { (first.width, &s.width_in, &s.width_cm) } else { (first.height, &s.height_in, &s.height_cm) };
        if (l.inches / exact - 1.0).abs() > SAME_SIDE {
            return Err(format!("{name} {} does not fit the diagonal: with {} in and {} the {name} is {} in ({} cm). Leave out the one that is wrong, or give the right aspect ratio.", l.shown(), s.diagonal_in.text, s.ratio, inches.text, cm.text));
        }
        notes.push(format!("The {name} {} fits the diagonal within 1%. The result was calculated from the diagonal.", l.shown()));
    }
    let mut second = None;
    let mut assumed_2 = false;
    if let Some(d) = diagonal_2 {
        if ratio_2.is_none() && resolution_2.is_none() {
            let wide = 16.0 / 9.0;
            if (first.width / first.height / wide - 1.0).abs() > 0.01 {
                return Err(format!("The shape of the second screen is missing. The first one is {}, so it is not clear if the second has the same shape or 16:9. Give aspect_ratio_2, such as 16:9, or resolution_2.", first.screen.ratio));
            }
            assumed_2 = true;
            ratio_2 = Some(wide_screen());
        }
        let shape = self::shape("_2", ratio_2, &resolution_2, &mut notes)?;
        second = Some(build(&Size::Diagonal(d), shape, resolution_2, "Screen 2: ", &mut steps));
    }

    let which = match (assumed, assumed_2, two) {
        (true, true, _) => Some("for the two screens"),
        (true, false, true) => Some("for screen 1"),
        (false, true, _) => Some("for screen 2"),
        (true, false, false) => Some(""),
        _ => None,
    };
    if let Some(which) = which {
        let which = if which.is_empty() { String::new() } else { format!(" {which}") };
        notes.push(format!("No aspect ratio or resolution was given{which}, so 16:9 was used, the shape of nearly all TVs. Many laptops, tablets and phones have another shape: give their aspect ratio or resolution."));
    }
    for (i, s) in std::iter::once(&first).chain(&second).enumerate() {
        if s.diagonal <= 8.0 && s.width > s.height {
            let name = if two { format!("Screen {}", i + 1) } else { "The screen".into() };
            notes.push(format!("{name} is calculated on its side, as in the ratio {}. Held upright it is {} in wide and {} in high.", s.screen.ratio, s.screen.height_in.text, s.screen.width_in.text));
        }
    }
    if first.ppi.is_some() || second.as_ref().is_some_and(|s| s.ppi.is_some()) {
        notes.push("The pixel density assumes square pixels. Makers round the diagonal, so the PPI in a data sheet can differ a little.".into());
    }

    let comparison = second.as_ref().map(|s| compare(&first, s));
    let summary = match &comparison {
        Some(c) => report::compared(c),
        None => report::summary(&size, &first.screen),
    };
    Ok(Outcome {
        summary,
        comparison,
        screens: std::iter::once(first).chain(second).map(|b| b.screen).collect(),
        steps,
        notes,
    })
}

/// A number without a unit next to one in centimeters could be either.
fn check_units(lengths: &[(&str, &Option<Length>)]) -> Result<(), String> {
    let find = |metric: bool| {
        lengths.iter().find_map(|(name, l)| {
            let l = l.as_ref()?;
            let fits = if metric { matches!(l.unit, Unit::Cm | Unit::Mm) } else { l.unit == Unit::Bare };
            fits.then_some((*name, l))
        })
    };
    if let (Some((name, bare)), Some((other, metric))) = (find(false), find(true)) {
        return Err(format!("{name}: {0} has no unit, but {other} is {1}. Write {0} cm or {0} in.", bare.text, metric.shown()));
    }
    Ok(())
}

fn wide_screen() -> Ratio {
    Ratio { a: 16.0, b: 9.0, label: "16:9".into() }
}

/// The ratio to calculate with. A resolution decides; a typed ratio must fit it.
fn shape(suffix: &str, typed: Option<Ratio>, resolution: &Option<Resolution>, notes: &mut Vec<String>) -> Result<Ratio, String> {
    let Some(r) = resolution else {
        let ratio = typed.unwrap_or_else(wide_screen);
        if [(21.0, 9.0), (9.0, 21.0)].contains(&(ratio.a, ratio.b)) {
            let note = format!("{} is a trade name. Exactly 21 to 9 was used, but many monitors sold as 21:9 are 64:27 (2560 × 1080) or 43:18 (3440 × 1440). Give the resolution for the exact size.", ratio.label);
            if !notes.contains(&note) {
                notes.push(note);
            }
        }
        return Ok(ratio);
    };
    let own = r.ratio();
    if let Some(t) = typed {
        let off = |a: f64, b: f64| (a / b / (own.a / own.b) - 1.0).abs();
        let difference = off(t.a, t.b);
        let (w, h) = (r.width, r.height);
        if difference > SAME_SHAPE {
            if off(t.b, t.a) <= SAME_SHAPE {
                return Err(format!("aspect_ratio{suffix} {} and resolution{suffix} {w}x{h}: one is upright and the other is not. Both are width first. Leave out the ratio, or turn one of them around.", t.label));
            }
            return Err(format!("aspect_ratio{suffix} {} and resolution{suffix} {w}x{h} do not fit together: this resolution is {}. Leave out the one that is wrong.", t.label, report::ratio(&own)));
        }
        if difference > 1e-9 {
            notes.push(format!("{w} × {h} is {}, not exactly {}. The ratio of the resolution was used.", report::ratio(&own), t.label));
        }
    }
    Ok(own)
}

fn build(size: &Size, ratio: Ratio, resolution: Option<Resolution>, who: &str, steps: &mut Vec<String>) -> Built {
    let root = ratio.a.hypot(ratio.b);
    let (a, b) = (plain(ratio.a, 6), plain(ratio.b, 6));
    let (diagonal, width, height) = match size {
        Size::Diagonal(d) => (d.inches, d.inches * ratio.a / root, d.inches * ratio.b / root),
        Size::Width(w) => (w.inches * root / ratio.a, w.inches, w.inches * ratio.b / ratio.a),
        Size::Height(h) => (h.inches * root / ratio.b, h.inches * ratio.a / ratio.b, h.inches),
        Size::Sides(w, h) => (w.inches.hypot(h.inches), w.inches, h.inches),
    };
    let (d, w, h) = match size {
        Size::Diagonal(l) => (given(l), report::derived(width), report::derived(height)),
        Size::Width(l) => (report::derived(diagonal), given(l), report::derived(height)),
        Size::Height(l) => (report::derived(diagonal), report::derived(width), given(l)),
        Size::Sides(x, y) => (report::derived(diagonal), given(x), given(y)),
    };
    let known = match size {
        Size::Diagonal(l) => vec![(l, &d.0)],
        Size::Width(l) => vec![(l, &w.0)],
        Size::Height(l) => vec![(l, &h.0)],
        Size::Sides(x, y) => vec![(x, &w.0), (y, &h.0)],
    };
    for (l, inches) in known {
        match l.unit {
            Unit::Cm => steps.push(format!("{who}{} ÷ 2.54 ≈ {} in", l.shown(), inches.text)),
            Unit::Mm => steps.push(format!("{who}{} ÷ 25.4 ≈ {} in", l.shown(), inches.text)),
            _ => {}
        }
    }
    let (dt, wt, ht) = (&d.0.text, &w.0.text, &h.0.text);
    let root_text = format!("√({a}² + {b}²)");
    match size {
        Size::Diagonal(_) => {
            steps.push(format!("{who}width = {dt} × {a} ÷ {root_text} ≈ {wt} in"));
            steps.push(format!("{who}height = {dt} × {b} ÷ {root_text} ≈ {ht} in"));
        }
        Size::Width(_) => {
            steps.push(format!("{who}height = {wt} × {b} ÷ {a} ≈ {ht} in"));
            steps.push(format!("{who}diagonal = {wt} × {root_text} ÷ {a} ≈ {dt} in"));
        }
        Size::Height(_) => {
            steps.push(format!("{who}width = {ht} × {a} ÷ {b} ≈ {wt} in"));
            steps.push(format!("{who}diagonal = {ht} × {root_text} ÷ {b} ≈ {dt} in"));
        }
        Size::Sides(..) => steps.push(format!("{who}diagonal = √({wt}² + {ht}²) ≈ {dt} in")),
    }
    let area = width * height;
    let mut exact_ppi = None;
    let pixels = resolution.map(|r| {
        let ppi = f64::from(r.width).hypot(f64::from(r.height)) / diagonal;
        exact_ppi = Some(ppi);
        let p = Pixels {
            width: r.width,
            height: r.height,
            megapixels: at_least_3_digits(f64::from(r.width) * f64::from(r.height) / 1e6, 2),
            ppi: at_least_3_digits(ppi, 2),
            dot_pitch_mm: at_least_3_digits(25.4 / ppi, 4),
        };
        steps.push(format!("{who}pixel density = √({}² + {}²) ÷ {dt} ≈ {} PPI", r.width, r.height, p.ppi.text));
        steps.push(format!("{who}dot pitch = 25.4 ÷ {} ≈ {} mm", p.ppi.text, p.dot_pitch_mm.text));
        p
    });
    let screen = Screen {
        ratio_value: at_least_3_digits(ratio.a / ratio.b, 3),
        ratio: ratio.label,
        diagonal_in: d.0,
        diagonal_cm: d.1,
        width_in: w.0,
        width_cm: w.1,
        height_in: h.0,
        height_cm: h.1,
        area_sq_in: at_least_3_digits(area, 1),
        area_sq_cm: at_least_3_digits(area * CM * CM, 1),
        pixels,
    };
    Built { screen, width, height, diagonal, ppi: exact_ppi }
}

fn compare(one: &Built, two: &Built) -> Comparison {
    Comparison {
        area: report::percent(one.width * one.height, two.width * two.height),
        width: report::percent(one.width, two.width),
        height: report::percent(one.height, two.height),
        diagonal: report::percent(one.diagonal, two.diagonal),
        ppi: one.ppi.zip(two.ppi).map(|(a, b)| report::percent(a, b)),
    }
}

#[cfg(test)]
mod tests;
