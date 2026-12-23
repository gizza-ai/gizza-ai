//! Reading speeds, angles, lengths and gravity as people write them. Everything
//! that could mean two things is refused, or named in a note.

pub const MAX_CHARS: usize = 60;
pub const STANDARD_G: f64 = 9.80665;
pub const MAX_SPEED: f64 = 100_000.0;
pub const MAX_LENGTH: f64 = 10_000_000.0;
/// The smallest speed (m/s) and length (m) that is not zero.
pub const MIN_SIZE: f64 = 0.001;
pub const MIN_GRAVITY: f64 = 0.01;
pub const MAX_GRAVITY: f64 = 1000.0;
pub const FOOT: f64 = 0.3048;

/// Equatorial gravity in m/s²: NASA/JPL "Planetary Physical Parameters"
/// (ssd.jpl.nasa.gov/planets/phys_par.html); Moon: NASA NSSDC Moon Fact Sheet;
/// Earth: standard gravity, ISO 80000-3.
pub const BODIES: [(&str, f64); 10] = [
    ("Earth", STANDARD_G),
    ("Moon", 1.62),
    ("Mars", 3.71),
    ("Mercury", 3.70),
    ("Venus", 8.87),
    ("Jupiter", 24.79),
    ("Saturn", 10.44),
    ("Uranus", 8.87),
    ("Neptune", 11.15),
    ("Pluto", 0.62),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Units {
    Metric,
    Imperial,
}

impl Units {
    pub fn new(name: &str) -> Result<Self, String> {
        match name.trim() {
            "" | "metric" => Ok(Self::Metric),
            "imperial" => Ok(Self::Imperial),
            other => Err(format!("units must be metric or imperial, not \"{}\".", shorten(other))),
        }
    }
    /// Meters in one unit of length.
    pub fn meters(self) -> f64 {
        if self == Self::Metric { 1.0 } else { FOOT }
    }
    pub fn length(self) -> &'static str {
        if self == Self::Metric { "m" } else { "ft" }
    }
}

/// A quantity in SI units (angles in degrees), and how it was written if that
/// was not in the output unit.
#[derive(Clone, Debug, PartialEq)]
pub struct Quantity {
    pub value: f64,
    pub given: Option<String>,
}

pub fn shorten(s: &str) -> String {
    let clean: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    match clean.char_indices().nth(40) {
        Some((i, _)) => format!("{}...", &clean[..i]),
        None => clean,
    }
}

/// Trimmed, with typographic minus signs and spaces replaced.
pub fn clean(text: &str, name: &str) -> Result<String, String> {
    let text = text.trim();
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name} is longer than {MAX_CHARS} characters. Enter one number with an optional unit."));
    }
    Ok(text
        .chars()
        .map(|c| match c {
            '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' => '-',
            c if c.is_whitespace() => ' ',
            c => c,
        })
        .collect())
}

/// The number at the start of the text, and what follows it.
fn number<'a>(text: &'a str, name: &str, notes: &mut Vec<String>) -> Result<(f64, &'a str, &'a str), String> {
    let fail = |why: String| format!("{name} \"{}\" cannot be read: {why}", shorten(text));
    let bad = |why: String| Err(fail(why));
    let (negative, body) = match text.strip_prefix('-') {
        Some(rest) => (true, rest.trim_start()),
        None => (false, text.strip_prefix('+').unwrap_or(text).trim_start()),
    };
    let end = body.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).unwrap_or(body.len());
    let (written, mut rest) = body.split_at(end);
    if !written.contains(|c: char| c.is_ascii_digit()) {
        return bad("it does not start with a number.".into());
    }
    let mut plain = decimal(written).map_err(fail)?;
    if plain != written {
        notes.push(format!("{name}: \"{written}\" was read as {plain}."));
    }
    // An exponent, but not the start of a word.
    if let Some(tail) = rest.strip_prefix(['e', 'E']) {
        let signs = usize::from(tail.starts_with(['+', '-']));
        let digits = tail[signs..].bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 {
            plain = format!("{plain}e{}", &tail[..signs + digits]);
            rest = &tail[signs + digits..];
        }
    }
    let rest = rest.trim();
    if rest.starts_with(|c: char| c.is_ascii_digit()) {
        return bad("there is a space inside the number, or there are two numbers. Write 1500, not 1 500.".into());
    }
    if rest.strip_prefix('/').is_some_and(|r| r.trim_start().starts_with(|c: char| c.is_ascii_digit())) {
        return bad("fractions are not supported. Write 0.5 instead of 1/2.".into());
    }
    let value: f64 = plain.parse().map_err(|_| format!("{name} \"{}\" is not a number.", shorten(text)))?;
    if !value.is_finite() {
        return bad("the number is too large.".into());
    }
    Ok((if negative { -value } else { value }, rest, written))
}

/// Digits with separators to a plain decimal number.
fn decimal(s: &str) -> Result<String, String> {
    let grouped = |s: &str, sep: char| {
        let mut parts = s.split(sep);
        let first = parts.next().unwrap_or("");
        (1..=3).contains(&first.len()) && !first.starts_with('0') && parts.all(|p| p.len() == 3)
    };
    let (dots, commas) = (s.matches('.').count(), s.matches(',').count());
    let unclear = || Err("the dots and commas are not clear. Use a dot for decimals and no thousands separators, as in 1500.5.".to_string());
    match (dots, commas) {
        (0 | 1, 0) => Ok(s.into()),
        (_, 0) => unclear(),
        (0, 1) => {
            let (before, after) = s.split_once(',').unwrap_or((s, ""));
            if after.is_empty() {
                return unclear();
            }
            if after.len() == 3 && grouped(s, ',') {
                return Err(format!("it could be {before}{after} or {before}.{after}. Write {before}{after} or {before}.{after}."));
            }
            Ok(format!("{}.{after}", if before.is_empty() { "0" } else { before }))
        }
        (0, _) if grouped(s, ',') => Ok(s.replace(',', "")),
        (_, _) => {
            let comma_last = s.rfind(',') > s.rfind('.');
            let (group, point) = if comma_last { ('.', ',') } else { (',', '.') };
            match s.rsplit_once(point) {
                Some((whole, part)) if !part.is_empty() && grouped(whole, group) => Ok(format!("{}.{part}", whole.replace(group, ""))),
                _ => unclear(),
            }
        }
    }
}

/// Lower case without spaces, for looking up units.
fn key(unit: &str) -> String {
    unit.chars().filter(|c| *c != ' ').flat_map(char::to_lowercase).collect()
}

fn length_unit(key: &str) -> Option<(&'static str, f64)> {
    Some(match key {
        "m" | "meter" | "meters" | "metre" | "metres" => ("m", 1.0),
        "cm" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => ("cm", 0.01),
        "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => ("mm", 0.001),
        "km" | "kilometer" | "kilometers" | "kilometre" | "kilometres" => ("km", 1000.0),
        "ft" | "foot" | "feet" | "'" | "\u{2032}" | "\u{2019}" => ("ft", FOOT),
        "in" | "inch" | "inches" | "\"" | "\u{2033}" | "\u{201d}" | "''" => ("in", 0.0254),
        "yd" | "yds" | "yard" | "yards" => ("yd", 0.9144),
        "mi" | "mile" | "miles" => ("mi", 1609.344),
        _ => return None,
    })
}

fn speed_unit(key: &str) -> Option<(&'static str, f64)> {
    Some(match key {
        "m/s" | "mps" | "m/sec" | "ms-1" | "ms^-1" | "ms⁻¹" | "meterspersecond" | "metrespersecond" => ("m/s", 1.0),
        "km/h" | "kmh" | "kph" | "km/hr" | "kmph" | "kilometersperhour" | "kilometresperhour" => ("km/h", 1.0 / 3.6),
        "mph" | "mi/h" | "mi/hr" | "milesperhour" => ("mph", 0.44704),
        "ft/s" | "fps" | "ft/sec" | "feetpersecond" => ("ft/s", FOOT),
        "kn" | "kt" | "kts" | "knot" | "knots" => ("knots", 1852.0 / 3600.0),
        "km/s" => ("km/s", 1000.0),
        "cm/s" => ("cm/s", 0.01),
        _ => return None,
    })
}

fn acceleration_unit(key: &str) -> Option<(&'static str, f64)> {
    Some(match key {
        "m/s2" | "m/s²" | "m/s^2" | "m/s/s" | "ms-2" | "ms^-2" | "ms⁻²" | "m/sec2" | "m/s**2" | "n/kg" => ("m/s²", 1.0),
        "ft/s2" | "ft/s²" | "ft/s^2" | "ft/s/s" | "ft/sec2" | "ft/s**2" => ("ft/s²", FOOT),
        "g" | "gs" => ("g", STANDARD_G),
        _ => return None,
    })
}

fn wrong_unit(name: &str, unit: &str, expected: &str) -> String {
    let k = key(unit);
    let kind = if length_unit(&k).is_some() {
        " is a unit of length"
    } else if speed_unit(&k).is_some() {
        " is a unit of speed"
    } else if acceleration_unit(&k).is_some() {
        " is a unit of acceleration"
    } else {
        " is not a known unit here"
    };
    format!("{name}: \"{}\"{kind}. Use {expected}.", shorten(unit))
}

fn quantity(n: f64, unit: (&'static str, f64), shown: &str) -> Quantity {
    let given = (unit.0 != shown).then(|| format!("{} {}", crate::sig(n), unit.0));
    Quantity { value: n * unit.1, given }
}

pub fn speed(text: &str, units: Units, notes: &mut Vec<String>) -> Result<Quantity, String> {
    const NAME: &str = "speed";
    let text = clean(text, NAME)?;
    let (n, unit, written) = number(&text, NAME, notes)?;
    let shown = if units == Units::Metric { "m/s" } else { "ft/s" };
    let k = key(unit);
    let unit = match k.as_str() {
        "" => {
            if units == Units::Imperial {
                notes.push(format!("speed: {written} was read as feet per second. For miles per hour, write {written} mph."));
            }
            (shown, units.meters())
        }
        "m/h" | "m/hr" => return Err(format!("speed: \"{unit}\" could be miles or meters per hour. Write {written} mph or {written} km/h.")),
        k => speed_unit(k).ok_or_else(|| wrong_unit(NAME, unit, "m/s, km/h, mph, ft/s or knots"))?,
    };
    if n < 0.0 {
        return Err("speed cannot be negative. Enter it as a positive number; a negative angle aims below the horizontal.".into());
    }
    let q = quantity(n, unit, shown);
    if q.value > MAX_SPEED || (q.value > 0.0 && q.value < MIN_SIZE) {
        return Err(format!("speed must be 0, or between {MIN_SIZE} and {MAX_SPEED} m/s."));
    }
    Ok(q)
}

pub fn length(text: &str, name: &str, units: Units, notes: &mut Vec<String>) -> Result<Quantity, String> {
    let text = clean(text, name)?;
    let (n, unit, written) = number(&text, name, notes)?;
    let q = if unit.is_empty() {
        Quantity { value: n * units.meters(), given: None }
    } else if unit == "M" {
        return Err(format!("{name}: \"M\" could be meters or miles. Write {written} m or {written} mi."));
    } else if let Some(q) = feet_and_inches(&text, n, unit, name, notes)? {
        q
    } else {
        let u = length_unit(&key(unit)).ok_or_else(|| wrong_unit(name, unit, "m, cm, km, ft, in, yd or mi"))?;
        if u.0 == "ft" && (written.ends_with(".10") || written.ends_with(".11")) {
            let (feet, inches) = written.split_once('.').unwrap_or((written, ""));
            notes.push(format!("{name}: {written} ft was read as a decimal number of feet, not as {feet} ft {inches} in."));
        }
        quantity(n, u, units.length())
    };
    if q.value.abs() > MAX_LENGTH || (q.value != 0.0 && q.value.abs() < MIN_SIZE) {
        return Err(format!("{name} must be 0, or between {MIN_SIZE} m and {} km.", MAX_LENGTH / 1000.0));
    }
    Ok(q)
}

/// "5 ft 6 in", 5'6" and 5'6.
fn feet_and_inches(text: &str, feet: f64, unit: &str, name: &str, notes: &mut Vec<String>) -> Result<Option<Quantity>, String> {
    let Some(at) = unit.find(|c: char| c.is_ascii_digit()) else { return Ok(None) };
    let (first, second) = unit.split_at(at);
    let first = key(first);
    if length_unit(&first).map(|u| u.0) != Some("ft") {
        return Ok(None);
    }
    let (inches, unit, _) = number(second, name, notes)?;
    let unit = key(unit);
    let marked = !first.starts_with('f');
    if !(length_unit(&unit).is_some_and(|u| u.0 == "in") || (unit.is_empty() && marked)) || feet.fract() != 0.0 || !(0.0..12.0).contains(&inches) {
        return Err(format!("{name} \"{}\" cannot be read. Write feet and inches as 5 ft 6 in, with fewer than 12 inches.", shorten(text)));
    }
    let sign = if text.starts_with('-') { -1.0 } else { 1.0 };
    let given = Some(format!("{}{} ft {} in", if sign < 0.0 { "-" } else { "" }, crate::sig(feet.abs()), crate::sig(inches)));
    Ok(Some(Quantity { value: sign * (feet.abs() * FOOT + inches * 0.0254), given }))
}

/// Degrees, from -90 to 90.
pub fn angle(text: &str, notes: &mut Vec<String>) -> Result<Quantity, String> {
    const NAME: &str = "angle";
    let text = clean(text, NAME)?;
    let q = if let Some(radians) = multiple_of_pi(&text) {
        Quantity { value: radians * 180.0, given: Some(text.clone()) }
    } else {
        let (n, unit, written) = number(&text, NAME, notes)?;
        match key(unit).as_str() {
            "" => {
                if n.fract() != 0.0 && n.abs() < 1.6 {
                    notes.push(format!("angle: {written} was read as degrees. For radians, write {written} rad."));
                }
                Quantity { value: n, given: None }
            }
            "°" | "º" | "˚" | "deg" | "degs" | "degree" | "degrees" => Quantity { value: n, given: None },
            "rad" | "rads" | "radian" | "radians" => {
                Quantity { value: n.to_degrees(), given: Some(format!("{} rad", crate::sig(n))) }
            }
            k if k.starts_with(['°', 'º', '˚', '\'', '\u{2032}']) => {
                return Err(format!("angle \"{}\" cannot be read: write minutes as decimals, for example 45.5 instead of 45°30'.", shorten(&text)));
            }
            _ => return Err(format!("angle: \"{}\" is not a known unit. Use degrees (45) or radians (0.785 rad); below the horizontal is negative (-10).", shorten(unit))),
        }
    };
    let mut q = q;
    // 1.5708 rad is meant as a right angle.
    if q.given.is_some() && (q.value.abs() - 90.0).abs() < 0.001 {
        q.value = 90f64.copysign(q.value);
    }
    if q.value.abs() > 90.0 {
        let hint = if q.value > 90.0 && q.value < 180.0 {
            format!(" {}° points backward; for the mirrored throw, use {}.", crate::sig(q.value), crate::sig(180.0 - q.value))
        } else {
            match &q.given {
                Some(given) => format!(" {given} is {}°; write degrees as a number without a unit.", crate::sig(q.value)),
                None => String::new(),
            }
        };
        return Err(format!("angle must be from -90 to 90 degrees above the horizontal.{hint}"));
    }
    Ok(q)
}

/// pi/4, 0.25 pi, -π/6 rad: the factor before pi.
fn multiple_of_pi(text: &str) -> Option<f64> {
    let mut k = key(text).replace('π', "pi").replace('*', "");
    for unit in ["radians", "radian", "rad"] {
        if let Some(rest) = k.strip_suffix(unit) {
            k = rest.to_string();
            break;
        }
    }
    let (before, after) = k.split_once("pi")?;
    let plain = |s: &str| s.bytes().all(|b| b.is_ascii_digit() || b == b'.').then(|| s.parse::<f64>().ok()).flatten();
    let (sign, before) = match before.strip_prefix('-') {
        Some(rest) => (-1.0, rest),
        None => (1.0, before),
    };
    let factor = if before.is_empty() { 1.0 } else { plain(before)? };
    let divisor = if after.is_empty() { 1.0 } else { plain(after.strip_prefix('/')?)? };
    let result = sign * factor / divisor;
    result.is_finite().then_some(result)
}

/// The value in m/s², with the name of the planet or moon if one was given.
pub fn gravity(text: &str, units: Units, notes: &mut Vec<String>) -> Result<(Quantity, Option<&'static str>), String> {
    const NAME: &str = "gravity";
    let text = clean(text, NAME)?;
    let k = key(&text);
    if k.is_empty() || k == "g" {
        return Ok((Quantity { value: STANDARD_G, given: None }, Some("Earth")));
    }
    if let Some((name, g)) = BODIES.iter().find(|(name, _)| k == name.to_lowercase() || k == format!("the{}", name.to_lowercase())) {
        return Ok((Quantity { value: *g, given: None }, Some(name)));
    }
    if !k.contains(|c: char| c.is_ascii_digit()) {
        let names: Vec<_> = BODIES.iter().map(|b| b.0.to_lowercase()).collect();
        return Err(format!("gravity \"{}\" is not known. Enter a number such as 9.81, or one of: {}.", shorten(&text), names.join(", ")));
    }
    let (n, unit, written) = number(&text, NAME, notes)?;
    let shown = if units == Units::Metric { "m/s²" } else { "ft/s²" };
    let size = n.abs();
    let earth_metric = (9.7..=9.9).contains(&size);
    let u = match key(unit).as_str() {
        "" if units == Units::Metric && (32.0..=32.3).contains(&size) => {
            return Err(format!("gravity: {written} is Earth's gravity in ft/s², but numbers without a unit are m/s² here. Write {written} ft/s2 or {written} m/s2."));
        }
        "" if units == Units::Imperial && earth_metric => {
            return Err(format!("gravity: {written} is Earth's gravity in m/s², but numbers without a unit are ft/s² with imperial units. Write {written} m/s2 or {written} ft/s2."));
        }
        "" => {
            if units == Units::Imperial {
                notes.push(format!("gravity: {written} was read as ft/s². For m/s², write {written} m/s2."));
            }
            (shown, units.meters())
        }
        "g" if earth_metric => {
            return Err(format!("gravity: {written} g is almost ten times Earth's gravity. Write {written} m/s2, or 1 g for Earth's gravity."));
        }
        k => acceleration_unit(k).ok_or_else(|| wrong_unit(NAME, unit, "m/s2, ft/s2 or g"))?,
    };
    if n < 0.0 {
        notes.push("gravity: the minus sign was dropped. Gravity always pulls down here.".into());
    }
    let q = quantity(size, u, shown);
    if q.value == 0.0 {
        return Err("gravity cannot be 0: without gravity the projectile flies in a straight line and has no range or maximum height.".into());
    }
    if !(MIN_GRAVITY..=MAX_GRAVITY).contains(&q.value) {
        return Err(format!("gravity must be between {MIN_GRAVITY} and {MAX_GRAVITY} m/s²."));
    }
    Ok((q, None))
}
