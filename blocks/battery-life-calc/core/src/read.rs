//! Reads the fields: a number with a unit, a percentage, a runtime.
//! Every text has only a few accepted forms. Everything else is an error with an example.
use gizza_ai_number_text as number_text;
use number_text::{plain, shorten};

pub const MAX_CHARS: usize = 100;
/// Hours in a year of 365.25 days. A month is a twelfth of it.
pub const YEAR_HOURS: f64 = 8766.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Charge,
    Energy,
    Current,
    Power,
    Voltage,
}

/// A value in Ah, Wh, A, W or V.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quantity {
    pub kind: Kind,
    pub value: f64,
    /// Written in thousandths, such as mAh.
    pub milli: bool,
}

/// One input field: its parameter name, other names that may stand in front with a
/// colon, and a correct example.
pub struct Field {
    pub name: &'static str,
    pub also: &'static [&'static str],
    pub example: &'static str,
}

pub const CAPACITY: Field = Field { name: "capacity", also: &["battery capacity", "battery"], example: "2000 mAh, 100 Ah or 37 Wh" };
pub const LOAD: Field = Field { name: "load", also: &["load current", "current", "power"], example: "50 mA, 20 µA or 60 W" };
pub const VOLTAGE: Field = Field { name: "voltage", also: &["battery voltage"], example: "3.7 V or 12 V" };
pub const USABLE: Field = Field { name: "usable", also: &["usable share"], example: "80%" };
pub const EFFICIENCY: Field = Field { name: "efficiency", also: &[], example: "85%" };
pub const SLEEP: Field = Field { name: "sleep_load", also: &["sleep load", "sleep current", "sleep"], example: "10 µA, or 0 if the device is off" };
pub const ACTIVE: Field = Field { name: "active_share", also: &["active share", "active"], example: "1%" };
pub const RUNTIME: Field = Field { name: "runtime", also: &["wanted runtime"], example: "24 h, 30 days or 8 h 30 min" };

fn hidden(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn strip_start<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let head = text.get(..word.len())?;
    head.eq_ignore_ascii_case(word).then(|| text[word.len()..].trim_matches(hidden))
}

fn unquote(text: &str) -> &str {
    for (open, close) in [('"', '"'), ('\'', '\''), ('“', '”'), ('‘', '’'), ('`', '`')] {
        if let Some(inner) = text.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
            return inner.trim_matches(hidden);
        }
    }
    text
}

/// Takes off harmless wrapping: quotes, one mark at the end, the name of the field with
/// a colon, and "about" (with a note).
pub fn tidy<'a>(text: &'a str, field: &Field, notes: &mut Vec<String>) -> Result<&'a str, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{} is longer than {MAX_CHARS} characters. Write one value, such as {}.", field.name, field.example));
    }
    let mut t = unquote(text.trim_matches(hidden));
    t = t.strip_suffix(['.', ',', '?']).unwrap_or(t).trim_matches(hidden);
    for name in std::iter::once(&field.name).chain(field.also) {
        if let Some(rest) = strip_start(t, name).and_then(|r| r.strip_prefix(':')) {
            t = unquote(rest.trim_matches(hidden));
            break;
        }
    }
    for word in ["about ", "approximately ", "approx. ", "approx ", "ca. ", "~", "≈"] {
        if let Some(rest) = strip_start(t, word) {
            notes.push(format!("{}: \"{t}\" was calculated as exactly {rest}.", field.name));
            t = rest;
            break;
        }
    }
    Ok(t)
}

/// Splits after the number: `2000 mAh` is ("2000", "mAh"). An exponent belongs to the number.
fn split_number(text: &str) -> (&str, &str) {
    let mut end = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let exponent = matches!(c, 'e' | 'E')
            && text[..i].ends_with(|d: char| d.is_ascii_digit())
            && text[i + 1..].trim_start_matches(['+', '-', '−']).starts_with(|d: char| d.is_ascii_digit());
        if !(exponent || c.is_ascii_digit() || hidden(c) || matches!(c, '.' | ',' | '\'' | '’' | '+' | '-' | '−' | '–')) {
            break;
        }
        end = i + c.len_utf8();
    }
    (text[..end].trim_matches(hidden), text[end..].trim_matches(hidden))
}

fn number(text: &str, field: &Field, notes: &mut Vec<String>) -> Result<f64, String> {
    let (name, example) = (field.name, field.example);
    let shown = shorten(text, 40);
    if text.is_empty() {
        return Err(format!("{name} has no number in front. Write for example {example}."));
    }
    if text.chars().any(char::is_whitespace) {
        return Err(format!("{name}: \"{shown}\" has a space inside the number, so it could be two values. Write one number without spaces, such as {example}."));
    }
    let n = number_text::read(text).map_err(|_| format!("{name}: \"{shown}\" is not one number. Write one value, not a range or a calculation, such as {example}."))?;
    if n.plain.starts_with('-') {
        return Err(format!("{name} cannot be negative (\"{shown}\"). Write for example {example}."));
    }
    if let Some(note) = &n.note {
        notes.push(format!("{name}: {note}"));
    } else if let Some((whole, decimals)) = text.split_once(',').filter(|(w, d)| !w.contains(['.', '\'', '’']) && !d.contains([',', '.'])) {
        // 2000,000 is not grouped like 2,000,000, and nobody writes three decimals of it.
        let digits = decimals.chars().take_while(char::is_ascii_digit).count();
        if digits > 2 && whole.chars().any(|c| matches!(c, '1'..='9')) {
            return Err(format!("{name}: the comma in \"{shown}\" is in an unusual place. Write the number without commas, with a point for decimals, such as {example}."));
        }
        notes.push(format!("{name}: \"{shown}\" was read as {}, with the comma as the decimal mark.", n.plain));
    }
    n.to_f64().map_err(|e| format!("{name}: {e}"))
}

/// The unit as (kind, factor). `Ok(None)` is an unknown unit. M is milli before A and Ah, which
/// nobody uses for mega, and refused before W, Wh and V.
fn unit(text: &str) -> Result<Option<(Kind, f64)>, String> {
    // "mA h", "A·h" and "watt-hours"
    if text.starts_with(['-', '·']) || text.ends_with(['-', '·']) {
        return Ok(None);
    }
    let joined: String = text.chars().filter(|c| !hidden(*c) && !matches!(c, '-' | '·' | '⋅')).collect();
    let lower = joined.to_lowercase().replace(['µ', 'μ'], "u");
    if joined.starts_with('M') {
        let right = match lower.as_str() {
            "mw" => Some("mW for milliwatts, or kW"),
            "mwh" => Some("mWh for milliwatt-hours, or kWh"),
            "mv" => Some("mV for millivolts, or V"),
            _ => None,
        };
        if let Some(right) = right {
            return Err(format!("\"{text}\" with a capital M means mega, a million. Write {right}."));
        }
    }
    use Kind::*;
    Ok(Some(match lower.as_str() {
        "ah" | "amphour" | "amphours" | "amperehour" | "amperehours" => (Charge, 1.0),
        "mah" | "milliamphour" | "milliamphours" | "milliamperehour" | "milliamperehours" => (Charge, 1e-3),
        "wh" | "watthour" | "watthours" => (Energy, 1.0),
        "mwh" | "milliwatthour" | "milliwatthours" => (Energy, 1e-3),
        "kwh" | "kilowatthour" | "kilowatthours" => (Energy, 1e3),
        "a" | "amp" | "amps" | "ampere" | "amperes" => (Current, 1.0),
        "ma" | "milliamp" | "milliamps" | "milliampere" | "milliamperes" => (Current, 1e-3),
        "ua" | "microamp" | "microamps" | "microampere" | "microamperes" => (Current, 1e-6),
        "w" | "watt" | "watts" => (Power, 1.0),
        "mw" | "milliwatt" | "milliwatts" => (Power, 1e-3),
        "uw" | "microwatt" | "microwatts" => (Power, 1e-6),
        "kw" | "kilowatt" | "kilowatts" => (Power, 1e3),
        "v" | "vdc" | "volt" | "volts" => (Voltage, 1.0),
        "mv" | "millivolt" | "millivolts" => (Voltage, 1e-3),
        _ => return Ok(None),
    }))
}

/// `5V 2A`, `5 V / 2 A`, `12V 100Ah`: two values, for a message that helps.
fn pair(text: &str) -> Option<[(Kind, f64, String); 2]> {
    let mut rest = text;
    let mut found = Vec::new();
    while !rest.is_empty() && found.len() < 3 {
        let (n, tail) = split_number(rest);
        let end = tail.find(|c: char| c.is_ascii_digit()).unwrap_or(tail.len());
        let (u, next) = tail.split_at(end);
        let separator = |c: char| hidden(c) || matches!(c, ',' | ';' | '/' | '×' | '⎓' | '@' | '=' | '-' | '|' | '(' | ')' | '+' | '*' | '⎯' | '—' | '–');
        let u = u.trim_matches(separator);
        let u = [" x", " at", " and"].iter().find_map(|w| u.strip_suffix(w)).unwrap_or(u).trim_matches(separator);
        let n = n.trim_matches(|c: char| hidden(c) || matches!(c, ',' | '-'));
        let value = number_text::read(n).ok().filter(|n| n.alternative.is_none() && !n.plain.starts_with('-'))?.to_f64().ok()?;
        let (kind, factor) = unit(u).ok()??;
        found.push((kind, value * factor, format!("{n} {u}")));
        rest = next;
    }
    found.try_into().ok()
}

fn what(kind: Kind) -> &'static str {
    match kind {
        Kind::Charge => "a charge (mAh or Ah)",
        Kind::Energy => "an energy (Wh)",
        Kind::Current => "a current (mA or A)",
        Kind::Power => "a power (W)",
        Kind::Voltage => "a voltage (V)",
    }
}

fn two_values(text: &str, field: &Field) -> Option<String> {
    let [a, b] = pair(text)?;
    let shown = shorten(text, 40);
    let (volts, other) = match (a.0, b.0) {
        (Kind::Voltage, _) => (&a, &b),
        (_, Kind::Voltage) => (&b, &a),
        _ => return None,
    };
    match other.0 {
        Kind::Current if field.name != VOLTAGE.name => {
            let watts = crate::show::power(volts.1 * other.1);
            Some(format!("{}: \"{shown}\" is a voltage and a current. Together they are {watts}. If the device really draws that much (on a charger it is only the maximum), write {watts}.", field.name))
        }
        Kind::Charge | Kind::Energy => Some(format!("{}: \"{shown}\" is two values. Enter {} as the capacity and {} as the voltage.", field.name, other.2, volts.2)),
        _ => None,
    }
}

/// A number with a unit of one of these kinds.
pub fn quantity(text: &str, field: &Field, kinds: &[Kind], notes: &mut Vec<String>) -> Result<Quantity, String> {
    let (name, example) = (field.name, field.example);
    let t = tidy(text, field, notes)?;
    let shown = shorten(t, 40);
    let (n, u) = split_number(t);
    if u.chars().any(|c| c.is_ascii_digit()) {
        return Err(two_values(t, field).unwrap_or_else(|| format!("{name}: \"{shown}\" is not one value. Write one number with its unit, such as {example}.")));
    }
    let value = number(n, field, notes)?;
    let (kind, factor) = if u.is_empty() {
        // A sleep load of 0 needs no unit, and a voltage is always in V.
        if kinds == [Kind::Voltage] {
            (Kind::Voltage, 1.0)
        } else if value == 0.0 {
            (kinds[0], 1.0)
        } else {
            return Err(format!("{name}: \"{shown}\" has no unit, so its size is not clear. Write for example {example}."));
        }
    } else {
        unit(u).map_err(|e| format!("{name}: {e}"))?.ok_or_else(|| format!("{name}: \"{}\" is not a unit that is known here. Write for example {example}.", shorten(u, 40)))?
    };
    if !kinds.contains(&kind) {
        let allowed = match name {
            "capacity" => "The capacity is in mAh, Ah or Wh",
            "voltage" => "The voltage is in V",
            _ => "A load is in µA, mA, A or W",
        };
        return Err(format!("{name}: \"{shown}\" is {}. {allowed}, such as {example}.", what(kind)));
    }
    if u.starts_with('M') && matches!(kind, Kind::Charge | Kind::Current) && factor == 1e-3 && !u.to_lowercase().starts_with("mil") {
        let right = if kind == Kind::Charge { "mAh (milliampere-hours)" } else { "mA (milliamperes)" };
        notes.push(format!("{name}: \"{u}\" was read as {right}."));
    }
    // Dividing by 1000 is exact where multiplying by 0.001 is not.
    let value = if factor < 1.0 { value / (1.0 / factor).round() } else { value * factor };
    Ok(Quantity { kind, value, milli: factor == 1e-3 })
}

/// A percentage from 0 to 100, where 0.85 without a percent sign needs care. `low` is for a
/// share that can really be below 1%. The others start at 1%, so there 0.85 can only be 85%.
pub fn percent(text: &str, field: &Field, low: bool, notes: &mut Vec<String>) -> Result<f64, String> {
    let (name, example) = (field.name, field.example);
    let t = tidy(text, field, notes)?;
    let shown = shorten(t, 40);
    let (n, u) = split_number(t);
    let u: String = u.chars().filter(|c| !hidden(*c)).collect::<String>().to_lowercase();
    if !matches!(u.as_str(), "" | "%" | "percent") {
        return Err(format!("{name}: \"{shown}\" is not a percentage. Write for example {example}."));
    }
    let mut value = number(n, field, notes)?;
    if u.is_empty() && value > 0.0 && value <= 1.0 {
        let (share, same) = (plain(value * 100.0, 12), plain(value, 12));
        match (low, value == 1.0) {
            // 100% of the time would be no share at all.
            (true, true) => notes.push(format!("{name}: \"{shown}\" was read as 1%.")),
            (false, false) => {
                notes.push(format!("{name}: \"{shown}\" was read as {share}%."));
                value *= 100.0;
            }
            _ => return Err(format!("{name}: \"{shown}\" could be {share}% or {same}%. Write it with a percent sign: {share}% or {same}%.")),
        }
    }
    if value > 100.0 {
        return Err(format!("{name} cannot be more than 100% (\"{shown}\"). Write for example {example}."));
    }
    Ok(value)
}

/// A runtime in hours: `24 h`, `90 min`, `30 days`, or parts from large to small, `8 h 30 min`.
pub fn runtime(text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let field = &RUNTIME;
    let t = tidy(text, field, notes)?;
    let shown = shorten(t, 40);
    let wrong = |why: &str| format!("runtime: \"{shown}\" {why}. Write for example {}.", field.example);
    if t.contains(':') {
        return Err(wrong("could be hours and minutes or minutes and seconds"));
    }
    let (mut rest, mut total, mut above, mut years) = (t, 0.0, f64::INFINITY, false);
    loop {
        let (n, tail) = split_number(rest);
        let end = tail.find(|c: char| c.is_ascii_digit()).unwrap_or(tail.len());
        let (u, next) = tail.split_at(end);
        let u = u.trim_matches(hidden).to_lowercase();
        let value = number(n, field, notes)?;
        let hours = match u.as_str() {
            "" => return Err(wrong("has a number without a unit")),
            "s" | "sec" | "second" | "seconds" => 1.0 / 3600.0,
            "min" | "mins" | "minute" | "minutes" => 1.0 / 60.0,
            "m" if above == 1.0 => 1.0 / 60.0,
            "m" => return Err(wrong("could be minutes or months")),
            "h" | "hr" | "hrs" | "hour" | "hours" => 1.0,
            "d" | "day" | "days" => 24.0,
            "week" | "weeks" => 168.0,
            "month" | "months" => YEAR_HOURS / 12.0,
            "year" | "years" => YEAR_HOURS,
            _ => return Err(wrong("is not a time that can be read")),
        };
        years |= matches!(u.as_str(), "month" | "months" | "year" | "years");
        // 1 day 24 h says the same thing twice, and 30 min 2 h is no usual order.
        if hours >= above || value * hours >= above {
            return Err(wrong("is more than one time, or its parts are not in order from large to small"));
        }
        // 60 min is exactly 1 h, which adding 1/60 sixty times is not.
        total += if hours < 1.0 { value / (1.0 / hours).round() } else { value * hours };
        if next.is_empty() {
            break;
        }
        if value.fract() != 0.0 {
            return Err(wrong("has decimals before the last part"));
        }
        (rest, above) = (next, hours);
    }
    if years {
        notes.push("runtime: a year was counted as 365.25 days and a month as a twelfth of that, 30.4375 days.".into());
    }
    Ok(total)
}
