//! Slope between percent grade, degrees, ratio, rise per 12 and per mille, and the
//! rise, run and slope length that go with it.
mod parse;
mod slope;
#[cfg(test)]
mod tests;

pub use parse::MAX_CHARS;
use parse::{cleaned, length, shorten, Length};
use serde::Serialize;
use slope::{Order, Reading};

pub const RATIO_ORDERS: [&str; 2] = ["rise_to_run", "run_to_rise"];
pub const GRADE_BASES: [&str; 2] = ["run", "slope_length"];
/// Rise over run: 1,000,000%, or 89.9943 degrees.
pub const MAX_SLOPE: f64 = 10_000.0;
/// Rise over run: 1:1,000,000.
pub const MIN_SLOPE: f64 = 1e-6;
/// Metres, or as written without a unit.
pub const MAX_LENGTH: f64 = 1e6;
pub const MIN_LENGTH: f64 = 1e-6;

#[derive(Default)]
pub struct Input<'a> {
    pub slope: &'a str,
    pub ratio_order: &'a str,
    pub grade_basis: &'a str,
    pub rise: &'a str,
    pub run: &'a str,
    pub slope_length: &'a str,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Conversion {
    pub summary: String,
    /// How the input was read.
    pub read_as: String,
    pub direction: &'static str,
    /// 100 x rise / run.
    pub grade_percent: f64,
    pub degrees: f64,
    pub degrees_minutes_seconds: String,
    /// The n of 1:n. None if flat.
    pub run_per_rise: Option<f64>,
    pub ratio_rise_to_run: Option<String>,
    pub ratio_horizontal_to_vertical: Option<String>,
    pub rise_per_12: f64,
    pub per_mille: f64,
    /// 100 x rise / slope length.
    pub percent_of_slope_length: f64,
    pub slope_length_per_run: f64,
    /// The lengths are None if none was given.
    pub rise: Option<f64>,
    pub run: Option<f64>,
    pub slope_length: Option<f64>,
    /// None if the lengths were given without one.
    pub length_unit: Option<&'static str>,
    pub notes: Vec<String>,
    #[serde(skip)]
    report: String,
}

impl Conversion {
    pub fn report(&self) -> &str {
        &self.report
    }
}

/// To 12 significant digits, to drop floating-point noise.
fn twelve(v: f64) -> f64 {
    let v: f64 = format!("{v:.11e}").parse().unwrap_or(v);
    // No minus zero.
    if v == 0.0 { 0.0 } else { v }
}

/// At most `places` decimals, or three digits of a value below 1. Without thousands
/// separators, because "1,500" would be ambiguous as input.
pub(crate) fn show(v: f64, places: usize) -> String {
    let v = twelve(v);
    if v == 0.0 {
        return "0".into();
    }
    let digits = if v.abs() < 1.0 { (-v.abs().log10()).ceil().max(1.0) as usize + 2 } else { 0 };
    let places = places.max(digits);
    let step = 10_f64.powi(places as i32);
    // The factor lifts values that floating point stores just below a half.
    let rounded = (v * step * (1.0 + 2e-15)).round() / step;
    let text = format!("{rounded:.places$}");
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text }
}

fn dms(degrees: f64) -> String {
    let seconds = (degrees.abs() * 3600.0).round() as u64;
    let sign = if degrees < 0.0 && seconds > 0 { "-" } else { "" };
    format!("{sign}{}°{:02}′{:02}″", seconds / 3600, seconds / 60 % 60, seconds % 60)
}

/// "20.02 ft (20 ft 0.3 in)"
fn show_length(v: f64, unit: Option<&str>) -> String {
    let Some(unit) = unit else { return show(v, 3) };
    let text = format!("{} {unit}", show(v, 3));
    let inches = match unit {
        "ft" => v.abs() * 12.0,
        "in" => v.abs(),
        _ => return text,
    };
    let hundredths = (inches * 100.0).round() as u64;
    let (feet, rest) = (hundredths / 1200, (hundredths % 1200) as f64 / 100.0);
    let sign = if v < 0.0 { "-" } else { "" };
    match (unit, feet) {
        ("ft", _) if rest == 0.0 => text,
        ("in", 0) => text,
        (_, 0) => format!("{text} ({sign}{rest} in)"),
        _ if rest == 0.0 => format!("{text} ({sign}{feet} ft)"),
        _ => format!("{text} ({sign}{feet} ft {rest} in)"),
    }
}

/// The choice, or the first if empty.
fn choice(name: &str, text: &str, possible: &[&'static str; 2]) -> Result<bool, String> {
    let key = text.trim().chars().take(30).collect::<String>().to_lowercase().replace([' ', '-'], "_");
    match possible.iter().position(|p| *p == key) {
        Some(i) => Ok(i == 1),
        None if key.is_empty() => Ok(false),
        None => Err(format!("{name}: \"{key}\" is not possible. Use one of: {}.", possible.join(", "))),
    }
}

struct Signed {
    is_down: bool,
    length: Length,
}

fn read_length(field: &str, text: &str, notes: &mut Vec<String>) -> Result<Option<Signed>, String> {
    let s = cleaned(field, text)?;
    if s.is_empty() {
        return Ok(None);
    }
    let (is_down, unsigned) = match s.strip_prefix('-') {
        Some(r) => (true, r.trim_start()),
        None => (false, s.strip_prefix('+').unwrap_or(&s).trim_start()),
    };
    let shown = shorten(&s);
    if ["%", "°", "‰", "deg", ":"].iter().any(|u| s.contains(u)) {
        return Err(format!("{field}: \"{shown}\" is a slope, not a length. Enter it as slope."));
    }
    let l = length(unsigned, notes).map_err(|e| format!("{field}: \"{shown}\" {e}. Enter one length such as 8'6\", 30 in or 2.5 m."))?;
    if field != "rise" && (is_down || l.value == 0.0) {
        return Err(format!("{field}: \"{shown}\" must be above 0. For a slope that goes down, write the rise or the slope with a minus sign."));
    }
    if l.value != 0.0 && !(MIN_LENGTH * (1.0 - 1e-9)..=MAX_LENGTH * (1.0 + 1e-9)).contains(&l.value) {
        return Err(format!("{field}: \"{shown}\" is out of range. A length must be from 0.001 mm to 1000 km, or from 0.000001 to 1000000 without a unit."));
    }
    Ok(Some(Signed { is_down: is_down && l.value != 0.0, length: l }))
}

/// Rise over run from rise over slope length. None if vertical.
fn from_sine(v: f64) -> Option<f64> {
    (v.abs() < 1.0).then(|| v / ((1.0 - v) * (1.0 + v)).sqrt())
}

pub fn calculate(input: &Input) -> Result<Conversion, String> {
    let mut notes = Vec::new();
    let order = if choice("ratio_order", input.ratio_order, &RATIO_ORDERS)? { Order::RunToRise } else { Order::RiseToRun };
    let by_slope_length = choice("grade_basis", input.grade_basis, &GRADE_BASES)?;
    let slope = slope::slope(input.slope, order, &mut notes)?;
    let rise = read_length("rise", input.rise, &mut notes)?;
    let run = read_length("run", input.run, &mut notes)?;
    let along = read_length("slope_length", input.slope_length, &mut notes)?;

    let given: Vec<(&str, &Signed)> = [("rise", &rise), ("run", &run), ("slope_length", &along)].into_iter().filter_map(|(n, l)| l.as_ref().map(|l| (n, l))).collect();
    if slope.is_none() && given.len() < 2 {
        return Err(match given.first() {
            Some((name, _)) => format!("Only {name} is given. Enter one more of rise, run and slope_length, or a slope such as 5%."),
            None => "Nothing to convert. Enter a slope such as 5%, 5 deg, 1:20 or 4/12, or two of rise, run and slope_length.".into(),
        });
    }

    // A rise of 0 needs no unit.
    let measured: Vec<_> = given.iter().filter(|g| g.1.length.value != 0.0).collect();
    if let (Some(with), Some(without)) = (measured.iter().find(|g| g.1.length.unit.is_some()), measured.iter().find(|g| g.1.length.unit.is_none())) {
        return Err(format!("{0}: \"{1}\" has no unit, but {2} has one. Write a unit on both, such as {1} {3}.", without.0, without.1.length.shown, with.0, with.1.length.unit.map_or("ft", |u| u.0)));
    }
    let unit = [&run, &along, &rise].into_iter().flatten().find_map(|l| l.length.unit);
    let factor = unit.map_or(1.0, |u| u.1);
    let size = |l: &Option<Signed>| l.as_ref().map(|l| if l.is_down { -l.length.value } else { l.length.value });
    let all = [size(&rise), size(&run), size(&along)];
    // More than needed: calculate from the first ones and compare the others below.
    let [rise_size, run_size, along_size] = match (slope.is_some(), all) {
        (true, [_, Some(run), _]) => [None, Some(run), None],
        (true, [_, None, Some(along)]) => [None, None, Some(along)],
        (false, [Some(rise), Some(run), _]) => [Some(rise), Some(run), None],
        _ => all,
    };

    const VERTICAL: &str = "That is vertical, and a vertical line has no grade";
    let (tangent, read_as) = if let Some(s) = &slope {
        let base = if by_slope_length { "slope length" } else { "run" };
        let (value, read_as) = match s.reading {
            Reading::Degrees(d) => {
                if d >= 90.0 {
                    return Err(format!("slope: \"{}\" is {} degrees. {VERTICAL}. Enter less than 90 degrees; 100% is 45 degrees.", shorten(&s.shown), if d == 90.0 { "90" } else { "more than 90" }));
                }
                (d.to_radians().tan(), format!("{}°, the angle from horizontal", show(if s.is_down { -d } else { d }, 6)))
            }
            Reading::Over(v) => {
                let value = if by_slope_length {
                    from_sine(v).ok_or_else(|| format!("slope: \"{}\" is not possible as rise over slope length, which must be below 100%, because the rise is shorter than the slope. Set grade_basis to run if it is rise over run.", shorten(&s.shown)))?
                } else {
                    v
                };
                let read = match &s.ratio {
                    Some(r) => format!("{}, {} {} for {} of {base}", shorten(&s.shown), r.rise, if s.is_down { "down" } else { "up" }, r.run),
                    None if v == 0.0 => "flat".into(),
                    None => format!("{}, rise over {base}", shorten(&s.shown)),
                };
                // Steeper than 45 degrees: the order may be the other one.
                if v > 1.0 + 1e-9 && s.ratio.as_ref().is_some_and(|r| r.by_order) && !by_slope_length {
                    let other = format!("{}% or {}°", show(100.0 / v, 2), show((1.0 / v).atan().to_degrees(), 2));
                    notes.push(match order {
                        Order::RiseToRun => format!("This ratio was read as rise to run, which is steeper than 45°. Earthworks usually write horizontal to vertical; if that is meant, set ratio_order to run_to_rise: {other}."),
                        Order::RunToRise => format!("This ratio was read as run to rise, which is steeper than 45°. If the rise comes first, set ratio_order to rise_to_run: {other}."),
                    });
                }
                (value, read)
            }
        };
        (if s.is_down { -value } else { value }, read_as)
    } else {
        let named = given.iter().map(|(n, l)| format!("{} {}{}", n.replace('_', " "), if l.is_down { "-" } else { "" }, l.length.shown)).collect::<Vec<_>>().join(", ");
        let tangent = match (rise_size, run_size, along_size) {
            (Some(rise), Some(run), _) => rise / run,
            (Some(rise), _, Some(along)) => {
                if rise.abs() > along * (1.0 + 1e-12) {
                    return Err("slope_length must be longer than the rise. Check the units, or enter the horizontal length as run.".into());
                }
                from_sine(rise / along).ok_or_else(|| format!("The rise is as long as the slope. {VERTICAL}."))?
            }
            (_, Some(run), Some(along)) => {
                if along < run * (1.0 - 1e-12) {
                    return Err("slope_length must be at least as long as the run. Check the units, or whether the two are swapped.".into());
                }
                notes.push("A run and a slope length do not show the direction. The slope was taken as going up.".into());
                ((along - run).max(0.0) * (along + run)).sqrt() / run
            }
            _ => 0.0,
        };
        (tangent, named)
    };
    if tangent.abs() > MAX_SLOPE * (1.0 + 1e-9) {
        return Err("That is steeper than 1000000% (89.994 degrees), which is the limit. A vertical line has no grade.".into());
    }
    if tangent != 0.0 && tangent.abs() < MIN_SLOPE * (1.0 - 1e-9) {
        return Err("That is flatter than 0.0001% (1:1000000), which is the limit. Check the units, or enter 0% for flat.".into());
    }

    let tangent = twelve(tangent);
    let stretch = tangent.hypot(1.0);
    let lengths = if given.is_empty() {
        None
    } else {
        let run = match (run_size, along_size, rise_size) {
            (Some(run), ..) => run,
            // As exact as the input allows if both are known.
            (_, Some(along), Some(rise)) => ((along - rise.abs()) * (along + rise.abs())).sqrt(),
            (_, Some(along), _) => along / stretch,
            (_, _, Some(rise)) => {
                if tangent == 0.0 {
                    return Err("The slope is flat, so the rise does not say how long it is. Enter run instead of rise.".into());
                }
                if rise == 0.0 {
                    return Err("rise: 0 does not fit a slope that is not flat. Enter another rise, or a run or slope_length.".into());
                }
                if (rise < 0.0) != (tangent < 0.0) {
                    return Err("The slope and the rise have different signs. A minus sign means down; write it on both or on neither.".into());
                }
                rise / tangent
            }
            _ => 0.0,
        };
        let rise = rise_size.unwrap_or(run * tangent);
        let along = along_size.unwrap_or(rise.hypot(run));
        for ((name, given), found) in [("rise", all[0]), ("run", all[1]), ("slope_length", all[2])].into_iter().zip([rise, run, along]) {
            // Room for rounded input.
            if given.is_some_and(|g| (g - found).abs() > 0.01 * found.abs()) {
                let found = show_length(twelve(found / factor), unit.map(|u| u.0));
                return Err(format!("{name} does not fit the other values, which give {found}. Leave out the value that should be calculated."));
            }
        }
        let used = [rise_size, run_size, along_size];
        if all.iter().zip(used).any(|(a, u)| a.is_some() && u.is_none()) {
            notes.push("You entered more values than needed. They agree to within 1%.".into());
        }
        Some([rise, run, along].map(|v| twelve(v / factor)))
    };
    if given.iter().any(|g| g.1.length.value != 0.0) && unit.is_none() {
        notes.push(if given.len() > 1 { "The lengths have no unit. They were taken to be in the same unit.".into() } else { "The length has no unit. The other lengths are in the same unit.".to_string() });
    }

    let degrees = twelve(tangent.atan().to_degrees());
    let n = (tangent != 0.0).then(|| twelve(1.0 / tangent));
    let sign = if tangent < 0.0 { "-" } else { "" };
    let ratio = n.map(|n| format!("{sign}1:{}", show(n.abs(), 2)));
    let horizontal = n.map(|n| format!("{sign}{}:1", show(n.abs(), 2)));
    let sine = twelve(100.0 * tangent / stretch);
    let (percent, per_12, per_mille) = (twelve(100.0 * tangent), twelve(12.0 * tangent), twelve(1000.0 * tangent));
    let direction = if tangent > 0.0 { "up" } else if tangent < 0.0 { "down" } else { "flat" };
    let sizes = lengths.map(|l| l.map(|v| show_length(v, unit.map(|u| u.0))));

    let mut head = format!("{}% = {}°", show(percent, 2), show(degrees, 2));
    if let Some(r) = &ratio {
        head += &format!(" = {r} (rise to run)");
    }
    if direction != "up" {
        head += &format!(", {}", if direction == "down" { "downhill" } else { "flat" });
    }
    let sizes_text = sizes.as_ref().map(|[rise, run, along]| format!("Rise {rise}, run {run}, slope length {along}"));
    let summary = [Some(head.clone()), sizes_text, Some(format!("Read as: {read_as}"))].into_iter().flatten().map(|s| s + ".").collect::<Vec<_>>().join(" ");

    let mut report = format!("{head}\nRead as: {read_as}\n\n- Percent grade: {}%\n- Degrees: {}° ({})", show(percent, 2), show(degrees, 2), dms(degrees));
    if let (Some(r), Some(h)) = (&ratio, &horizontal) {
        report += &format!("\n- Ratio, rise to run: {r}\n- Ratio, horizontal to vertical: {h}");
    }
    report += &format!("\n- Roof pitch, rise over 12: {}/12\n- Per mille: {}‰\n- Rise over slope length: {}%\n- Slope length for each 1 of run: {}", show(per_12, 2), show(per_mille, 2), show(sine, 2), show(stretch, 4));
    if let Some([rise, run, along]) = &sizes {
        report += &format!("\n\nLengths\n- Rise: {rise}\n- Run: {run}\n- Slope length: {along}");
    }
    if !notes.is_empty() {
        report += "\n\nNotes";
        for note in &notes {
            report += &format!("\n- {note}");
        }
    }

    Ok(Conversion {
        summary,
        read_as,
        direction,
        grade_percent: percent,
        degrees,
        degrees_minutes_seconds: dms(degrees),
        run_per_rise: n,
        ratio_rise_to_run: ratio,
        ratio_horizontal_to_vertical: horizontal,
        rise_per_12: per_12,
        per_mille,
        percent_of_slope_length: sine,
        slope_length_per_run: twelve(stretch),
        rise: lengths.map(|l| l[0]),
        run: lengths.map(|l| l[1]),
        slope_length: lengths.map(|l| l[2]),
        length_unit: lengths.and(unit.map(|u| u.0)),
        notes,
        report,
    })
}

