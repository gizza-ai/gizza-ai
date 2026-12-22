//! Resistor color code of IEC 60062: bands to value, value to bands, and a
//! picture of the bands. All arithmetic is on exact decimals.
mod color;
mod number;
mod series;
mod svg;
#[cfg(test)]
mod tests;

pub use color::{Color, Role, COLORS};
pub use number::{Ohms, MAX_VALUE_CHARS};

use color::{named, percent};
use series::Series;

pub const MAX_BANDS_CHARS: usize = 200;

/// Everything as text; empty or "auto" means not given.
#[derive(Default, Clone, Debug)]
pub struct Input {
    pub bands: String,
    pub value: String,
    pub band_count: String,
    pub tolerance: String,
    pub tempco: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub colors: Vec<&'static Color>,
    pub ohms: Ohms,
    /// Hundredths of a percent.
    pub tolerance: Option<u32>,
    /// ppm/K
    pub tempco: Option<u32>,
    pub notes: Vec<String>,
}

pub fn run(input: &Input) -> Result<Report, String> {
    let tolerance = choice(&input.tolerance, "tolerance", "%", &TOLERANCES)?;
    let tempco = choice(&input.tempco, "tempco", "ppm/K", &TEMPCOS)?;
    let count = choice(&input.band_count, "band_count", "bands", &[300, 400, 500, 600])?.map(|n| n as usize / 100);
    match (input.bands.trim().is_empty(), input.value.trim().is_empty()) {
        (true, true) => Err("Give bands to read a resistor, for example \"yellow violet red gold\", or value to get its bands, for example \"4.7k\".".into()),
        (false, no_value) => {
            if tolerance.is_some() || tempco.is_some() {
                return Err("tolerance and tempco are only for turning a value into bands. When reading bands, their colors decide both, so leave these at auto.".into());
            }
            let mut r = decode(&input.bands, count)?;
            if !no_value {
                let wanted = number::parse(&input.value)?;
                if wanted != r.ohms {
                    return Err(format!(
                        "The bands and the value do not match: {} is {}, not {}. To read the bands, leave out value. To find the bands for the value, leave out bands.",
                        r.band_names(),
                        r.headline(),
                        wanted.pretty()
                    ));
                }
                r.notes.insert(0, "The bands match the given value.".into());
            }
            Ok(r)
        }
        (true, false) => encode(number::parse(&input.value)?, count, tolerance, tempco.map(|t| t / 100)),
    }
}

// In hundredths, like the choices they are compared with.
const TOLERANCES: [u32; 11] = [1, 2, 5, 10, 25, 50, 100, 200, 500, 1000, 2000];
const TEMPCOS: [u32; 9] = [100, 500, 1000, 1500, 2000, 2500, 5000, 10000, 25000];

/// One of a fixed list of numbers, as hundredths. Accepts "5", "5.0" and "5%".
fn choice(text: &str, name: &str, unit: &str, allowed: &[u32]) -> Result<Option<u32>, String> {
    let text = text.trim();
    if text.is_empty() || text.eq_ignore_ascii_case("auto") {
        return Ok(None);
    }
    let bare = text.strip_suffix(unit).unwrap_or(text).trim();
    let bare = bare.strip_prefix('±').unwrap_or(bare).trim();
    let found = bare
        .parse::<f64>()
        .ok()
        .and_then(|v| allowed.iter().find(|a| (f64::from(**a) - v * 100.0).abs() < 1e-6));
    found.map(|v| Some(*v)).ok_or_else(|| {
        let list: Vec<_> = allowed.iter().map(|a| percent(*a)).collect();
        let shown: String = text.chars().take(20).collect();
        format!("{name} \"{shown}\" does not exist in the color code. Use auto or one of {} ({unit}).", list.join(", "))
    })
}

fn names(colors: &[&Color]) -> String {
    colors.iter().map(|c| c.name).collect::<Vec<_>>().join(", ")
}

fn parse_colors(text: &str) -> Result<Vec<&'static Color>, String> {
    let length = text.chars().count();
    if length > MAX_BANDS_CHARS {
        return Err(format!("The band list is {length} characters long; the limit is {MAX_BANDS_CHARS}. Give 3 to 6 color names."));
    }
    let mut words: Vec<&str> =
        text.split(|c: char| c.is_whitespace() || ",;-/|[]\"'".contains(c)).filter(|w| !w.is_empty()).collect();
    // "red red orange none" is the usual way to write a missing tolerance band.
    if words.len() == 4 && words[3].eq_ignore_ascii_case("none") {
        words.pop();
    }
    words
        .iter()
        .map(|w| {
            named(w).ok_or_else(|| {
                let shown: String = w.chars().take(20).collect();
                let all: Vec<_> = COLORS.iter().map(|c| c.name).collect();
                format!("\"{shown}\" is not a band color. Use {}, separated by spaces or commas. Leave out the color of the resistor body.", all.join(", "))
            })
        })
        .collect()
}

/// What the bands say from left to right, without any notes.
fn read(colors: &[&'static Color]) -> Result<Report, String> {
    let (mut mant, mut exp, mut tolerance, mut tempco) = (0u128, 0, None, None);
    for (i, (c, role)) in colors.iter().zip(Role::layout(colors.len())).enumerate() {
        let value = match role {
            Role::Digit => c.digit.map(|d| mant = mant * 10 + u128::from(d)),
            Role::Multiplier => c.power.map(|p| exp = p),
            Role::Tolerance => c.tolerance.map(|t| tolerance = Some(t)),
            Role::Tempco => c.tempco.map(|t| tempco = Some(t)),
        };
        if value.is_none() {
            let allowed: Vec<_> = COLORS.iter().filter(|c| role.meaning(c).is_some()).map(|c| c.name).collect();
            return Err(format!(
                "Band {} of {} is the {}, which cannot be {}. Possible colors: {}.",
                i + 1,
                colors.len(),
                role.name(),
                c.name,
                allowed.join(", ")
            ));
        }
    }
    // No tolerance band means 20%.
    let tolerance = tolerance.or(Some(2000));
    Ok(Report { colors: colors.to_vec(), ohms: Ohms::new(mant, exp), tolerance, tempco, notes: Vec::new() })
}

fn zero_ohm() -> Report {
    Report {
        colors: vec![&COLORS[0]],
        ohms: Ohms::new(0, 0),
        tolerance: None,
        tempco: None,
        notes: vec!["A single black band marks a zero-ohm link (jumper). It has no tolerance band.".into()],
    }
}

fn decode(text: &str, count: Option<usize>) -> Result<Report, String> {
    let colors = parse_colors(text)?;
    if let Some(n) = count.filter(|n| *n != colors.len()) {
        return Err(format!("band_count is {n}, but bands has {}: {}. Correct one of them, or set band_count to auto.", colors.len(), names(&colors)));
    }
    match colors.len() {
        1 if colors[0].name == "black" => return Ok(zero_ohm()),
        3..=6 => {}
        n => {
            return Err(format!(
                "Found {n} band{}, but a resistor has 3 to 6 (or one black band for a zero-ohm link). Give one color per band, for example \"yellow violet red gold\".",
                if n == 1 { "" } else { "s" }
            ))
        }
    }
    let reversed: Vec<_> = colors.iter().rev().copied().collect();
    let other_way = read(&reversed).ok().filter(|r| r.colors != colors && r.colors[0].name != "black");
    let mut r = read(&colors).map_err(|e| match &other_way {
        Some(o) => format!("{e} Read from the other end, {} is {}.", names(&o.colors), o.headline()),
        None => e,
    })?;

    if colors[0].name == "black" {
        r.notes.push("The first band of a resistor is not normally black. Check the colors and the reading direction.".into());
    }
    if let Some(o) = other_way {
        let odd = !r.ohms.is_standard() && o.ohms.is_standard();
        r.notes.push(format!(
            "Read from the other end, these bands mean {}{}. Start at the end where the bands sit close together; the tolerance band is usually set apart.",
            o.headline(),
            if odd { ", which is a standard value while this one is not" } else { "" }
        ));
    }
    if let ([a, b, c, d @ Color { name: "gold" | "silver", .. }, e], Some(ppm)) = (&colors[..], colors.last().and_then(|c| c.tempco)) {
        if let Ok(old) = read(&[*a, *b, *c, *d]) {
            r.notes.push(format!(
                "On some older resistors with {} as the 4th band, that band is the tolerance and the 5th ({}) the temperature coefficient: {}, {ppm} ppm/K.",
                d.name,
                e.name,
                old.headline()
            ));
        }
    }
    r.add_color_notes();
    Ok(r)
}

fn encode(ohms: Ohms, count: Option<usize>, tolerance: Option<u32>, tempco: Option<u32>) -> Result<Report, String> {
    if ohms.mant == 0 {
        let mut r = zero_ohm();
        if count.is_some() || tolerance.is_some() || tempco.is_some() {
            r.notes.push("The chosen number of bands, tolerance and temperature coefficient do not apply to it.".into());
        }
        return Ok(r);
    }
    let count = count.unwrap_or(match (tempco, tolerance) {
        (Some(_), _) => 6,
        (None, Some(2000)) => 3,
        (None, Some(..=200)) => 5,
        _ if ohms.digits() > 2 => 5,
        _ => 4,
    });
    if tempco.is_some() && count != 6 {
        return Err(format!("Only a 6-band resistor shows a temperature coefficient. Set band_count to 6, or leave tempco at auto for {count} bands."));
    }
    match (count, tolerance) {
        (3, Some(t)) if t != 2000 => {
            return Err(format!("3 bands always mean ±20%. For ±{}% use 4 or more bands.", percent(t)));
        }
        (4.., Some(2000)) => return Err("No color stands for ±20%: it is shown by leaving out the tolerance band. Use 3 bands.".into()),
        _ => {}
    }

    let width = if count >= 5 { 3 } else { 2 };
    if ohms.digits() > width {
        let series = if width == 2 { Series::E24 } else { Series::E192 };
        let (below, above) = series.around(ohms);
        let more = if width == 2 && ohms.digits() == 3 { " 5 bands would show it exactly." } else { "" };
        return Err(format!(
            "{} needs {} digits, but {count} bands show only {width}.{more} The nearest {} values are {} and {}.",
            ohms.pretty(),
            ohms.digits(),
            series.name(),
            below.pretty(),
            above.pretty()
        ));
    }
    let pad = width - ohms.digits();
    let mant = ohms.mant * 10u128.pow(pad as u32);
    let power = ohms.exp - pad as i32;
    let Some(multiplier) = COLORS.iter().find(|c| c.power == Some(power)) else {
        let highest = if width == 2 { 99 } else { 999 };
        let four = if width == 3 && power < 0 { " 4 bands go down to 0.01 Ω." } else { "" };
        return Err(format!(
            "{} is outside the range of {count} bands: {} to {}.{four}",
            ohms.pretty(),
            Ohms::new(1, width as i32 - 4).pretty(),
            Ohms::new(highest, 9).pretty()
        ));
    };
    let mut colors: Vec<&'static Color> = mant.to_string().bytes().map(|b| &COLORS[usize::from(b - b'0')]).collect();
    colors.push(multiplier);
    let mut assumed = Vec::new();
    if count >= 4 {
        let t = tolerance.unwrap_or_else(|| {
            let t = if count == 4 { 500 } else { 100 };
            assumed.push(format!("a tolerance of ±{}%", percent(t)));
            t
        });
        colors.extend(COLORS.iter().find(|c| c.tolerance == Some(t)));
    }
    if count == 6 {
        let t = tempco.unwrap_or_else(|| {
            assumed.push("a temperature coefficient of 100 ppm/K".into());
            100
        });
        colors.extend(COLORS.iter().find(|c| c.tempco == Some(t)));
    }
    let mut r = read(&colors)?;
    if !assumed.is_empty() {
        r.notes.push(format!("Not given, so assumed: {}.", assumed.join(" and ")));
    }
    r.add_color_notes();
    Ok(r)
}

impl Ohms {
    fn is_standard(self) -> bool {
        !series::containing(self).is_empty()
    }
}

impl Report {
    /// The job of each band; empty for a zero-ohm link.
    pub fn roles(&self) -> &'static [Role] {
        if self.colors.len() < 3 {
            &[]
        } else {
            Role::layout(self.colors.len())
        }
    }

    fn add_color_notes(&mut self) {
        let roles = self.roles();
        for (c, role) in self.colors.iter().zip(roles) {
            let note = match (role, c.name) {
                (Role::Multiplier, "pink") => "Pink (×0.001) is part of the standard, but rare on real resistors.",
                (Role::Tolerance, "yellow") => "Yellow is ±0.02% in IEC 60062:2016, but some high-voltage resistors use it in place of gold (±5%). Check the datasheet.",
                (Role::Tolerance, "grey") => "Grey is ±0.01% in IEC 60062:2016. Some manufacturers use it for ±0.05%, and some high-voltage resistors in place of silver (±10%). Check the datasheet.",
                _ => continue,
            };
            self.notes.push(note.into());
        }
    }

    /// "4.7 kΩ ±5%"
    pub fn headline(&self) -> String {
        let mut s = self.ohms.pretty();
        if let Some(t) = self.tolerance {
            s += &format!(" ±{}%", percent(t));
        }
        if let Some(t) = self.tempco {
            s += &format!(", {t} ppm/K");
        }
        s
    }

    /// Lowest and highest value within the tolerance.
    pub fn range(&self) -> Option<(Ohms, Ohms)> {
        let t = u128::from(self.tolerance?);
        Some((self.ohms.scaled(10_000 - t, 4), self.ohms.scaled(10_000 + t, 4)))
    }

    pub fn band_names(&self) -> String {
        names(&self.colors)
    }

    pub fn svg(&self) -> String {
        svg::draw(self)
    }

    pub fn text(&self) -> String {
        let mut lines = vec![
            self.headline(),
            format!("Bands ({}): {}", self.colors.len(), self.band_names()),
            format!("Resistance: {} ohms", self.ohms.plain()),
        ];
        if self.ohms.mant != 0 {
            if let Some((low, high)) = self.range() {
                lines.push(format!("Range: {} to {}", low.pretty(), high.pretty()));
            }
            if let Some(t) = self.tempco {
                lines.push(format!("Temperature coefficient: {t} ppm/K, up to {} Ω per °C", self.ohms.scaled(t.into(), 6).plain()));
            }
            let series = series::containing(self.ohms);
            lines.push(if series.is_empty() {
                let s = match (self.colors.len(), self.tolerance) {
                    (..=4, _) => Series::E24,
                    (_, Some(..=99)) => Series::E192,
                    _ => Series::E96,
                };
                let (below, above) = s.around(self.ohms);
                format!("Standard value: no. Nearest in {}: {} and {}", s.name(), below.pretty(), above.pretty())
            } else {
                format!("Standard value: yes, in {}", series.join(", "))
            });
        }
        if !self.roles().is_empty() {
            lines.push(String::new());
            for (i, (c, role)) in self.colors.iter().zip(self.roles()).enumerate() {
                lines.push(format!("{}. {}: {} ({})", i + 1, c.name, role.meaning(c).unwrap_or_default(), role.name()));
            }
        }
        if !self.notes.is_empty() {
            lines.push(String::new());
            lines.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        }
        lines.join("\n")
    }
}
