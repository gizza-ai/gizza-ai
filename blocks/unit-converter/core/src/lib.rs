//! unit-converter core — pure compute, shared by the chat skill block and the web page.
//! Converts a numeric value between two units of the same physical category
//! (length, mass, temperature, volume, area, speed, data size, time). Each
//! linear category maps every unit to a base-unit factor and converts via the
//! base; temperature is affine, so it has its own to/from-base helpers.
//! No wafer/wasm-bindgen deps.

/// A unit: its canonical name plus accepted aliases, and how it relates to the
/// category base unit. For linear categories `factor` = "how many base units in
/// one of this unit" (e.g. km -> 1000 metres). Temperature uses the `to_base` /
/// `from_base` closures-free path in `convert`.
struct Unit {
    canonical: &'static str,
    aliases: &'static [&'static str],
    /// base units per one of this unit (linear categories only).
    factor: f64,
}

#[allow(dead_code)]
struct Category {
    name: &'static str,
    base: &'static str,
    units: &'static [Unit],
}

macro_rules! unit {
    ($canon:expr, [$($a:expr),*], $f:expr) => {
        Unit { canonical: $canon, aliases: &[$($a),*], factor: $f }
    };
}

// ---- Length (base: metre) ----
const LENGTH: &[Unit] = &[
    unit!("metre", ["meter", "metres", "meters", "m"], 1.0),
    unit!("kilometre", ["kilometer", "km", "kilometres", "kilometers"], 1000.0),
    unit!("centimetre", ["centimeter", "cm", "centimetres", "centimeters"], 0.01),
    unit!("millimetre", ["millimeter", "mm", "millimetres", "millimeters"], 0.001),
    unit!("micrometre", ["micrometer", "micron", "um", "µm"], 1e-6),
    unit!("nanometre", ["nanometer", "nm"], 1e-9),
    unit!("mile", ["miles", "mi"], 1609.344),
    unit!("yard", ["yards", "yd"], 0.9144),
    unit!("foot", ["feet", "ft"], 0.3048),
    unit!("inch", ["inches", "in"], 0.0254),
    unit!("nautical-mile", ["nautical_mile", "nmi", "nautical-miles"], 1852.0),
];

// ---- Mass (base: kilogram) ----
const MASS: &[Unit] = &[
    unit!("kilogram", ["kilograms", "kg"], 1.0),
    unit!("gram", ["grams", "g"], 0.001),
    unit!("milligram", ["milligrams", "mg"], 1e-6),
    unit!("microgram", ["micrograms", "ug", "µg"], 1e-9),
    unit!("tonne", ["tonnes", "metric-ton", "t"], 1000.0),
    unit!("pound", ["pounds", "lb", "lbs"], 0.45359237),
    unit!("ounce", ["ounces", "oz"], 0.028349523125),
    unit!("stone", ["stones", "st"], 6.35029318),
    unit!("ton-us", ["short-ton", "us-ton"], 907.18474),
    unit!("ton-uk", ["long-ton", "imperial-ton", "uk-ton"], 1016.0469088),
];

// ---- Volume (base: litre) ----
const VOLUME: &[Unit] = &[
    unit!("litre", ["liter", "litres", "liters", "l"], 1.0),
    unit!("millilitre", ["milliliter", "ml", "millilitres", "milliliters"], 0.001),
    unit!("cubic-metre", ["cubic-meter", "m3", "m^3"], 1000.0),
    unit!("cubic-centimetre", ["cubic-centimeter", "cc", "cm3"], 0.001),
    unit!("gallon-us", ["us-gallon", "gallon", "gal", "us-gal"], 3.785411784),
    unit!("gallon-uk", ["uk-gallon", "imperial-gallon", "uk-gal"], 4.54609),
    unit!("quart-us", ["us-quart", "quart", "qt"], 0.946352946),
    unit!("quart-uk", ["uk-quart", "imperial-quart"], 1.1365225),
    unit!("pint-us", ["us-pint", "pint", "pt"], 0.473176473),
    unit!("pint-uk", ["uk-pint", "imperial-pint"], 0.56826125),
    unit!("cup-us", ["us-cup", "cup"], 0.2365882365),
    unit!("fluid-ounce-us", ["us-fluid-ounce", "fluid-ounce", "fl-oz", "floz", "us-fl-oz"], 0.0295735295625),
    unit!("fluid-ounce-uk", ["uk-fluid-ounce", "imperial-fluid-ounce", "uk-fl-oz"], 0.0284130625),
    unit!("tablespoon", ["tablespoons", "tbsp", "us-tablespoon", "tablespoon-us"], 0.01478676478125),
    unit!("teaspoon", ["teaspoons", "tsp", "us-teaspoon", "teaspoon-us"], 0.00492892159375),
];

// ---- Area (base: square metre) ----
const AREA: &[Unit] = &[
    unit!("square-metre", ["square-meter", "sqm", "m2", "m^2", "square-m"], 1.0),
    unit!("square-kilometre", ["square-kilometer", "sqkm", "km2", "km^2", "square-km"], 1e6),
    unit!("square-centimetre", ["square-centimeter", "cm2", "cm^2", "square-cm"], 1e-4),
    unit!("square-millimetre", ["square-millimeter", "mm2", "mm^2", "square-mm"], 1e-6),
    unit!("hectare", ["hectares", "ha"], 10000.0),
    unit!("acre", ["acres", "ac"], 4046.8564224),
    unit!("square-mile", ["sqmi", "mi2", "mi^2", "square-mi"], 2589988.110336),
    unit!("square-yard", ["sqyd", "yd2", "yd^2", "square-yd"], 0.83612736),
    unit!("square-foot", ["square-feet", "sqft", "ft2", "ft^2", "square-ft"], 0.09290304),
    unit!("square-inch", ["sqin", "in2", "in^2", "square-in"], 0.00064516),
];

// ---- Speed (base: metre per second) ----
const SPEED: &[Unit] = &[
    unit!("metre-per-second", ["meter-per-second", "mps", "m/s", "m/sec"], 1.0),
    unit!("kilometre-per-hour", ["kilometer-per-hour", "kmh", "kph", "km/h", "km/hr", "kmph"], 0.2777777777777778),
    unit!("mile-per-hour", ["miles-per-hour", "mph", "mi/h"], 0.44704),
    unit!("foot-per-second", ["feet-per-second", "fps", "ft/s"], 0.3048),
    unit!("knot", ["knots", "kn", "kt", "kts"], 0.5144444444444445),
];

// ---- Data size (base: byte; decimal SI + binary IEC) ----
const DATA: &[Unit] = &[
    unit!("byte", ["bytes", "b"], 1.0),
    unit!("bit", ["bits"], 0.125),
    unit!("kilobit", ["kbit"], 125.0),
    unit!("megabit", ["mbit"], 125e3),
    unit!("gigabit", ["gbit"], 125e6),
    unit!("terabit", ["tbit"], 125e9),
    unit!("petabit", ["pbit"], 125e12),
    unit!("kibibit", ["kibit"], 128.0),
    unit!("mebibit", ["mibit"], 131072.0),
    unit!("gibibit", ["gibit"], 134217728.0),
    unit!("tebibit", ["tibit"], 137438953472.0),
    unit!("pebibit", ["pibit"], 140737488355328.0),
    unit!("kilobyte", ["kilobytes", "kb"], 1e3),
    unit!("megabyte", ["megabytes", "mb"], 1e6),
    unit!("gigabyte", ["gigabytes", "gb"], 1e9),
    unit!("terabyte", ["terabytes", "tb"], 1e12),
    unit!("petabyte", ["petabytes", "pb"], 1e15),
    unit!("kibibyte", ["kibibytes", "kib"], 1024.0),
    unit!("mebibyte", ["mebibytes", "mib"], 1048576.0),
    unit!("gibibyte", ["gibibytes", "gib"], 1073741824.0),
    unit!("tebibyte", ["tebibytes", "tib"], 1099511627776.0),
    unit!("pebibyte", ["pebibytes", "pib"], 1125899906842624.0),
];

// ---- Time (base: second) ----
const TIME: &[Unit] = &[
    unit!("second", ["seconds", "s", "sec", "secs"], 1.0),
    unit!("millisecond", ["milliseconds", "ms", "msec", "msecs"], 0.001),
    unit!("microsecond", ["microseconds", "us", "µs"], 1e-6),
    unit!("nanosecond", ["nanoseconds", "ns"], 1e-9),
    unit!("minute", ["minutes", "min", "mins"], 60.0),
    unit!("hour", ["hours", "h", "hr", "hrs"], 3600.0),
    unit!("day", ["days", "d"], 86400.0),
    unit!("week", ["weeks", "wk", "wks"], 604800.0),
    unit!("month", ["months", "mo"], 2629800.0), // Julian year / 12 (30.4375 d)
    unit!("year", ["years", "yr", "yrs"], 31557600.0), // Julian year (365.25 d)
];

// Temperature is affine (offset + scale), handled specially.
const TEMP_UNITS: &[(&str, &[&str])] = &[
    ("celsius", &["c", "centigrade", "°c", "degc"]),
    ("fahrenheit", &["f", "°f", "degf"]),
    ("kelvin", &["k", "°k"]),
    ("rankine", &["r", "°r", "ra"]),
    ("reaumur", &["re", "°re", "réaumur", "reaumur-scale"]),
];

const CATEGORIES: &[Category] = &[
    Category { name: "length", base: "metre", units: LENGTH },
    Category { name: "mass", base: "kilogram", units: MASS },
    Category { name: "volume", base: "litre", units: VOLUME },
    Category { name: "area", base: "square-metre", units: AREA },
    Category { name: "speed", base: "metre-per-second", units: SPEED },
    Category { name: "data", base: "byte", units: DATA },
    Category { name: "time", base: "second", units: TIME },
];

/// Symbols whose lower-case spelling is documented as bytes ("mb" = megabyte),
/// while a capital prefix with a lower-case "b" means bits by SI/IEC convention.
const BYTE_SYMBOLS: &[&str] = &["kb", "mb", "gb", "tb", "pb", "kib", "mib", "gib", "tib", "pib"];

/// Tidy a typed unit without touching its case: words are joined by single
/// hyphens, full stops go, and look-alike symbols become the ones in the tables.
fn tidy(s: &str) -> String {
    let mut plain = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '.' => {}
            '_' | '-' => plain.push(' '),
            '²' => plain.push('2'),
            '³' => plain.push('3'),
            '\u{03bc}' => plain.push('\u{00b5}'), // Greek mu -> micro sign
            '℃' => plain.push_str("°c"),
            '℉' => plain.push_str("°f"),
            c => plain.push(c),
        }
    }
    plain.split_whitespace().collect::<Vec<_>>().join("-")
}

/// Table spelling of a tidied unit: lower case, except that the case tells bits
/// from bytes ("Mb" -> "mbit", "b" -> "bit"), and "sq" is short for "square".
fn table_key(tidied: &str) -> String {
    let lower = tidied.to_lowercase();
    if tidied.ends_with('b')
        && (tidied == "b" || (tidied != lower && BYTE_SYMBOLS.contains(&lower.as_str())))
    {
        return format!("{}bit", &lower[..lower.len() - 1]);
    }
    match lower.strip_prefix("sq-") {
        Some(rest) => format!("square-{rest}"),
        None => lower,
    }
}

/// Turn plural words into singular ones ("square-feet" -> "square-foot"). Words
/// of three letters or fewer are left alone: "us" and "bps" are not plurals.
fn singular(tidied: &str) -> String {
    tidied
        .split('-')
        .map(|w| match w.to_ascii_lowercase().as_str() {
            "feet" => "foot",
            "inches" => "inch",
            l if l.len() > 3 && l.ends_with('s') => &w[..w.len() - 1],
            _ => w,
        })
        .collect::<Vec<_>>()
        .join("-")
}

/// A recognised unit.
#[derive(Clone, Copy)]
enum Found {
    Temp(&'static str),
    Linear(&'static Category, &'static Unit),
}

impl Found {
    fn canonical(self) -> &'static str {
        match self {
            Found::Temp(name) => name,
            Found::Linear(_, unit) => unit.canonical,
        }
    }

    fn category(self) -> &'static str {
        match self {
            Found::Temp(_) => "temperature",
            Found::Linear(cat, _) => cat.name,
        }
    }
}

/// Every unit with its aliases.
fn all_units() -> impl Iterator<Item = (Found, &'static [&'static str])> {
    let temps = TEMP_UNITS.iter().map(|(name, aliases)| (Found::Temp(name), *aliases));
    let linear = CATEGORIES
        .iter()
        .flat_map(|cat| cat.units.iter().map(move |u| (Found::Linear(cat, u), u.aliases)));
    temps.chain(linear)
}

/// Find a unit by name, alias or plural.
fn find(name: &str) -> Option<Found> {
    let tidied = tidy(name);
    [table_key(&tidied), table_key(&singular(&tidied))].iter().find_map(|key| {
        all_units()
            .find(|(unit, aliases)| unit.canonical() == key || aliases.contains(&key.as_str()))
            .map(|(unit, _)| unit)
    })
}

fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let substituted = diagonal + usize::from(ca != *cb);
            diagonal = row[j + 1];
            row[j + 1] = substituted.min(diagonal + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// Units whose name is a likely typo away from `key`, the closest only.
fn near_matches(key: &str) -> Vec<&'static str> {
    let allowed = match key.chars().count() {
        4..=6 => 1,
        7..=30 => 2,
        _ => return Vec::new(),
    };
    // "uk-cup" is one letter from "us-cup" but is not a typo for it.
    let imperial = |s: &str| s.split('-').any(|w| w == "uk" || w == "imperial");
    let mut best = allowed;
    let mut names = Vec::new();
    for (unit, aliases) in all_units() {
        let distance = std::iter::once(unit.canonical())
            .chain(aliases.iter().copied())
            .filter(|a| a.len() >= 4 && imperial(a) == imperial(key))
            .map(|a| edit_distance(key, a))
            .min();
        match distance {
            Some(d) if d < best => {
                best = d;
                names = vec![unit.canonical()];
            }
            Some(d) if d == best => names.push(unit.canonical()),
            _ => {}
        }
    }
    names
}

/// Say what to type instead of an unknown unit. `other` is the unit on the other
/// side of the conversion, if that one is known.
fn unknown_unit(name: &str, other: Option<Found>) -> String {
    let key = table_key(&singular(&tidy(name)));
    if key == "ton" {
        return format!(
            "'{}' is ambiguous: use us-ton (short ton, 907.18474 kg), uk-ton (long ton, \
             1016.0469088 kg) or tonne (metric, 1000 kg)",
            name.trim()
        );
    }
    let mut shown: String = name.trim().chars().take(40).collect();
    if shown.len() < name.trim().len() {
        shown.push('…');
    }
    let near = near_matches(&table_key(&tidy(name)));
    if !near.is_empty() {
        return format!("unknown unit '{shown}'; did you mean {}?", near.join(" or "));
    }
    let list = |category: &str| {
        let names: Vec<_> = all_units()
            .filter(|(unit, _)| unit.category() == category)
            .map(|(unit, _)| unit.canonical())
            .collect();
        format!("{category} units: {}", names.join(", "))
    };
    let lists = match other {
        Some(unit) => list(unit.category()),
        None => std::iter::once("temperature")
            .chain(CATEGORIES.iter().map(|c| c.name))
            .map(list)
            .collect::<Vec<_>>()
            .join("; "),
    };
    format!("unknown unit '{shown}'; {lists}")
}

fn temp_to_celsius(value: f64, unit: &str) -> f64 {
    match unit {
        "celsius" => value,
        "fahrenheit" => (value - 32.0) * 5.0 / 9.0,
        "kelvin" => value - 273.15,
        "rankine" => (value - 491.67) * 5.0 / 9.0,
        "reaumur" => value * 5.0 / 4.0,
        _ => value,
    }
}

fn temp_from_celsius(c: f64, unit: &str) -> f64 {
    match unit {
        "celsius" => c,
        "fahrenheit" => c * 9.0 / 5.0 + 32.0,
        "kelvin" => c + 273.15,
        "rankine" => (c + 273.15) * 9.0 / 5.0,
        "reaumur" => c * 4.0 / 5.0,
        _ => c,
    }
}

/// Convert between two temperature scales.
fn convert_temp(value: f64, from: &str, to: &str) -> Result<f64, String> {
    // Compared on the unit's own scale, so that rounding cannot reject the limit.
    if value < temp_from_celsius(-273.15, from) - 1e-9 {
        return Err(format!("{} {from} is below absolute zero", fmt_value(value)));
    }
    // Scales with the same zero point need no offset, which would cost digits.
    Ok(match (from, to) {
        _ if from == to => value,
        ("kelvin", "rankine") => value * 9.0 / 5.0,
        ("rankine", "kelvin") => value * 5.0 / 9.0,
        ("celsius", "reaumur") | ("reaumur", "celsius") => {
            temp_from_celsius(temp_to_celsius(value, from), to)
        }
        _ => {
            let out = temp_from_celsius(temp_to_celsius(value, from), to);
            // The offsets leave noise around 1e-13, e.g. for 0 K in fahrenheit.
            if out.abs() < 1000.0 { (out * 1e12).round() / 1e12 } else { out }
        }
    })
}

/// Convert between two units of one linear category.
fn convert_linear(value: f64, from: &Unit, to: &Unit) -> f64 {
    if from.canonical == to.canonical {
        return value;
    }
    let base = value * from.factor;
    if base.is_normal() {
        base / to.factor
    } else {
        // The base unit is out of range, but the result need not be.
        value * (from.factor / to.factor)
    }
}

/// The result of a conversion.
#[derive(Debug, Clone)]
pub struct Conversion {
    pub value: f64,
    pub category: &'static str,
    pub from_unit: String,
    pub to_unit: String,
}

/// Convert `value` from unit `from` to unit `to`. The category is inferred from
/// the units; both units must belong to the same category (or both be
/// temperatures). Returns the converted value plus metadata.
pub fn convert(value: f64, from: &str, to: &str) -> Result<Conversion, String> {
    if !value.is_finite() {
        return Err("value must be a finite number".into());
    }
    if from.trim().is_empty() || to.trim().is_empty() {
        return Err("both 'from' and 'to' units are required".into());
    }
    let (fu, tu) = match (find(from), find(to)) {
        (Some(fu), Some(tu)) => (fu, tu),
        (None, other) => return Err(unknown_unit(from, other)),
        (other, None) => return Err(unknown_unit(to, other)),
    };

    let out = match (fu, tu) {
        (Found::Temp(f), Found::Temp(t)) => convert_temp(value, f, t)?,
        (Found::Linear(fc, f), Found::Linear(tc, t)) if fc.name == tc.name => {
            convert_linear(value, f, t)
        }
        _ => {
            let mut message = format!(
                "cannot convert {} ({}) to {} ({})",
                fu.canonical(),
                fu.category(),
                tu.canonical(),
                tu.category()
            );
            let sides = [(fu, tu), (tu, fu)];
            if sides.iter().any(|(a, b)| a.canonical() == "ounce" && b.category() == "volume") {
                message.push_str("; for liquids use fluid-ounce (fl-oz)");
            }
            return Err(message);
        }
    };
    if !out.is_finite() {
        return Err(format!("the result in {} is too large to calculate", tu.canonical()));
    }
    // Below the normal range an f64 loses digits, and finally becomes 0.
    if matches!(fu, Found::Linear(..)) && out.abs() < value.abs() && !out.is_normal() {
        return Err(format!("the result in {} is too small to calculate", tu.canonical()));
    }
    Ok(Conversion {
        value: out,
        category: fu.category(),
        from_unit: fu.canonical().to_string(),
        to_unit: tu.canonical().to_string(),
    })
}

/// Significant digits an f64 calculation can show without rounding noise.
const MAX_DIGITS: i32 = 15;

/// Format a float for display: up to 12 decimal places, more where a small
/// number needs them for 12 significant figures, but never more than
/// `MAX_DIGITS` significant digits. Trailing zeros are trimmed, and extreme
/// magnitudes use scientific notation.
pub fn fmt_value(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let abs = v.abs();
    if !(1e-9..1e15).contains(&abs) {
        // Whole numbers up to 2^53 are exact, so all their digits count.
        if v.fract() == 0.0 && abs <= 9007199254740992.0 {
            return format!("{v:e}");
        }
        let s = format!("{:.*e}", MAX_DIGITS as usize - 1, v);
        let (mantissa, exponent) = s.split_once('e').unwrap_or((&s, "0"));
        return format!("{}e{exponent}", trim_zeros(mantissa));
    }
    let magnitude = abs.log10().floor() as i32;
    let decimals = (11 - magnitude).max(12).min(MAX_DIGITS - 1 - magnitude).max(0);
    trim_zeros(&format!("{:.*}", decimals as usize, v)).to_string()
}

fn trim_zeros(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    }
}

/// Convenience: convert and render a one-line "X unit = Y unit" string.
pub fn convert_to_string(value: f64, from: &str, to: &str) -> Result<String, String> {
    let c = convert(value, from, to)?;
    Ok(format!(
        "{} {} = {} {}",
        fmt_value(value),
        c.from_unit,
        fmt_value(c.value),
        c.to_unit
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-6, "expected {b}, got {a}");
    }

    #[test]
    fn length_km_to_miles() {
        let c = convert(5.0, "km", "miles").unwrap();
        assert_eq!(c.category, "length");
        approx(c.value, 3.106855961);
    }

    #[test]
    fn length_inch_to_cm() {
        let c = convert(1.0, "inch", "cm").unwrap();
        approx(c.value, 2.54);
    }

    #[test]
    fn mass_pound_to_kg() {
        let c = convert(10.0, "lb", "kg").unwrap();
        approx(c.value, 4.5359237);
    }

    #[test]
    fn temp_c_to_f() {
        let c = convert(100.0, "celsius", "fahrenheit").unwrap();
        assert_eq!(c.category, "temperature");
        approx(c.value, 212.0);
    }

    #[test]
    fn temp_f_to_c() {
        approx(convert(32.0, "f", "c").unwrap().value, 0.0);
    }

    #[test]
    fn temp_c_to_k() {
        approx(convert(0.0, "c", "k").unwrap().value, 273.15);
    }

    #[test]
    fn temp_k_to_r() {
        approx(convert(0.0, "kelvin", "rankine").unwrap().value, 0.0);
        approx(convert(273.15, "kelvin", "rankine").unwrap().value, 491.67);
    }

    #[test]
    fn temp_c_to_reaumur() {
        approx(convert(100.0, "celsius", "reaumur").unwrap().value, 80.0);
        approx(convert(80.0, "reaumur", "celsius").unwrap().value, 100.0);
    }

    #[test]
    fn volume_gallon_to_litre() {
        approx(convert(1.0, "gallon", "litre").unwrap().value, 3.785411784);
    }

    #[test]
    fn area_acre_to_sqm() {
        approx(convert(1.0, "acre", "square-metre").unwrap().value, 4046.8564224);
    }

    #[test]
    fn speed_mph_to_kmh() {
        approx(convert(60.0, "mph", "kmh").unwrap().value, 96.56064);
    }

    #[test]
    fn data_gb_to_mb() {
        approx(convert(1.0, "gb", "mb").unwrap().value, 1000.0);
    }

    #[test]
    fn data_gib_to_mib() {
        approx(convert(1.0, "gib", "mib").unwrap().value, 1024.0);
    }

    #[test]
    fn time_hour_to_minutes() {
        approx(convert(2.0, "hours", "minutes").unwrap().value, 120.0);
    }

    #[test]
    fn round_trip() {
        let c = convert(123.456, "metre", "foot").unwrap();
        let back = convert(c.value, "foot", "metre").unwrap();
        approx(back.value, 123.456);
    }

    #[test]
    fn to_string_form() {
        let s = convert_to_string(1.0, "km", "m").unwrap();
        assert_eq!(s, "1 kilometre = 1000 metre");
    }

    #[test]
    fn unknown_unit_errors() {
        assert!(convert(1.0, "furlong", "metre").is_err());
        assert!(convert(1.0, "metre", "parsec").is_err());
    }

    #[test]
    fn cross_category_errors() {
        let e = convert(1.0, "metre", "kilogram").unwrap_err();
        assert!(e.contains("length") && e.contains("mass"), "got: {e}");
    }

    #[test]
    fn temp_to_length_errors() {
        assert!(convert(1.0, "celsius", "metre").is_err());
        assert!(convert(1.0, "metre", "celsius").is_err());
    }

    #[test]
    fn nonfinite_errors() {
        assert!(convert(f64::NAN, "m", "m").is_err());
        assert!(convert(f64::INFINITY, "m", "m").is_err());
    }

    #[test]
    fn fmt_trims_zeros() {
        assert_eq!(fmt_value(1.5), "1.5");
        assert_eq!(fmt_value(1000.0), "1000");
        assert_eq!(fmt_value(0.0), "0");
    }

    #[track_caller]
    fn line(value: f64, from: &str, to: &str, want: &str) {
        assert_eq!(convert_to_string(value, from, to).as_deref(), Ok(want));
    }

    #[track_caller]
    fn error(value: f64, from: &str, to: &str) -> String {
        convert_to_string(value, from, to).unwrap_err()
    }

    // Expected values below follow from the legal definitions: 1 in = 2.54 cm,
    // 1 US gallon = 231 in3 (NIST Handbook 44, appendix C), 1 UK gallon =
    // 4.54609 L (Weights and Measures Act 1985, schedule 1).

    #[test]
    fn plurals_are_accepted() {
        line(5.0, "gallons", "litres", "5 gallon-us = 18.92705892 litre");
        line(2.0, "cups", "ml", "2 cup-us = 473.176473 millilitre");
        line(8.0, "pints", "gallons", "8 pint-us = 1 gallon-us");
        line(4.0, "quarts", "gallons", "4 quart-us = 1 gallon-us");
        line(128.0, "fluid-ounces", "gallon", "128 fluid-ounce-us = 1 gallon-us");
        line(1.0, "uk-gallons", "litres", "1 gallon-uk = 4.54609 litre");
        line(273.15, "kelvins", "celsius", "273.15 kelvin = 0 celsius");
        line(1.0, "square-miles", "square-kilometres", "1 square-mile = 2.589988110336 square-kilometre");
        line(1.0, "square-yards", "square-metres", "1 square-yard = 0.83612736 square-metre");
        line(144.0, "square-inches", "square-feet", "144 square-inch = 1 square-foot");
        line(1000.0, "nanometres", "micrometres", "1000 nanometre = 1 micrometre");
        line(1000.0, "microns", "mm", "1000 micrometre = 1 millimetre");
        line(1.0, "short-tons", "lb", "1 ton-us = 2000 pound");
    }

    #[test]
    fn every_name_works_in_the_plural_and_with_spaces() {
        for (unit, _) in all_units() {
            let name = unit.canonical();
            let plural = match name {
                "foot" => "feet".to_string(),
                "inch" => "inches".to_string(),
                "square-foot" => "square-feet".to_string(),
                "square-inch" => "square-inches".to_string(),
                "foot-per-second" => "feet-per-second".to_string(),
                _ => match name.split_once("-per-") {
                    Some((a, b)) => format!("{a}s-per-{b}"),
                    None => match name.strip_suffix("-us").or(name.strip_suffix("-uk")) {
                        Some(stem) => format!("{stem}s{}", &name[stem.len()..]),
                        None => format!("{name}s"),
                    },
                },
            };
            for typed in [plural.clone(), plural.replace('-', " "), name.replace('-', "_"), name.to_uppercase()] {
                assert_eq!(find(&typed).map(Found::canonical), Some(name), "{typed}");
            }
        }
    }

    #[test]
    fn no_alias_is_shadowed_by_another_unit() {
        for (unit, aliases) in all_units() {
            // "b" alone is a bit; its capital "B" is the byte.
            for alias in aliases.iter().filter(|a| **a != "b") {
                assert_eq!(find(alias).map(Found::canonical), Some(unit.canonical()), "{alias}");
            }
        }
    }

    #[test]
    fn square_units_accept_sq() {
        line(1.0, "sq-mile", "km2", "1 square-mile = 2.589988110336 square-kilometre");
        line(1.0, "sq-foot", "m2", "1 square-foot = 0.09290304 square-metre");
        line(1.0, "sq-yard", "sq-ft", "1 square-yard = 9 square-foot");
        line(1.0, "sq-inch", "sq-mm", "1 square-inch = 645.16 square-millimetre");
        line(1.0, "sq-km", "sq-m", "1 square-kilometre = 1000000 square-metre");
        line(1.0, "Sq. Ft.", "square in", "1 square-foot = 144 square-inch");
    }

    #[test]
    fn bare_ton_names_the_alternatives() {
        for ton in ["ton", "tons", "Tons"] {
            for e in [error(1.0, ton, "kg"), error(1.0, "kg", ton)] {
                assert!(e.contains("us-ton") && e.contains("uk-ton") && e.contains("tonne"), "{e}");
            }
        }
        line(1.0, "uk-ton", "lb", "1 ton-uk = 2240 pound");
    }

    #[test]
    fn spaces_and_underscores_work_like_hyphens() {
        line(1.0, "mile per hour", "mph", "1 mile-per-hour = 1 mile-per-hour");
        line(1.0, "miles per hour", "km/h", "1 mile-per-hour = 1.609344 kilometre-per-hour");
        line(1.0, "nautical miles", "m", "1 nautical-mile = 1852 metre");
        line(1.0, "square_foot", "square  inches", "1 square-foot = 144 square-inch");
        line(8.0, "fl. oz.", "cup", "8 fluid-ounce-us = 1 cup-us");
    }

    // SI brochure / IEC 80000-13: 1 byte = 8 bit, M = 10^6, Mi = 2^20.
    #[test]
    fn capital_prefix_with_small_b_is_bits() {
        line(100.0, "Mb", "MB", "100 megabit = 12.5 megabyte");
        line(8.0, "Kb", "kB", "8 kilobit = 1 kilobyte");
        line(1.0, "Gb", "Mbit", "1 gigabit = 1000 megabit");
        line(8.0, "Mib", "MiB", "8 mebibit = 1 mebibyte");
        line(8.0, "b", "B", "8 bit = 1 byte");
        // Documented on the page: all lower case is bytes.
        line(1.0, "gb", "mb", "1 gigabyte = 1000 megabyte");
        line(1.0, "gib", "mib", "1 gibibyte = 1024 mebibyte");
        line(1.0, "Lb", "oz", "1 pound = 16 ounce");
    }

    #[test]
    fn small_results_keep_twelve_significant_figures() {
        // 0.001 / 1609.344 = 6.21371192237333969...e-7
        line(1.0, "mm", "mile", "1 millimetre = 0.000000621371192237 mile");
        line(123456.789012345, "m", "m", "123456.789012345 metre = 123456.789012345 metre");
        // Whole digits are never rounded away: 2^40 and 2^50.
        line(1.0, "TiB", "byte", "1 tebibyte = 1099511627776 byte");
        line(1.0, "PiB", "byte", "1 pebibyte = 1.125899906842624e15 byte");
        assert_eq!(fmt_value(3.1557600000000005e18), "3.15576e18");
        assert_eq!(fmt_value(-1.0 / 3e10), "-3.33333333333333e-11");
    }

    #[test]
    fn a_month_is_a_twelfth_of_a_julian_year() {
        line(1.0, "month", "day", "1 month = 30.4375 day");
        line(1.0, "year", "months", "1 year = 12 month");
    }

    #[test]
    fn errors_blame_the_right_unit() {
        assert_eq!(error(1.0, "c", "m"), "cannot convert celsius (temperature) to metre (length)");
        assert_eq!(error(1.0, "m", "c"), "cannot convert metre (length) to celsius (temperature)");
        assert_eq!(
            error(1.0, "celsius", "xx"),
            "unknown unit 'xx'; temperature units: celsius, fahrenheit, kelvin, rankine, reaumur"
        );
        assert!(error(1.0, "oz", "ml").contains("fluid-ounce"));
        assert!(error(1.0, "ml", "oz").contains("fluid-ounce"));
        assert!(!error(1.0, "oz", "m").contains("fluid-ounce"));
        assert_eq!(error(1.0, "celcius", "f"), "unknown unit 'celcius'; did you mean celsius?");
        assert_eq!(error(1.0, "m", "kilometr"), "unknown unit 'kilometr'; did you mean kilometre?");
        // There is no imperial cup in the table; never offer the US one as a typo.
        assert!(!error(1.0, "uk-cup", "ml").contains("did you mean cup-us"));
        assert!(error(1.0, &"é".repeat(50_000), "m").len() < 400);
    }

    #[test]
    fn results_out_of_range_are_errors() {
        assert!(error(1e308, "km", "mm").contains("too large"));
        assert!(error(1e308, "c", "f").contains("too large"));
        assert!(error(1e-320, "mm", "km").contains("too small"));
        line(1e308, "km", "km", "1e308 kilometre = 1e308 kilometre");
        line(1e308, "km", "mile", "1e308 kilometre = 6.21371192237334e307 mile");
        line(0.0, "km", "m", "0 kilometre = 0 metre");
    }

    // Absolute zero is 0 K = -273.15 C = -459.67 F (SI brochure, NIST SP 811).
    #[test]
    fn temperatures_stop_at_absolute_zero() {
        for (value, unit) in [(-10.0, "K"), (-273.16, "C"), (-459.68, "F"), (-1.0, "R"), (-218.53, "re")] {
            assert!(error(value, unit, "C").contains("below absolute zero"), "{value} {unit}");
        }
        line(0.0, "K", "F", "0 kelvin = -459.67 fahrenheit");
        line(-459.67, "F", "K", "-459.67 fahrenheit = 0 kelvin");
        line(-273.15, "C", "R", "-273.15 celsius = 0 rankine");
        line(-218.52, "re", "K", "-218.52 reaumur = 0 kelvin");
        line(0.001, "K", "R", "0.001 kelvin = 0.0018 rankine");
        line(-40.0, "F", "C", "-40 fahrenheit = -40 celsius");
    }

    #[test]
    fn uk_measures_and_common_symbols() {
        line(1.0, "imperial-pint", "litre", "1 pint-uk = 0.56826125 litre");
        line(1.0, "pint-uk", "uk-fl-oz", "1 pint-uk = 20 fluid-ounce-uk");
        line(4.0, "uk-quarts", "uk-gallon", "4 quart-uk = 1 gallon-uk");
        line(1.0, "ft²", "in²", "1 square-foot = 144 square-inch");
        line(1.0, "m³", "l", "1 cubic-metre = 1000 litre");
        line(100.0, "℃", "℉", "100 celsius = 212 fahrenheit");
        line(1.0, "mm", "\u{03bc}m", "1 millimetre = 1000 micrometre");
        line(1.0, "sec", "msec", "1 second = 1000 millisecond");
        line(1.0, "ms", "\u{03bc}s", "1 millisecond = 1000 microsecond");
        line(36.0, "km/hr", "m/sec", "36 kilometre-per-hour = 10 metre-per-second");
        line(1.852, "kmph", "kts", "1.852 kilometre-per-hour = 1 knot");
    }
}
