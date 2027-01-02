//! Reads the wire, the run and the conditions. What could mean two things is refused
//! with advice, or read in one way with a note.
use crate::{area_of_diameter, area_of_kcmil, gauge_diameter_mm, gauge_of_diameter, Metal, KCMIL, METRIC};
use gizza_ai_number_text::{plain, read, shorten};

/// Longest text per value.
pub const MAX_CHARS: usize = 100;

const FORMS: &str = "Write a gauge such as 12 or 4/0, a diameter such as 2.05 mm or 0.081 in, or an area such as 2.5 mm² or 250 kcmil.";

pub enum Wire {
    Gauge(i32),
    Area { mm2: f64, shown: String },
    Find,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum System {
    Dc,
    Single,
    Three,
}

impl System {
    pub fn name(self) -> &'static str {
        match self {
            System::Dc => "DC",
            System::Single => "single-phase AC",
            System::Three => "three-phase AC",
        }
    }

    /// Drop = factor × I × R × one-way length.
    pub fn factor(self) -> f64 {
        if self == System::Three { 3f64.sqrt() } else { 2.0 }
    }

    pub fn factor_text(self) -> &'static str {
        if self == System::Three { "√3" } else { "2" }
    }

    /// Conductors that carry the current, for the power.
    pub fn conductors(self) -> f64 {
        if self == System::Three { 3.0 } else { 2.0 }
    }

    /// Lengths in the resistance that is shown.
    pub fn trips(self) -> f64 {
        if self == System::Three { 1.0 } else { 2.0 }
    }

    pub fn length_used(self) -> &'static str {
        if self == System::Three { "one way, per conductor" } else { "there and back, 2 × the one-way length" }
    }
}

pub fn is_find(text: &str) -> bool {
    let t = text.trim();
    t.is_empty() || ["find", "solve", "auto", "?"].iter().any(|w| t.eq_ignore_ascii_case(w))
}

fn check(field: &str, text: &str) -> Result<(), String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("{field}: \"{}\" is longer than {MAX_CHARS} characters. Enter one value.", shorten(text, 30)));
    }
    Ok(())
}

/// Lowercase without spaces, points and ^, and with plain signs: `sq. mm`, `mm^2` and `㎟`
/// become `sqmm` and `mm2`.
fn tidy(unit: &str) -> String {
    let mut out = String::new();
    for c in unit.chars().flat_map(char::to_lowercase) {
        match c {
            '²' => out.push('2'),
            '㎟' => out.push_str("mm2"),
            '㎜' => out.push_str("mm"),
            'µ' | 'μ' => out.push('u'),
            '′' | '’' | '‘' => out.push('\''),
            '″' | '”' | '“' | '＂' => out.push('"'),
            '℃' => out.push('c'),
            '℉' => out.push('f'),
            '^' | '.' | '°' | 'º' | '\u{200b}' | '\u{feff}' => {}
            c if c.is_whitespace() => {}
            c => out.push(c),
        }
    }
    out.replace("''", "\"")
}

/// The number in front and the rest. An `e` belongs to the number if an exponent follows.
fn split(text: &str) -> (&str, &str) {
    let text = text.trim();
    let mut end = 0; // after the last digit
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        match c {
            '0'..='9' => end = i + 1,
            'e' | 'E' if end == i && end > 0 => {
                let rest = &text[i + 1..];
                if !rest.strip_prefix(['-', '+']).unwrap_or(rest).starts_with(|c: char| c.is_ascii_digit()) {
                    break;
                }
                if rest.starts_with(['-', '+']) {
                    chars.next();
                }
            }
            '.' | ',' | '\'' | '’' | '_' | '-' | '+' | '−' | '–' => {}
            c if c.is_whitespace() => {}
            _ => break,
        }
    }
    text.split_at(end)
}

/// One number with its tidy unit.
fn value(field: &str, text: &str, example: &str, notes: &mut Vec<String>) -> Result<(f64, String), String> {
    check(field, text)?;
    let shown = shorten(text.trim(), 40);
    let (number, unit) = split(text);
    let bad = || format!("{field}: \"{shown}\" could not be read. Enter one number with its unit, for example {example}.");
    if number.is_empty() {
        return Err(bad());
    }
    if unclear_comma(number) {
        return Err(format!("{field}: {}", two_readings(number)));
    }
    let n = read(number).map_err(|_| bad())?;
    let v = n.to_f64().map_err(|e| format!("{field}: {e}"))?;
    if let Some(note) = n.note {
        notes.push(format!("{field}: {note}"));
    }
    Ok((v, tidy(unit)))
}

/// `2000,000`: two thousand with decimals, or a slip for two million.
fn unclear_comma(number: &str) -> bool {
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    number.trim().trim_start_matches(['-', '+']).split_once(',').is_some_and(|(whole, rest)| whole.len() > 3 && rest.len() == 3 && digits(whole) && digits(rest))
}

fn two_readings(number: &str) -> String {
    format!("\"{number}\" can mean {} or {}. Write it without a separator for the thousands, and with a point for decimals.", number.replace(',', "."), number.replace(',', ""))
}

fn range(field: &str, v: f64, shown: &str, (min, max): (f64, f64), words: &str) -> Result<f64, String> {
    if v >= min * (1.0 - 1e-12) && v <= max * (1.0 + 1e-12) {
        return Ok(v);
    }
    Err(format!("{field}: \"{}\" is outside the limits. It must be {words}.", shorten(shown.trim(), 40)))
}

pub fn wire(text: &str, notes: &mut Vec<String>) -> Result<Wire, String> {
    check("wire", text)?;
    if is_find(text) {
        return Ok(Wire::Find);
    }
    let shown = shorten(text.trim(), 40);
    let fail = |why: &str| Err(format!("wire: \"{shown}\" {why}"));
    let lower = text.trim().to_lowercase();
    if ["swg", "bwg", "imperial", "metric gauge"].iter().any(|w| lower.contains(w)) {
        return fail("is not American Wire Gauge, and the same number means another thickness there. Enter the diameter of the bare wire instead, for example 2.64 mm.");
    }
    if lower.contains("copper") || lower.contains("alumin") {
        return fail("contains the metal. Put it in metal, and only the size in wire, for example 12.");
    }
    let mut stranded = false;
    let mut rest = lower.as_str();
    rest = rest.strip_suffix("wire").unwrap_or(rest).trim_end();
    for word in ["stranded", "solid"] {
        if let Some(r) = rest.strip_suffix(word).or_else(|| rest.strip_prefix(word)) {
            stranded = word == "stranded";
            rest = r.trim().trim_end_matches(',');
        }
    }
    if stranded {
        notes.push("Stranded wire of this size has the same metal area, but a larger overall diameter than shown, and often about 2% more resistance.".into());
    }

    // Signs of a gauge in front of or behind the number
    let mut marked = false;
    while let Some(r) = ["awg", "gauge", "size", "no.", "no", "№", "#", "ga.", "ga"].iter().find_map(|p| rest.strip_prefix(p)) {
        marked = true;
        rest = r.trim_start_matches(':');
        if rest.starts_with(['-', '−', '–']) {
            let digits = rest.trim_start_matches(['-', '−', '–']);
            if matches!(digits.trim(), "1" | "2" | "3") {
                let n: i32 = digits.trim().parse().unwrap_or(1);
                return fail(&format!("could be gauge {n} or gauge -{n}, which is {}/0. Write {n} or {}/0.", n + 1, n + 1));
            }
            rest = digits;
        }
        rest = rest.trim();
    }
    while let Some(r) = ["awg", "gauge", "ga.", "ga", "b&s"].iter().find_map(|s| rest.strip_suffix(s)) {
        marked = true;
        rest = r.trim_end().trim_end_matches('-').trim_end();
    }

    if let Some((a, b)) = rest.split_once('/') {
        return fraction(a.trim(), b.trim(), marked, &shown, notes);
    }
    let (number, unit) = split(rest);
    if number.is_empty() {
        return fail(&format!("could not be read. {FORMS}"));
    }
    let unit = tidy(unit);
    let multiple = unit.strip_prefix(['x', '×', '*', 'g', 'c']).is_some_and(|u| u.starts_with(|c: char| c.is_ascii_digit()));
    if multiple {
        return fail("looks like a cable with several conductors. Enter the size of one conductor, for example 2.5 mm².");
    }
    if unit.is_empty() {
        return gauge(number.trim(), marked, &shown, notes);
    }
    if marked {
        return fail(&format!("could not be read. {FORMS}"));
    }
    if rest.contains("Mm") {
        return fail("has a capital M, which is mega. For millimetres write mm.");
    }
    if unclear_comma(number) {
        return Err(format!("wire: {}", two_readings(number)));
    }
    let n = match read(number) {
        Ok(n) => n,
        Err(_) => return fail(&format!("could not be read. {FORMS}")),
    };
    let v = n.to_f64().map_err(|e| format!("wire: {e}"))?;
    if let Some(note) = n.note {
        notes.push(format!("wire: {note}"));
    }
    let size = measured(v, &unit, &shown, notes)?;
    if stranded && !unit.contains(['2', 'c']) && !unit.contains("sq") {
        return fail("is the overall diameter of a stranded wire, which includes the gaps. Enter its metal area, for example 2.5 mm², or its gauge.");
    }
    Ok(size)
}

/// `4/0` is a gauge, `1/4 in` a diameter, `12/2` a cable.
fn fraction(a: &str, b: &str, marked: bool, shown: &str, notes: &mut Vec<String>) -> Result<Wire, String> {
    let fail = |why: &str| Err(format!("wire: \"{shown}\" {why}"));
    let digits = |s: &str| !s.is_empty() && s.len() <= 4 && s.bytes().all(|b| b.is_ascii_digit());
    if digits(a) && b == "0" {
        return match a.parse::<i32>().unwrap_or(0) {
            n @ 1..=4 => Ok(Wire::Gauge(1 - n)),
            0 => fail("is not a gauge. Write 1/0 for gauge 0, or 2/0 for gauge 00."),
            _ => fail("is thicker than 4/0, the thickest gauge. Larger wires are sold by area: write for example 250 kcmil."),
        };
    }
    let (lower, unit) = split(b);
    let unit = tidy(unit);
    if !marked && ["in", "inch", "inches", "\""].contains(&unit.as_str()) {
        if let (true, true, Ok(x), Ok(y)) = (digits(a), digits(lower), a.parse::<f64>(), lower.parse::<f64>()) {
            if x > 0.0 && y > 0.0 {
                return measured(x / y, "in", shown, notes);
            }
        }
        return fail("could not be read as a diameter. Write for example 1/4 in or 0.25 in.");
    }
    if digits(a) && unit.is_empty() && digits(lower) {
        return fail("could be a cable (12/2 is two conductors of gauge 12), a strand count or a fraction of an inch. Write only the gauge, for example 12 or 4/0, or a diameter such as 1/4 in.");
    }
    fail(&format!("could not be read. {FORMS}"))
}

fn gauge(number: &str, marked: bool, shown: &str, notes: &mut Vec<String>) -> Result<Wire, String> {
    let fail = |why: String| Err(format!("wire: \"{shown}\" {why}"));
    if number.bytes().all(|b| b == b'0') {
        return match number.len() {
            n @ 1..=4 => Ok(Wire::Gauge(1 - n as i32)),
            _ => fail("is thicker than 0000 (4/0), the thickest gauge. Larger wires are sold by area: write for example 250 kcmil.".into()),
        };
    }
    if number.starts_with('0') && number.bytes().all(|b| b.is_ascii_digit()) {
        return fail("starts with a zero, so it could be a gauge such as 1 or one such as 1/0. Write for example 1, 1/0 or 00.".into());
    }
    let Ok(n) = read(number) else {
        return fail(format!("is not one gauge. Enter one wire at a time. {FORMS}"));
    };
    if n.plain.contains('.') {
        return fail(if marked {
            "is not a gauge: gauges are whole numbers. For a size in between, enter the diameter, for example 2.05 mm.".into()
        } else {
            format!("has no unit, and gauges are whole numbers. Write {0} mm² for an area, {0} mm for a diameter, or a gauge such as 12.", n.plain)
        });
    }
    let v = n.to_f64().unwrap_or(f64::MAX);
    if v < 0.0 {
        if v < -3.0 {
            return fail("is not a gauge. The only negative ones are -1, -2 and -3, for 2/0, 3/0 and 4/0. Write 12 for AWG 12.".into());
        }
        notes.push(format!("{} was read as the gauge {}/0, as in the formula. For gauge {} write {}.", n.plain, 1.0 - v, -v, -v));
        return Ok(Wire::Gauge(v as i32));
    }
    if v <= 40.0 {
        return Ok(Wire::Gauge(v as i32));
    }
    let other = if METRIC.contains(&v) && KCMIL.contains(&v) {
        format!("For an area write {v} mm² or {v} kcmil.")
    } else if METRIC.contains(&v) {
        format!("For the metric size write {v} mm².")
    } else if KCMIL.contains(&v) {
        format!("For the size above 4/0 write {v} kcmil.")
    } else {
        "With a unit it can be a diameter or an area, for example 0.07 in or 50 mm².".into()
    };
    fail(format!("is not a gauge from 40 (thin) to 0000 (thick). {other}"))
}

/// Thinnest wire: half a step below gauge 40, so that 40 is still the nearest.
fn thinnest_mm() -> f64 {
    (gauge_diameter_mm(40) * gauge_diameter_mm(41)).sqrt()
}

fn measured(v: f64, unit: &str, shown: &str, notes: &mut Vec<String>) -> Result<Wire, String> {
    let fail = |why: String| Err(format!("wire: \"{shown}\" {why}"));
    let (mm2, is_diameter) = match unit {
        "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => (area_of_diameter(v), true),
        "um" | "micron" | "microns" => (area_of_diameter(v / 1000.0), true),
        "in" | "inch" | "inches" | "\"" => (area_of_diameter(v * 25.4), true),
        "mil" | "mils" | "thou" => (area_of_diameter(v * 0.0254), true),
        "mm2" | "mmsq" | "mmsquared" | "sqmm" | "squaremm" | "squaremillimeters" | "squaremillimetres" | "squaremillimeter" | "squaremillimetre" => (v, false),
        "kcmil" | "kcmils" | "mcm" => (area_of_kcmil(v), false),
        "cmil" | "cmils" | "circularmil" | "circularmils" | "circmil" | "circmils" | "cma" => (area_of_kcmil(v / 1000.0), false),
        "cm" => return fail("could be centimetres or circular mils. Write for example 2.05 mm for a diameter, or 6530 cmil for an area.".into()),
        _ => return fail(format!("has a unit that is not known here. Enter one wire only. {FORMS}")),
    };
    if v <= 0.0 {
        return fail("must be more than 0. Write for example 2.05 mm.".into());
    }
    let mm = (mm2 / std::f64::consts::FRAC_PI_4).sqrt();
    if !mm.is_finite() || mm2 > area_of_kcmil(2000.0) * (1.0 + 1e-9) {
        let hint = if unit == "mm" && METRIC.contains(&v) { format!(" It was read as the diameter. For the cable size write {v} mm².") } else { String::new() };
        return fail(format!("is too thick. The limit is 2000 kcmil, which is 1013.4 mm² or 35.92 mm in diameter.{hint}"));
    }
    if mm < thinnest_mm() * (1.0 - 1e-9) {
        return fail(format!("is thinner than gauge 40 (0.0799 mm), the thinnest here. The limit is a diameter of {} mm, where 40 stops being the nearest gauge.", plain(thinnest_mm(), 3)));
    }
    debug_assert!(gauge_of_diameter(mm) < 40.51);
    if unit == "mm" && METRIC.contains(&v) {
        notes.push(format!("{v} mm was read as the diameter of the bare wire. If it is the size of a cable, which is an area, write {v} mm²."));
    } else if unit.starts_with("mil") && unit.len() <= 4 {
        notes.push("mil was read as a thousandth of an inch, for the diameter. For an area in circular mils write cmil, for millimetres write mm.".into());
    } else if is_diameter {
        notes.push("The diameter must be that of one bare, solid wire, without insulation.".into());
    }
    if !is_diameter && METRIC.contains(&v) && v == mm2 {
        notes.push("The resistance is calculated from exactly this area. IEC 60228 lets a cable of this size have more, up to about 16% for copper.".into());
    }
    let digits = gizza_ai_number_text::group(&plain(v, 7));
    let name = match unit {
        "um" | "micron" | "microns" => "µm diameter",
        "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => "mm diameter",
        "in" | "inch" | "inches" | "\"" => "in diameter",
        "mil" | "mils" | "thou" => "mil diameter",
        "kcmil" | "kcmils" | "mcm" => "kcmil",
        u if u.contains("mm") || u.contains("milli") => "mm²",
        _ => "circular mils",
    };
    Ok(Wire::Area { mm2, shown: format!("{digits} {name}") })
}

pub fn metal(text: &str) -> Result<Metal, String> {
    match tidy(text).as_str() {
        "" | "copper" | "cu" => Ok(Metal::Copper),
        "aluminium" | "aluminum" | "al" => Ok(Metal::Aluminium),
        _ => Err(format!("metal: \"{}\" is not known. Use copper or aluminium.", shorten(text.trim(), 40))),
    }
}

pub fn system(text: &str) -> Result<System, String> {
    match tidy(text).replace(['-', '_'], "").as_str() {
        "" | "dc" => Ok(System::Dc),
        "singlephase" | "1phase" | "single" | "acsinglephase" | "singlephaseac" => Ok(System::Single),
        "threephase" | "3phase" | "three" | "acthreephase" | "threephaseac" => Ok(System::Three),
        "ac" => Err("system: AC can be single-phase or three-phase, and the drop differs. Write single-phase or three-phase.".into()),
        _ => Err(format!("system: \"{}\" is not known. Use dc, single-phase or three-phase.", shorten(text.trim(), 40))),
    }
}

/// Of the metal, in °C.
pub fn temperature(text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    if text.trim().is_empty() {
        return Ok(20.0);
    }
    let (v, unit) = value("temperature", text, "20 °C or 167 °F", notes)?;
    let c = match unit.as_str() {
        "" => {
            if v == 68.0 || v >= 100.0 {
                let n = plain(v, 6);
                notes.push(format!("The temperature {n} has no unit and was read as °C. For Fahrenheit write {n} °F."));
            }
            v
        }
        "c" | "celsius" | "degc" | "degreesc" | "degreescelsius" => v,
        "f" | "fahrenheit" | "degf" | "degreesf" | "degreesfahrenheit" => (v - 32.0) / 1.8,
        "k" | "kelvin" => return Err("temperature: kelvin is not supported. Subtract 273.15 and write °C, for example 20 °C.".into()),
        _ => return Err(format!("temperature: \"{}\" could not be read. Write for example 20 °C or 167 °F.", shorten(text.trim(), 40))),
    };
    if !(-50.0 - 1e-9..=200.0 + 1e-9).contains(&c) {
        return Err(format!("temperature: \"{}\" is outside the limits of -50 to 200 °C (-58 to 392 °F).", shorten(text.trim(), 40)));
    }
    Ok(c)
}

/// One way, in metres.
pub fn length(text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let (v, unit) = value("length", text, "30 m or 100 ft", notes)?;
    let shown = shorten(text.trim(), 40);
    if text.contains("Mm") {
        return Err(format!("length: \"{shown}\" has a capital M, which is mega. For millimetres write mm, and for metres m."));
    }
    if ["round", "total", "back", "loop", "bothways", "twoway", "2way"].iter().any(|w| unit.contains(w)) {
        return Err(format!("length: \"{shown}\" seems to be the length there and back. Enter the one-way length from the source to the load, which is half of it. The way back is added here."));
    }
    let unit = unit.trim_end_matches("oneway").trim_end_matches([',', '(', '-']);
    let metres = match unit {
        "m" | "meter" | "meters" | "metre" | "metres" => 1.0,
        "ft" | "foot" | "feet" | "'" => 0.3048,
        "yd" | "yard" | "yards" => 0.9144,
        "in" | "inch" | "inches" | "\"" => 0.0254,
        "cm" => 0.01,
        "mm" => 0.001,
        "km" | "kilometer" | "kilometers" | "kilometre" | "kilometres" => 1000.0,
        "mi" | "mile" | "miles" => 1609.344,
        "" => {
            let n = plain(v, 12);
            return Err(format!("length: \"{shown}\" has no unit, and feet and metres differ by a factor of 3.3. Write {n} m or {n} ft."));
        }
        _ => return Err(format!("length: \"{shown}\" could not be read. Write one length with one unit, for example 30 m, 100 ft or 5.5 ft.")),
    };
    range("length", v * metres, text, (0.01, 1e6), "from 1 cm to 1000 km, for example 30 m or 100 ft").map(Some)
}

/// In amperes.
pub fn current(text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let (v, unit) = value("current", text, "15 A or 350 mA", notes)?;
    let shown = shorten(text.trim(), 40);
    if text.contains("MA") {
        return Err(format!("current: \"{shown}\" has a capital M, which is mega. For milliamperes write mA."));
    }
    let amps = match unit.as_str() {
        "" | "a" | "amp" | "amps" | "ampere" | "amperes" => 1.0,
        "ma" | "milliamp" | "milliamps" => 1e-3,
        "ua" => 1e-6,
        "ka" => 1e3,
        "w" | "kw" | "va" | "kva" | "hp" | "watt" | "watts" => {
            return Err(format!("current: \"{shown}\" is a power. Divide the watts by the voltage (for three-phase by 1.732 × the voltage) and enter amperes, for example 15 A."))
        }
        "ah" | "mah" => return Err(format!("current: \"{shown}\" is the charge of a battery. Enter the current in amperes, for example 15 A.")),
        _ => return Err(format!("current: \"{shown}\" could not be read. Write for example 15 A or 350 mA.")),
    };
    range("current", v * amps, text, (1e-6, 1e5), "more than 0, from 1 µA to 100 kA, for example 15 A").map(Some)
}

/// In volts.
pub fn voltage(text: &str, system: System, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let shown = shorten(text.trim(), 40);
    if text.contains('/') {
        check("voltage", text)?;
        return Err(format!("voltage: \"{shown}\" has two values. Enter the one that this load is connected to, for example 120 V or 240 V. For three-phase it is the voltage between two lines, for example 400 V."));
    }
    let (v, unit) = value("voltage", text, "12 V or 230 V", notes)?;
    if text.contains("MV") {
        return Err(format!("voltage: \"{shown}\" has a capital M, which is mega. For millivolts write mV."));
    }
    let (volts, kind) = match unit.as_str() {
        "" | "v" | "volt" | "volts" | "vrms" => (1.0, None),
        "mv" => (1e-3, None),
        "kv" => (1e3, None),
        "vdc" | "voltdc" | "voltsdc" => (1.0, Some("DC")),
        "vac" | "voltac" | "voltsac" | "v~" => (1.0, Some("AC")),
        _ => return Err(format!("voltage: \"{shown}\" could not be read. Write for example 12 V, 230 V or 400 V.")),
    };
    match kind {
        Some("AC") if system == System::Dc => {
            return Err(format!("voltage: \"{shown}\" is AC, but system is dc. Set system to single-phase or three-phase, because their drops differ."));
        }
        Some("DC") if system != System::Dc => {
            return Err(format!("voltage: \"{shown}\" is DC, but system is {}. Set system to dc, or enter the AC voltage.", system.name()));
        }
        _ => {}
    }
    let v = range("voltage", v * volts, text, (1e-3, 1e6), "more than 0, from 1 mV to 1000 kV, for example 12 V")?;
    if system == System::Three && [120.0, 127.0, 220.0, 230.0, 240.0, 277.0, 347.0].contains(&v) {
        notes.push(format!("{v} V was read as the voltage between two lines. If it is between a line and neutral, enter {} V.", plain(v * 3f64.sqrt(), 3)));
    }
    Ok(Some(v))
}

/// In percent of the supply voltage.
pub fn max_drop(text: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    if text.trim().is_empty() {
        return Ok(3.0);
    }
    let (v, unit) = value("max_drop", text, "3%", notes)?;
    let shown = shorten(text.trim(), 40);
    match unit.as_str() {
        "%" | "percent" | "pct" => {}
        "" if v > 0.0 && v < 1.0 => {
            return Err(format!("max_drop: \"{shown}\" could be {}% or {}%. Write it with a percent sign.", plain(v, 6), plain(v * 100.0, 6)));
        }
        "" => {}
        "v" | "mv" | "volt" | "volts" => {
            return Err(format!("max_drop: \"{shown}\" is in volts. Enter a percentage of the supply voltage: 0.36 V of 12 V is 3%."));
        }
        _ => return Err(format!("max_drop: \"{shown}\" could not be read. Write for example 3%.")),
    }
    range("max_drop", v, text, (0.01, 50.0), "from 0.01% to 50%, for example 3%")
}
