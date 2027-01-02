//! From the text of one marking to a capacitance, with every choice named.
use crate::dec::{show, Dec};
use crate::tables::{self, Size};
use crate::{Alternative, Part, Voltage};
use gizza_ai_number_text::{read, shorten};

/// What one marking says, before the codes are worked out.
#[derive(Clone, Debug)]
pub struct Parsed {
    pub form: &'static str,
    pub pf: Dec,
    pub parts: Vec<Part>,
    pub letter: Option<char>,
    pub size: Option<Size>,
    pub voltage: Option<Voltage>,
    pub dielectric: Option<String>,
    pub alternatives: Vec<Alternative>,
    pub notes: Vec<String>,
}

/// Values in picofarads that are accepted: 0.001 pF to 10,000 F.
const LOWEST: i32 = -3;
const HIGHEST: i32 = 16;

/// Largest printed voltage that is believed, in volts. Above it a typing error is more likely.
const MOST_VOLTS: u128 = 100_000;
/// Largest printed tolerance upwards, in percent. Downwards it must stay below 100%.
const MOST_PERCENT: u128 = 250;

/// The source of a voltage that stood behind the tolerance letter without a V.
const BARE: &str = "printed without unit";

pub fn part(part: impl Into<String>, meaning: impl Into<String>) -> Part {
    Part { part: part.into(), meaning: meaning.into() }
}

/// The facts next to the capacitance: voltage, tolerance, temperature characteristic.
#[derive(Clone, Debug, Default)]
pub struct Extras {
    voltage: Option<Voltage>,
    /// Percent or picofarads, and the text it was read from.
    tolerance: Option<(Size, String)>,
    dielectric: Option<String>,
    class: Option<String>,
}

impl Extras {
    /// Later text on the same capacitor, such as the "50V" in "104, 50V".
    fn merge(&mut self, other: Extras) -> Result<(), String> {
        if self.voltage.is_some() && other.voltage.is_some() {
            return Err("There are two voltages for one capacitor. Leave one out, or separate capacitors with a semicolon: 104 50V; 223 100V.".into());
        }
        if self.tolerance.is_some() && other.tolerance.is_some() {
            return Err("There are two tolerances for one capacitor. Leave one out, or separate capacitors with a semicolon: 104K; 223J.".into());
        }
        self.voltage = self.voltage.take().or(other.voltage);
        self.tolerance = self.tolerance.take().or(other.tolerance);
        self.dielectric = self.dielectric.take().or(other.dielectric);
        self.class = self.class.take().or(other.class);
        Ok(())
    }

    fn is_empty(&self) -> bool {
        self.voltage.is_none() && self.tolerance.is_none() && self.dielectric.is_none() && self.class.is_none()
    }
}

/// `50V`, `1kV`, `250VAC`, `275V~`, `6.3 V`.
///
/// Not `1V` and `2V`: those are the codes for 35 V and 350 V. Whether the size is possible is
/// judged in `finish`, so that the error can name the voltage.
fn volts(text: &str) -> Option<Voltage> {
    let up = text.to_ascii_uppercase();
    if up == "1V" || up == "2V" {
        return None;
    }
    let (rest, current) = if let Some(r) = up.strip_suffix("VDC").or(up.strip_suffix("V=")).or(up.strip_suffix("V-")) {
        (r, Some("dc"))
    } else if let Some(r) = up.strip_suffix("VAC").or(up.strip_suffix("V~")) {
        (r, Some("ac"))
    } else {
        (up.strip_suffix('V')?, None)
    };
    let (rest, power) = rest.strip_suffix('K').map_or((rest, 0), |r| (r, 3));
    let value = Dec::parse(&rest.replace(',', "."))?.shift(power);
    let good = rest.starts_with(|c: char| c.is_ascii_digit()) && value.m > 0 && value.order() < 20;
    good.then(|| Voltage { code: None, volts: value.f64(), shown: value.grouped(), current, source: "printed".into() })
}

fn percent(text: &str) -> Option<Size> {
    let number = |t: &str| Dec::parse(&t.replace(',', ".")).filter(|d| !t.is_empty() && d.m > 0 && d.order() < 20 && d.e >= -4);
    if let Some(body) = text.strip_suffix('%') {
        let body = body.replace("%-", "-").replace("%+", "+").replace("/", "");
        if let Some(plain) = body.strip_prefix('±').or(body.strip_prefix("+-")) {
            return number(plain).map(|d| Size::Percent(d, d));
        }
        if let Some((up, down)) = body.strip_prefix('+').and_then(|b| b.split_once('-')) {
            return Some(Size::Percent(number(down)?, number(up)?));
        }
        if let Some((down, up)) = body.strip_prefix('-').and_then(|b| b.split_once('+')) {
            return Some(Size::Percent(number(down)?, number(up)?));
        }
        return number(&body).map(|d| Size::Percent(d, d));
    }
    let up = text.to_ascii_uppercase();
    let body = up.strip_suffix("PF")?;
    number(body.strip_prefix('±').or(body.strip_prefix("+/-")).or(body.strip_prefix("+-"))?).map(Size::Pico)
}

/// Typographic variants, and no space inside `± 10 %`, `50 V` and `250 V AC`.
fn tidy(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\u{3bc}' | '\u{b5}' => out.push('µ'),
            '\u{ff01}'..='\u{ff5e}' => out.push(char::from_u32(c as u32 - 0xfee0).unwrap_or(c)),
            '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' => out.push('-'),
            '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' => {}
            '"' | '“' | '”' | '‘' | '’' | '\'' | '`' => {}
            c if c.is_whitespace() => out.push(' '),
            c => out.push(c),
        }
    }
    let words: Vec<&str> = out.split_whitespace().collect();
    let mut joined: Vec<String> = Vec::new();
    for w in words {
        let up = w.to_ascii_uppercase();
        let glue = match joined.last() {
            None => false,
            Some(p) => {
                let number = p.ends_with(|c: char| c.is_ascii_digit());
                let voltage = volts(p).is_some();
                (["±", "+/-", "+-", "+", "-"].contains(&p.as_str()))
                    || (number && ["V", "KV", "VDC", "VAC", "V~", "V=", "KVDC", "KVAC", "%"].contains(&up.as_str()))
                    || (voltage && ["AC", "DC", "~", "="].contains(&up.as_str()) && !p.ends_with(['C', '~', '=', 'c']))
                    || ((p.starts_with('±') || p.starts_with("+/-")) && up == "PF")
            }
        };
        match joined.last_mut() {
            Some(last) if glue => {
                // With a space it is a number of volts, not the code 1V or 2V.
                if (last == "1" || last == "2") && up == "V" {
                    last.push_str(".0");
                }
                last.push_str(w);
            }
            _ => joined.push(w.to_string()),
        }
    }
    joined.join(" ")
}

/// Takes the voltage, tolerance and so on out of a marking. What is left is the capacitance.
pub fn split_extras(text: &str) -> Result<(String, Extras), String> {
    let text = tidy(text);
    let mut extras = Extras::default();
    let mut main: Vec<String> = Vec::new();
    let mut classes: Vec<String> = Vec::new();
    let mut words: Vec<String> = Vec::new();
    for w in text.split(' ').filter(|w| !w.is_empty()) {
        // 104/50V and 100nF-50V
        match w.rsplit_once(['/', '-', ',']) {
            Some((a, b)) if !a.is_empty() && volts(b).is_some() && volts(w).is_none() => words.extend([a.to_string(), b.to_string()]),
            _ => words.push(w.to_string()),
        }
    }
    for w in words {
        let up = w.to_ascii_uppercase();
        if let Some(v) = volts(&w) {
            extras.merge(Extras { voltage: Some(v), ..Default::default() })?;
        } else if let Some(size) = percent(&w) {
            extras.merge(Extras { tolerance: Some((size, w)), ..Default::default() })?;
        } else if tables::is_dielectric(&w) {
            extras.dielectric.get_or_insert(up);
        } else if ["X1", "X2", "Y1", "Y2", "X1Y1", "X1Y2", "X1/Y1", "X1/Y2"].contains(&up.as_str()) {
            classes.push(w);
        } else if let (false, Some((v, source))) = (main.is_empty(), tables::voltage(&w)) {
            let voltage = Voltage { code: Some(up), volts: v.f64(), shown: v.grouped(), current: Some("dc"), source: source.into() };
            extras.merge(Extras { voltage: Some(voltage), ..Default::default() })?;
        } else {
            main.push(w);
        }
    }
    // X2 on its own is the EIA code for 750 pF.
    if main.is_empty() && classes.len() == 1 {
        main.append(&mut classes);
    }
    extras.class = (!classes.is_empty()).then(|| classes.join(" ").to_ascii_uppercase());
    Ok((main.join(" "), extras))
}

/// A comma separates if a space follows or a letter comes before it. `4,7` stays one number.
fn commas(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut before = ' ';
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        let splits = c == ',' && (!before.is_ascii_digit() || chars.peek().map_or(true, |n| n.is_whitespace()));
        match out.last_mut() {
            Some(last) if !splits => last.push(c),
            _ => out.push(String::new()),
        }
        before = c;
    }
    out.into_iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect()
}

/// Splits the input into capacitors. `104, 50V` and `104⏎50V` are one capacitor.
pub fn split_list(text: &str) -> Result<Vec<(String, String, Extras)>, String> {
    let mut out: Vec<(String, String, Extras)> = Vec::new();
    for line in text.split([';', '\n', '\r']) {
        let line = line.replace(" and ", ", ").replace('\t', " ");
        for piece in commas(&line) {
            let piece = piece.as_str();
            let (main, extras) = split_extras(piece)?;
            if main.is_empty() {
                let Some((shown, _, previous)) = out.last_mut() else {
                    return Err(if extras.is_empty() {
                        empty()
                    } else {
                        format!("\"{}\" is read as a voltage, a tolerance or a temperature code, not as a capacitance. Put the capacitance first, and a space between the two: 104K 50V.", shorten(piece, 40))
                    });
                };
                previous.merge(extras)?;
                shown.push(' ');
                shown.push_str(piece);
            } else {
                out.push((piece.to_string(), main, extras));
            }
            if out.len() > crate::MAX_ITEMS {
                return Err(format!("There are more than {} capacitors. Split the list.", crate::MAX_ITEMS));
            }
        }
    }
    if out.is_empty() { Err(empty()) } else { Ok(out) }
}

pub fn empty() -> String {
    "Enter the marking of a capacitor, such as 104, 472J, 4n7 or 2A104J, or a value, such as 100 nF.".into()
}

/// One capacitor.
pub fn parse(shown: &str, main: &str, extras: Extras) -> Result<Parsed, String> {
    let shown = shorten(shown, 40);
    let mut extras = extras;
    let (main, volts) = number_behind_unit(&shown, main)?;
    if let Some(v) = &volts {
        let voltage = Voltage { code: None, volts: v.f64(), shown: v.grouped(), current: None, source: BARE.into() };
        extras.merge(Extras { voltage: Some(voltage), ..Default::default() })?;
    }
    let result = capacitance(&shown, main).and_then(|p| finish(&shown, p, extras.clone())).map(|mut p| {
        if let Some(v) = volts {
            p.notes.push(format!("{0} after the value was read as the rated voltage, {0} V.", v.grouped()));
        }
        p
    });
    result.map_err(|e| {
        // 1O4 with the letter O
        let fixed: String = main.chars().map(|c| match c { 'O' | 'o' => '0', 'I' | 'l' | 'i' => '1', c => c }).collect();
        if fixed != main && capacitance(&fixed, &fixed).is_ok() {
            format!("\"{shown}\" has a letter O, I or l where a digit belongs. Did you mean {fixed}?")
        } else {
            e
        }
    })
}

/// `100n 63`, `4n7 100` and `10 µF 25`: the value is complete, so a number after a space is not
/// more decimals. Returns the value and the voltage.
fn number_behind_unit<'a>(shown: &str, main: &'a str) -> Result<(&'a str, Option<Dec>), String> {
    let Some((value, last)) = main.rsplit_once(' ') else { return Ok((main, None)) };
    let plain = |t: &str| t.chars().all(|c| c.is_ascii_digit() || ".,".contains(c));
    if !plain(last) || !last.starts_with(|c: char| c.is_ascii_digit()) {
        return Ok((main, None));
    }
    let squeezed: String = value.chars().filter(|c| *c != ' ').collect();
    let before = squeezed.trim_start_matches(|c: char| c.is_ascii_digit() || ".,".contains(c));
    let unit = before.trim_end_matches(|c: char| c.is_ascii_digit());
    let known = matches!(unit, "p" | "n" | "u" | "µ" | "P" | "N" | "U" | "R" | "r" | "m")
        || (before == unit && matches!(unit.to_ascii_lowercase().as_str(), "pf" | "nf" | "uf" | "µf" | "mf" | "mfd" | "ufd" | "µfd"));
    // 2P 104 is the voltage code 2P with a three-digit code.
    let voltage_code = unit == "P" && last.len() == 3 && tables::voltage(&squeezed).is_some();
    if !known || voltage_code || squeezed.len() == unit.len() {
        return Ok((main, None));
    }
    let usual = usual_volts(&last.chars().collect::<Vec<_>>());
    if usual && unit == "m" {
        // letter_as_point names the two readings of 10m 63.
        return Ok((main, None));
    }
    match Dec::parse(last).filter(|_| usual) {
        Some(v) => Ok((value, Some(v))),
        None => Err(format!("\"{shown}\" has a second number, {}, after the value. Write a voltage with a V, as in {value} 50V, separate two capacitors with a semicolon, or leave out the space if the digits belong to the value, as in 4n7.", shorten(last, 20))),
    }
}

fn finish(shown: &str, mut p: Parsed, extras: Extras) -> Result<Parsed, String> {
    if p.pf.m == 0 {
        return Err(format!("\"{shown}\" would be a capacitance of zero. Check the marking; a code is for example 104."));
    }
    if p.pf.order() < LOWEST || Dec::new(1, HIGHEST).less(p.pf) || p.pf.digits() > 12 {
        return Err(outside(shown));
    }
    if let Some(v) = extras.voltage {
        if p.voltage.is_some() {
            return Err(format!("\"{shown}\" has two voltages. Leave one out: 2A104J or 104J 100V."));
        }
        let current = match v.current {
            Some("ac") => " AC",
            Some(_) => " DC",
            None => "",
        };
        if v.code.is_some() {
            p.voltage = Some(v);
            glued_voltage(&mut p);
        } else {
            p.parts.push(part(format!("{} V{current}", v.shown), "rated voltage, as printed"));
            p.voltage = Some(v);
        }
    }
    possible_voltage(shown, &p)?;
    farads_or_code(shown, &p)?;
    film_form(shown, &mut p)?;
    if let Some((size, text)) = extras.tolerance {
        if p.letter.is_some() {
            return Err(format!("\"{shown}\" has two tolerances. Leave one out: 104K or 104 ±10%."));
        }
        let text = text.replace("+/-", "±").replace("+-", "±");
        possible_tolerance(shown, size, &text, p.pf)?;
        p.parts.push(part(text, "tolerance, as printed"));
        p.letter = tables::LETTERS.into_iter().find(|l| tables::tolerance(*l, p.pf) == Some(size));
        p.size = Some(size);
    } else if let Some(letter) = p.letter {
        set_letter(shown, &mut p, letter)?;
    }
    if let Some(d) = extras.dielectric {
        p.parts.push(part(d.clone(), "temperature characteristic of the ceramic; it does not change the value"));
        p.dielectric = Some(d);
    }
    if let Some(c) = extras.class {
        p.parts.push(part(c, "safety class of an interference suppression capacitor"));
    }
    if let Some(Voltage { code: Some(code), .. }) = &p.voltage {
        match code.as_str() {
            "1A" | "2A" => p.notes.push(format!(
                "{code} is the code of Murata and others. Panasonic uses {code} in the part numbers of its ECQE film capacitors for {} V AC.",
                if code == "1A" { 125 } else { 250 }
            )),
            "1K" => p.notes.push("1K is the code for 80 V. A rating of 1 kV is printed as 1KV or 3A.".into()),
            "1V" | "2V" => p.notes.push(format!("{code} was read as the voltage code for {} V. For {} volt, write {} V with a space.", if code == "1V" { 35 } else { 350 }, &code[..1], &code[..1])),
            "3F" => p.notes.push("3F is 3,150 V at Murata, but 3,000 V at TDK. Check the datasheet.".into()),
            _ => {}
        }
    }
    Ok(p)
}

fn possible_voltage(shown: &str, p: &Parsed) -> Result<(), String> {
    match &p.voltage {
        Some(v) if v.code.is_none() && !(1.0..=MOST_VOLTS as f64).contains(&v.volts) => Err(format!(
            "\"{shown}\": {} V is not a likely rated voltage. This tool accepts 1 V to 100 kV. Check the number, as in 104K 50V.",
            shorten(&v.shown, 20)
        )),
        _ => Ok(()),
    }
}

/// A tolerance that is printed as a number. The letters come from a table and need no check.
fn possible_tolerance(shown: &str, size: Size, text: &str, pf: Dec) -> Result<(), String> {
    let text = shorten(text, 20);
    match size {
        Size::Percent(down, up) if !down.less(Dec::new(100, 0)) || Dec::new(MOST_PERCENT, 0).less(up) => Err(format!(
            "\"{shown}\": {text} is not a possible tolerance. This tool accepts less than 100% down and at most {MOST_PERCENT}% up. Check the number, as in 104 ±10% or 104 +80/-20%."
        )),
        // ±0.25 pF is a letter of the table, and also exists on a part of 0.1 pF.
        Size::Pico(d) if !d.less(pf) && !tables::LETTERS.into_iter().any(|l| tables::tolerance(l, pf) == Some(size)) => Err(format!(
            "\"{shown}\": {text} is not a possible tolerance, because it is not smaller than the capacitance of {}. Check the number, as in 4.7 pF ±0.25 pF.",
            show(pf)
        )),
        _ => Ok(()),
    }
}

/// `105F 2.7V`: supercapacitor cells have 2.3 to 3 V, and no other capacitor with an F is rated so low.
fn farads_or_code(shown: &str, p: &Parsed) -> Result<(), String> {
    let low = p.voltage.as_ref().is_some_and(|v| v.code.is_none() && v.volts <= 3.0);
    match p.alternatives.iter().find(|a| a.reading.contains("supercapacitor")) {
        Some(a) if low => Err(farads_too(shown, a.capacitance.trim_end_matches(" F"), &show(p.pf))),
        _ => Ok(()),
    }
}

fn farads_too(shown: &str, number: &str, code: &str) -> String {
    format!("\"{shown}\" has two readings: {number} F (farads), as on a supercapacitor, or {code} with the tolerance F. Write {number} farad, or {code} F.")
}

/// A number, a tolerance letter and a voltage, as in `1J63`: film capacitors print it with the
/// number in µF (stompboxlayout.com, "What does .1K63 or 1K63 mean": 1 µF ±10% 63 V).
///
/// One digit is read that way, because below 10 pF a tolerance is in picofarads (B, C, D) and not J, K
/// or M. Two digits are usual in pF as well, so without a V behind the voltage they are refused.
fn film_form(shown: &str, p: &mut Parsed) -> Result<(), String> {
    let (Some(l), Some(v), "plain_picofarads") = (p.letter, &p.voltage, p.form) else { return Ok(()) };
    if v.code.is_some() || "BCDW".contains(l) {
        return Ok(());
    }
    let number = p.pf.plain();
    if p.pf.order() == 0 && "JKM".contains(l) {
        p.alternatives = vec![alternative("the number in picofarads, as on a small ceramic capacitor", p.pf)];
        p.form = "plain_microfarads";
        p.pf = p.pf.shift(6);
        p.parts[0] = part(number.clone(), format!("a number before a tolerance letter and a voltage is in microfarads: {number} µF"));
        p.notes.push("A number, a tolerance letter and a voltage is the way film capacitors are marked, so the number was read as µF.".into());
    } else if v.source == BARE {
        return Err(format!(
            "\"{shown}\" has two readings: {number} µF, as film capacitors are marked, or {number} pF, both with the tolerance {l} and {} V. Write {number} µF {l} {}V or {number} pF {l} {}V.",
            v.shown, v.volts, v.volts
        ));
    }
    Ok(())
}

fn set_letter(shown: &str, p: &mut Parsed, letter: char) -> Result<(), String> {
    let Some(size) = tables::tolerance(letter, p.pf) else {
        return Err(if letter == 'W' {
            format!("\"{shown}\": W is a tolerance of ±0.05 pF, used only below 10 pF. Check the letter; common ones are J, K and M.")
        } else {
            format!("\"{shown}\": {letter} is not a tolerance letter that this tool knows. It reads B, C, D, F, G, H, J, K, M, N, Q, S, T, W and Z, as in 104K.")
        });
    };
    let extra = if letter == 'K' { " (not kilo)" } else if letter == 'M' { " (not mega)" } else { "" };
    p.parts.push(part(letter.to_string(), format!("tolerance {}{extra}", size_text(size))));
    p.size = Some(size);
    let small = p.pf.order() < 1;
    match letter {
        'F' | 'G' if small => {
            let n = if letter == 'F' { 1 } else { 2 };
            p.notes.push(format!("Below 10 pF, IEC 60062 uses {letter} for ±{n} pF. Some makers, such as Vishay, use it for ±{n}% there. Check the datasheet."));
        }
        'B' | 'C' | 'D' if !small => {
            let (pc, pico) = match letter { 'B' => ("0.1", "0.1"), 'C' => ("0.25", "0.25"), _ => ("0.5", "0.5") };
            p.notes.push(format!("From 10 pF up, IEC 60062 uses {letter} for ±{pc}%. Some makers, such as KEMET, list {letter} only as ±{pico} pF. Check the datasheet."));
        }
        'F' if p.pf == Dec::new(10, 0) => p.notes.push("At exactly 10 pF, some makers, such as TDK, use F for ±1 pF instead of ±1%.".into()),
        'H' => p.notes.push("H is ±3% in IEC 60062, but TDK Electronics (EPCOS) uses it for ±2.5%.".into()),
        _ => {}
    }
    Ok(())
}

pub fn size_text(size: Size) -> String {
    match size {
        Size::Percent(a, b) if a == b => format!("±{}%", a.plain()),
        Size::Percent(a, b) => format!("-{}% to +{}%", a.plain(), b.plain()),
        Size::Pico(a) => format!("±{} pF", a.plain()),
    }
}

fn new(form: &'static str, pf: Dec) -> Parsed {
    Parsed { form, pf, parts: vec![], letter: None, size: None, voltage: None, dielectric: None, alternatives: vec![], notes: vec![] }
}

pub fn alternative(reading: impl Into<String>, pf: Dec) -> Alternative {
    Alternative { reading: reading.into(), capacitance: show(pf), pf: pf.f64() }
}

fn ascii_digits(c: &[char]) -> bool {
    c.iter().all(char::is_ascii_digit)
}

fn text(c: &[char]) -> String {
    c.iter().collect()
}

/// A number that is printed as a voltage without a V.
fn usual_volts(c: &[char]) -> bool {
    text(c).parse::<u32>().is_ok_and(|v| tables::USUAL_VOLTS.contains(&v))
}

/// Tolerance letter and anything glued to it: `K`, `K250`, `K1KV`, `J2A`.
fn tail(shown: &str, p: &mut Parsed, rest: &[char]) -> Result<(), String> {
    let Some((first, more)) = rest.split_first() else { return Ok(()) };
    if !first.is_ascii_alphabetic() || (volts(&text(rest)).is_some()) {
        return Err(unclear(shown));
    }
    if *first == 'V' || *first == 'v' {
        return Err(format!("\"{shown}\": put a space before the voltage, as in 104 50V, so that the numbers do not run together."));
    }
    let letter = first.to_ascii_uppercase();
    if letter == 'P' {
        return Err(format!("\"{shown}\" has two readings: P can be picofarads or the tolerance \"guaranteed minimum value\". Write 100 pF for picofarads, or leave the P out for the code."));
    }
    if letter == 'A' {
        return Err(format!("\"{shown}\": A is a tolerance that is agreed in other documents, so the letter has no fixed meaning. Leave it out to read the value."));
    }
    if !tables::LETTERS.contains(&letter) {
        return Err(unclear(shown));
    }
    p.letter = Some(letter);
    if more.is_empty() {
        return Ok(());
    }
    let more = text(more);
    let more = more.trim();
    if let Some(v) = volts(more) {
        p.voltage = Some(v);
    } else if let Some((v, source)) = tables::voltage(more) {
        p.voltage = Some(Voltage { code: Some(more.to_ascii_uppercase()), volts: v.f64(), shown: v.grouped(), current: Some("dc"), source: source.into() });
    } else if more.parse::<u32>().is_ok_and(|v| tables::USUAL_VOLTS.contains(&v)) {
        let v = Dec::parse(more).unwrap_or(Dec::new(0, 0));
        p.voltage = Some(Voltage { code: None, volts: v.f64(), shown: v.grouped(), current: None, source: BARE.into() });
        p.notes.push(format!("{more} after the tolerance letter was read as the rated voltage, {more} V."));
    } else if more.parse::<u32>().is_ok() {
        return Err(format!("\"{shown}\": {first} was read as the tolerance letter, and {} behind it is not a usual voltage. Write a voltage with a V, as in 104K 50V, or separate two capacitors with a semicolon: 104K; 223J.", shorten(more, 20)));
    } else {
        return Err(unclear(shown));
    }
    Ok(())
}

/// Says in the list of parts where a glued voltage came from. The tolerance comes later.
fn glued_voltage(p: &mut Parsed) {
    if let Some(v) = &p.voltage {
        let what = match &v.code {
            Some(c) => part(c.clone(), format!("rated voltage {} V DC ({})", v.shown, v.source)),
            None => part(v.shown.clone(), format!("rated voltage {} V", v.shown)),
        };
        p.parts.push(what);
    }
}

fn outside(shown: &str) -> String {
    format!("\"{shown}\" is outside what this tool reads: 0.001 pF to 10,000 F, with at most 12 digits.")
}

fn unclear(shown: &str) -> String {
    format!("\"{shown}\" is not a capacitor marking that this tool reads. Type only the code, such as 104, 104K, 4R7, 4n7, 2A104J or A5, or a value with a unit, such as 100 nF. Leave out logos, series names and dates.")
}

fn capacitance(shown: &str, main: &str) -> Result<Parsed, String> {
    if main.starts_with('-') {
        return Err(format!("\"{shown}\": a capacitance cannot be negative. Write for example 104 or 100 nF."));
    }
    if main.contains('Ω') || main.to_ascii_lowercase().contains("ohm") {
        return Err(format!("\"{shown}\" is a resistance. This tool reads capacitors, such as 104 or 100 nF."));
    }
    let squeezed: Vec<char> = main.chars().filter(|c| *c != ' ').collect();
    if let Some(p) = two_characters(shown, &squeezed)? {
        return Ok(p);
    }
    if let Some(p) = with_voltage_code(shown, main, &squeezed)? {
        return Ok(p);
    }
    body(shown, main, false)
}

/// EIA-198: a letter and a digit, such as A5. Also behind the K of KEMET or the V of Vishay.
fn two_characters(shown: &str, c: &[char]) -> Result<Option<Parsed>, String> {
    let (maker, letter, digit) = match c {
        [l, d] if l.is_alphabetic() && d.is_ascii_digit() => (None, *l, *d),
        [m @ ('K' | 'V'), l, d] if l.is_ascii_alphabetic() && d.is_ascii_digit() && !"npurR".contains(*l) => (Some(*m), *l, *d),
        _ => return Ok(None),
    };
    let power = digit as i32 - '0' as i32;
    let factor = if power == 9 { -1 } else { power };
    let of = |l: char| tables::eia(l).map(|v| Dec::new(u128::from(v), factor - 1));
    let tenth = Dec::new(u128::from(digit as u8 - b'0'), -1);
    let unit = match letter.to_ascii_lowercase() { 'p' => Some((0, "pF")), 'n' => Some((3, "nF")), 'u' => Some((6, "µF")), _ => None };
    if letter == 'p' || letter == 'n' || letter == 'u' || letter == 'µ' {
        return Ok(None);
    }
    if maker.is_none() && (letter == 'R' || letter == 'r') {
        let eia = of('R').map(show).unwrap_or_default();
        return Err(format!("\"{shown}\" has two readings: {} with R as the decimal point, or {eia} as the two-character SMD code (EIA-198). Write R{digit}0 or {eia}.", show(tenth)));
    }
    if maker.is_none() && letter == 'm' {
        let eia = of('m').map(show).unwrap_or_default();
        return Err(format!("\"{shown}\" has two readings: 0.{digit} mF, or {eia} as the two-character SMD code (EIA-198). Write the value with a unit, such as {eia}."));
    }
    let other = if letter.is_ascii_lowercase() { letter.to_ascii_uppercase() } else { letter.to_ascii_lowercase() };
    let Some(pf) = of(letter) else {
        return Err(match of(other) {
            Some(v) => format!("\"{shown}\": {letter} is not in the two-character SMD code (EIA-198), in which capital and small letters differ. {other}{digit} is {}.", show(v)),
            None => unclear(shown),
        });
    };
    let mut p = new("eia_198", pf);
    match maker {
        Some('K') => p.parts.push(part("K", "logo of KEMET")),
        Some(_) => p.parts.push(part("V", "logo of Vishay Vitramon")),
        None => {}
    }
    let value = tables::eia(letter).map_or(String::new(), |v| Dec::new(u128::from(v), -1).plain());
    p.parts.push(part(letter.to_string(), format!("{value} in the two-character code EIA-198")));
    p.parts.push(part(digit.to_string(), format!("{}: {value} × {} = {} pF", times(factor), Dec::new(1, factor).grouped(), pf.grouped())));
    if let Some(v) = of(other) {
        p.alternatives.push(alternative(format!("{other}{digit} in the same code: capital and small letters differ"), v));
    }
    if let (Some((power, unit)), None) = (unit, maker) {
        p.alternatives.push(alternative(format!("{letter} as the unit and decimal point, as on older parts: 0.{digit} {unit}"), tenth.shift(power)));
    }
    if digit == '8' {
        p.notes.push("The digit 8 is in KEMET's table of this code (KA8 is 100 µF), but not in Vishay's, which stops at 7.".into());
    }
    if maker.is_none() && ["X1", "X2", "Y1", "Y2"].contains(&format!("{letter}{digit}").as_str()) {
        p.notes.push(format!("{letter}{digit} can also be the safety class of a mains filter capacitor. Then it says nothing about the capacitance."));
    }
    Ok(Some(p))
}

fn times(power: i32) -> String {
    match power {
        0 => "multiplier 1, so no zeros".into(),
        1 => "multiplier 10 (one zero)".into(),
        p if p > 1 => format!("multiplier {} ({p} zeros)", Dec::new(1, p).grouped()),
        p => format!("multiplier {} (special case)", Dec::new(1, p).plain()),
    }
}

/// `2A104J`: a digit from 0 to 3 and a letter, then a complete code.
fn with_voltage_code(shown: &str, main: &str, c: &[char]) -> Result<Option<Parsed>, String> {
    let [d @ '0'..='9', l, rest @ ..] = c else { return Ok(None) };
    if !l.is_ascii_alphabetic() || "RrnpuNU".contains(*l) {
        return Ok(None);
    }
    let code = format!("{d}{}", l.to_ascii_uppercase());
    let known = tables::voltage(&code);
    let digits = rest.iter().take_while(|c| c.is_ascii_digit()).count();
    let marks = |c: &char| "RrnpuµNPU".contains(*c);
    if *d > '3' && *l != 'm' {
        return not_a_voltage_code(shown, &code, *l, rest, digits);
    }
    let complete = digits == 3
        || (digits < 3 && rest.len() >= 3 && rest.get(digits).is_some_and(marks) && (digits == 2 || rest.get(digits + 1).is_some_and(char::is_ascii_digit)));
    if !complete || (*l == 'p') {
        if rest.is_empty() {
            if let Some((v, _)) = known {
                let letter = l.to_ascii_uppercase();
                let other = if "JKM".contains(letter) { format!(" If {d} is the capacitance and {letter} the tolerance, write {d} µF {letter} or {d} pF {letter}.") } else if tables::LETTERS.contains(&letter) { format!(" If it is {d} pF with the tolerance {letter}, write {d} pF {letter}.") } else { String::new() };
                return Err(format!("\"{shown}\" alone is the code for a rated voltage of {} V. Add the capacitance, as in {code}104J.{other}", v.grouped()));
            }
        }
        return Ok(None);
    }
    // 1E10pF and 1e-7 F are numbers with an exponent, but 1E104F is a code.
    let spaced = main.rsplit_once(' ').is_some_and(|(_, unit)| !unit.starts_with(|c: char| c.is_ascii_digit()));
    if (*l == 'e' || (*l == 'E' && (digits < 3 || spaced))) && rest.last().is_some_and(|c| "Ff".contains(*c)) {
        return Ok(None);
    }
    if *l == 'm' && usual_volts(rest) {
        // 1m100: letter_as_point names the two readings.
        return Ok(None);
    }
    if *l == 'm' {
        let code: String = rest.iter().collect();
        return Err(format!("\"{shown}\" is not clear: a small m is millifarads, and {d}M is not a voltage code that this tool knows. Write only {code} for the capacitance code, or a value with its unit, such as {d} mF."));
    }
    // 1K100 on a film capacitor is 1 µF, ±10%, 100 V. As codes it would be 80 V and 10 pF.
    let letter = l.to_ascii_uppercase();
    let film = *d != '0' && usual_volts(rest) && ("JKM".contains(letter) || (known.is_none() && "FG".contains(letter)));
    if film && rest.ends_with(&['0']) && "JKM".contains(letter) {
        let mut p = whole_number(shown, &[*d], &c[1..], false)?;
        film_form(shown, &mut p)?;
        let volts = known.map_or("not in the tables".to_string(), |(v, _)| format!("{} V", v.grouped()));
        let pf = body(shown, &text(rest), true)?.pf;
        p.alternatives.insert(0, alternative(format!("{code} as a voltage code ({volts}) and {} as the three-digit code", text(rest)), pf));
        return Ok(Some(p));
    }
    let mut p = body(shown, &text(rest), true)?;
    if p.voltage.is_some() {
        return Err(format!("\"{shown}\" has two voltages. Leave one out: 2A104J or 104J 100V."));
    }
    match known {
        Some((v, source)) => {
            p.parts.insert(0, part(code.clone(), format!("rated voltage {} V DC ({source})", v.grouped())));
            p.voltage = Some(Voltage { code: Some(code.clone()), volts: v.f64(), shown: v.grouped(), current: Some("dc"), source: source.into() });
        }
        None => {
            p.parts.insert(0, part(code.clone(), "looks like a voltage code, but is not in the tables of this tool"));
            p.notes.push(format!("The voltage code {code} is not in the Murata and Nichicon tables that this tool uses. Look it up in the maker's datasheet."));
        }
    }
    if film {
        p.alternatives.push(alternative(format!("{d} µF with the tolerance {letter} and {} V, as on some film capacitors", text(rest)), Dec::new(u128::from(*d as u8 - b'0'), 6)));
    }
    // The notes about µF belong to codes that stand alone.
    p.alternatives.retain(|a| !a.reading.contains("electrolytic"));
    Ok(Some(p))
}

/// `9Z104`: looks like `2A104`, but voltage codes start with 0 to 3.
fn not_a_voltage_code(shown: &str, code: &str, l: char, rest: &[char], digits: usize) -> Result<Option<Parsed>, String> {
    let end = rest.get(digits).map_or(true, |c| tables::LETTERS.contains(&c.to_ascii_uppercase()));
    // 4K100 is 4 µF and 100 V. 5e100 F is a number.
    let volts = rest.len() == digits && usual_volts(rest) && tables::LETTERS.contains(&l.to_ascii_uppercase());
    if digits != 3 || !end || volts || l == 'e' || l == 'P' {
        return Ok(None);
    }
    let main = text(rest);
    Err(format!("\"{shown}\" starts with {code}, which is not a voltage code: those start with 0, 1, 2 or 3, as in 2A104J. Check the first character, or write only {main} to read the capacitance."))
}

/// The unit at the start of the text: power of ten in pF, its name, and how many characters.
fn unit(c: &[char]) -> Result<Option<(i32, &'static str, usize)>, String> {
    let all = text(c);
    let low = all.to_lowercase();
    for (word, power, name) in [
        ("picofarads", 0, "pF"), ("picofarad", 0, "pF"), ("nanofarads", 3, "nF"), ("nanofarad", 3, "nF"), ("microfarads", 6, "µF"),
        ("microfarad", 6, "µF"), ("millifarads", 9, "mF"), ("millifarad", 9, "mF"), ("farads", 12, "F"), ("farad", 12, "F"),
        ("mmfd", 0, "pF"), ("mmf", 0, "pF"), ("µµf", 0, "pF"), ("uuf", 0, "pF"), ("mfd", 6, "µF"), ("ufd", 6, "µF"), ("µfd", 6, "µF"),
        ("pfd", 0, "pF"), ("pf", 0, "pF"), ("nf", 3, "nF"), ("uf", 6, "µF"), ("µf", 6, "µF"),
    ] {
        if low.starts_with(word) {
            return Ok(Some((power, name, word.chars().count())));
        }
    }
    if all.starts_with("MF") {
        return Ok(Some((6, "MF", 2)));
    }
    if all.starts_with("mF") {
        return Ok(Some((9, "mF", 2)));
    }
    if low.starts_with("mf") {
        return Err("mf can mean microfarads (on old parts) or millifarads. Write µF or uF for microfarads, and mF for millifarads.".into());
    }
    Ok(match c.first() {
        Some('n') => Some((3, "nF", 1)),
        Some('p') => Some((0, "pF", 1)),
        Some('u' | 'µ' | 'U') => Some((6, "µF", 1)),
        _ => None,
    })
}

/// Everything except the two-character code and the voltage code in front. `coded` says that there
/// was such a voltage code, so that an F behind the digits can only be the tolerance.
fn body(shown: &str, main: &str, coded: bool) -> Result<Parsed, String> {
    let c: Vec<char> = main.chars().collect();
    let end = c.iter().position(|c| !(c.is_ascii_digit() || ".,' ".contains(*c))).unwrap_or(c.len());
    // 1e-7 F
    let mut stop = end;
    if end > 0 && matches!(c.get(end), Some('e' | 'E')) {
        let sign = usize::from(matches!(c.get(end + 1), Some('-' | '+')));
        let size = c[end + 1 + sign..].iter().take_while(|c| c.is_ascii_digit()).count();
        if size > 0 {
            stop = end + 1 + sign + size;
        }
    }
    let gap = c[..stop].last() == Some(&' ') || c.get(stop) == Some(&' ');
    let number = text(&c[..stop]);
    let number = number.trim();
    let rest: Vec<char> = c[stop..].iter().copied().filter(|c| *c != ' ').collect();
    let digits: Vec<char> = number.chars().collect();
    let whole = ascii_digits(&digits);

    // 4R7, 4n7, n47
    if whole && digits.len() <= 4 {
        if let Some((mark, after)) = rest.split_first() {
            let n = after.iter().take_while(|c| c.is_ascii_digit()).count();
            if n > 0 && (mark.is_alphabetic()) {
                if let Some(p) = letter_as_point(shown, &digits, *mark, &after[..n], &after[n..])? {
                    return Ok(p);
                }
            }
        }
        if !digits.is_empty() && rest.len() == 1 && matches!(rest[0], 'R' | 'r') {
            return Err(format!("\"{shown}\" looks like a resistor marking. On a capacitor, R is a decimal point in picofarads, as in 4R7. Write {number} pF if you mean picofarads."));
        }
    }
    if number.is_empty() {
        return Err(unclear(shown));
    }

    // A number with a unit
    let spaced_farad = matches!(rest.first(), Some('F' | 'f')) && (gap || !whole);
    let found = if spaced_farad && rest.get(1).map_or(true, |c| !c.is_ascii_alphabetic() || "JKMZ".contains(*c)) { Some((12, "F", 1)) } else { unit(&rest).map_err(|e| format!("\"{shown}\": {e}"))? };
    if let Some(found) = found {
        return with_unit(shown, number, &rest, found, gap);
    }
    if rest.first() == Some(&'N') || rest.first() == Some(&'P') {
        // Old parts have capital letters. N is also ±30%, P also "guaranteed minimum value".
        let (power, name, other) = if rest[0] == 'N' { (3, "nF", "the tolerance ±30%") } else { (0, "pF", "the tolerance \"guaranteed minimum value\"") };
        let code = whole && digits.len() == 3;
        if code && digits[2] != '0' {
            return Err(format!("\"{shown}\" has two readings: {number} {name}, or the code {number} with {other}. Write {number} {name}, or only {number} for the code."));
        }
        let mut p = with_unit(shown, number, &rest, (power, name, 1), gap)?;
        if code && digits[0] != '0' {
            p.alternatives.push(alternative(format!("the code {number} with {}: {other}", rest[0]), Dec::parse(&number[..2]).unwrap_or(p.pf)));
        }
        return Ok(p);
    }
    if stop != end {
        return Err(format!("\"{shown}\" has no unit. Write for example 1e5 pF or 1e-7 F. For a voltage code with a capacitance write all three digits, as in 1E104."));
    }
    if number.contains([' ', '\'']) {
        return Err(format!("\"{shown}\" has more than one number. Separate capacitors with a semicolon (104; 223), write a voltage with a V (104 50V), or add a unit to one value (100 000 pF)."));
    }
    if whole { whole_number(shown, &digits, &rest, coded) } else { decimal(shown, number, &rest) }
}

fn letter_as_point(shown: &str, before: &[char], mark: char, after: &[char], rest: &[char]) -> Result<Option<Parsed>, String> {
    let (power, name) = match mark {
        'R' | 'r' => (0, "pF"),
        'p' | 'P' => (0, "pF"),
        'n' | 'N' => (3, "nF"),
        'u' | 'U' | 'µ' => (6, "µF"),
        'm' => (9, "mF"),
        'K' | 'k' | 'M' if before.len() < 3 && !usual_volts(after) && volts(&(text(after) + &text(rest))).is_none() => {
            return Err(format!("\"{shown}\" looks like a resistor marking, with {mark} as the decimal point. On a capacitor the letter is p, n, u or R, as in 4n7 or 4R7, and K or M after a code is a tolerance, as in 104K."));
        }
        _ => return Ok(None),
    };
    if before.is_empty() && !"RrnpuµNPU".contains(mark) {
        return Err(unclear(shown));
    }
    if mark == 'm' && usual_volts(after) {
        let (b, a) = (text(before), text(after));
        return Err(format!("\"{shown}\" has two readings: {b}.{a} mF with m as the decimal point, or {b} with the tolerance M and {a} V. Write {b}.{a} mF, or {b}M {a}V."));
    }
    if after.len() > 3 || matches!(rest.first(), Some('V' | 'v')) || (matches!(rest.first(), Some('k' | 'K')) && matches!(rest.get(1), Some('V' | 'v'))) {
        return Err(format!("\"{shown}\": put a space before the voltage, as in 4n7 50V, so that the numbers do not run together."));
    }
    let number = format!("{}.{}", if before.is_empty() { "0".into() } else { text(before) }, text(after));
    let value = Dec::parse(&number).ok_or_else(|| unclear(shown))?;
    let form = if power == 0 && matches!(mark, 'R' | 'r') { "decimal_r" } else { "letter_multiplier" };
    let mut p = new(form, value.shift(power));
    let code = format!("{}{mark}{}", text(before), text(after));
    let what = if form == "decimal_r" { "R is the decimal point, and the unit is pF" } else { "the letter is the unit and the decimal point" };
    p.parts.push(part(code, format!("{what}: {} {name}", value.grouped())));
    // Picofarad tolerances belong to ceramics. J, K and M are also on electrolytic and film parts.
    if form == "decimal_r" && rest.first().map_or(true, |l| "JKMjkm".contains(*l)) {
        p.alternatives.push(alternative("the microfarad code of electrolytic capacitors (Nichicon), in which R is the point in µF", value.shift(6)));
    }
    if rest.is_empty() && "npuµNPU".contains(mark) && !before.is_empty() && after.len() > 1 && usual_volts(after) {
        let (b, a) = (text(before), text(after));
        if let Some(v) = Dec::parse(&b) {
            p.alternatives.push(alternative(format!("{b} {name} with a rated voltage of {a} V, if there is a space in {b}{mark} {a}"), v.shift(power)));
            p.notes.push(format!("Digits directly after the letter are decimals. If {a} is the voltage, write {b}{mark} {a}V."));
        }
    }
    if "NPU".contains(mark) {
        p.notes.push(format!("IEC 60062 now uses a small letter here. The capital {mark} was read as {name}, as on older parts."));
    }
    if mark == 'm' {
        p.notes.push("The small m was read as millifarads (1 mF = 1,000 µF).".into());
    }
    if mark == 'n' && before.is_empty() && after.len() == 1 {
        let digit = i32::from(after[0] as u8 - b'0');
        p.alternatives.push(alternative(format!("n{digit} in the two-character SMD code (EIA-198)"), Dec::new(70, if digit == 9 { -2 } else { digit - 1 })));
    }
    if let (Some('F' | 'f'), Some(size)) = (rest.first(), tables::tolerance('F', p.pf)) {
        p.notes.push(format!("The F at the end was read as the tolerance {}, not as farad.", size_text(size)));
    }
    tail(shown, &mut p, rest)?;
    glued_voltage(&mut p);
    Ok(Some(p))
}

/// `2000,000`: two thousand with decimals, or a slip for two million.
fn unclear_comma(number: &str) -> bool {
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    number.trim().trim_start_matches(['-', '+']).split_once(',').is_some_and(|(whole, rest)| whole.len() > 3 && rest.len() == 3 && digits(whole) && digits(rest))
}

fn with_unit(shown: &str, number: &str, rest: &[char], (power, name, length): (i32, &'static str, usize), gap: bool) -> Result<Parsed, String> {
    if unclear_comma(number) {
        return Err(format!("\"{shown}\" can mean {} or {} {name}. Write it without a separator for the thousands, and with a point for decimals.", number.replace(',', "."), number.replace(',', "")));
    }
    let n = read(number).map_err(|e| if e.contains("exponent") { outside(shown) } else { format!("\"{shown}\": {e}") })?;
    let dec = |t: &str| Dec::parse(t).filter(|d| d.order().abs() < 40).ok_or_else(|| outside(shown));
    let value = dec(&n.plain)?;
    let pf = value.shift(power);
    let marked = length == 1 && !gap && number.bytes().all(|b| b.is_ascii_digit()) && "npuµNPU".contains(rest[0]);
    let mut p = new(if marked { "letter_multiplier" } else { "value" }, pf);
    let unit = text(&rest[..length]);
    let shown_name = if name == "MF" { "µF" } else { name };
    p.parts.push(if marked {
        part(format!("{number}{unit}"), format!("the letter is the unit: {} {shown_name}", value.grouped()))
    } else {
        part(format!("{number} {unit}"), "a value with its unit")
    });
    if let (Some(a), Some(note)) = (&n.alternative, &n.note) {
        p.alternatives.push(alternative(format!("{a} {shown_name}, with the other meaning of the separator"), dec(a)?.shift(power)));
        p.notes.push(note.clone());
    }
    match name {
        "MF" => {
            p.notes.push("MF was read as microfarads, as on older American parts. Millifarads are written mF.".into());
            p.alternatives.push(alternative("MF as millifarads", value.shift(9)));
        }
        "mF" => p.alternatives.push(alternative("microfarads, if the part is old and its maker wrote mF for µF", value.shift(6))),
        "F" if !gap && length == 1 => {
            p.notes.push("F was read as farads, as on supercapacitors.".into());
            let size = tables::tolerance('F', value.shift(6)).map(size_text).unwrap_or_default();
            p.alternatives.push(alternative(format!("µF with the tolerance F ({size})"), value.shift(6)));
        }
        _ => {}
    }
    // 104 pF is no standard value, but 104 is a common code.
    let d: Vec<char> = number.chars().collect();
    if let ([a, b, c @ '1'..='7'], true) = (d.as_slice(), ascii_digits(&d)) {
        let two = u8::try_from((*a as u32 - 48) * 10 + (*b as u32 - 48)).unwrap_or(0);
        if tables::E24.contains(&two) {
            p.alternatives.push(alternative(format!("the three-digit code {number}, if that is what is printed"), Dec::new(u128::from(two), *c as i32 - 48)));
        }
    }
    let rest = &rest[length..];
    if let Some(v) = volts(&text(rest)) {
        p.voltage = Some(v);
    } else {
        tail(shown, &mut p, rest)?;
    }
    glued_voltage(&mut p);
    Ok(p)
}

fn whole_number(shown: &str, d: &[char], rest: &[char], coded: bool) -> Result<Parsed, String> {
    let number = text(d);
    let plain = Dec::parse(&number).ok_or_else(|| unclear(shown))?;
    if plain.m == 0 {
        return Err(format!("\"{shown}\" would be a capacitance of zero. Check the marking; a code is for example 104."));
    }
    if d[0] == '0' {
        let fraction = number.trim_start_matches('0');
        return Err(format!("\"{shown}\" starts with a zero, which a capacitor code does not. Is there a decimal point, as in .{number}? Then write .{number} µF. Or write {fraction} pF."));
    }
    let farad = !coded && matches!(rest, ['F' | 'f', ..]);
    if (4..=5).contains(&d.len()) && farad {
        return Err(farads_too(shown, &number, &format!("{number} pF")));
    }
    if d.len() > 3 {
        let number = shorten(&number, 20);
        let (first, last) = d.split_at(d.len() - 1);
        let code = if d.len() == 4 { Dec::parse(&text(first)).map(|v| format!(", or {} with the last digit as the multiplier", show(v.shift(i32::from(last[0] as u8 - b'0'))))) } else { None };
        return Err(format!("\"{}\" has more digits than a capacitor code and can be read in several ways: {number} pF, {number} µF on an electrolytic{}. Write it with its unit, such as {number} pF.", shorten(shown, 20), code.unwrap_or_default()));
    }
    // 1F63: with a voltage, film_form names the two readings.
    if d.len() < 3 && farad && !rest.get(1..).is_some_and(usual_volts) {
        return Err(farads_too(shown, &number, &format!("{number} pF")));
    }
    if d.len() < 3 && rest == ['m'] {
        return Err(format!("\"{shown}\" has two readings: {number} millifarads, or {number} pF with the tolerance M (±20%). Write {number} mF or {number}M."));
    }
    let mut p;
    if d.len() < 3 {
        p = new("plain_picofarads", plain);
        p.parts.push(part(number.clone(), format!("one or two digits are the value itself in picofarads: {number} pF")));
        // B, C, D and W behind one or two digits are picofarad tolerances of ceramics.
        if rest.first().map_or(true, |l| !"BCDWbcdw".contains(*l)) {
            p.alternatives.push(alternative("printed on an electrolytic or film capacitor, where a number is µF", plain.shift(6)));
        }
    } else {
        let two = Dec::parse(&text(&d[..2])).ok_or_else(|| unclear(shown))?;
        let digit = i32::from(d[2] as u8 - b'0');
        let factor = match digit { 8 => -2, 9 => -1, k => k };
        p = new("three_digit", two.shift(factor));
        p.parts.push(part(text(&d[..2]), "the first two digits"));
        p.parts.push(part(d[2].to_string(), format!("{}: {} × {} = {} pF", times(factor), text(&d[..2]), Dec::new(1, factor).grouped(), p.pf.grouped())));
        // 100F and 350F are supercapacitors as well. 104F is a usual code, and 325F is not.
        if farad && (digit == 0 || !tables::E24.contains(&((d[0] as u8 - b'0') * 10 + (d[1] as u8 - b'0')))) {
            return Err(farads_too(shown, &number, &show(p.pf)));
        }
        let volts = rest.len() > 1 && usual_volts(&rest[1..]);
        three_digit_alternatives(&mut p, d, two, digit, rest.is_empty(), volts.then(|| rest[0].to_ascii_uppercase()));
        if farad {
            p.alternatives.push(alternative(format!("{number} farads, if it is a supercapacitor"), plain.shift(12)));
        }
        if rest == ['m'] && !coded {
            p.alternatives.push(alternative(format!("{number} millifarads, which are written with a small m"), plain.shift(9)));
            p.notes.push(format!("The small m was read as the tolerance M (±20%). For millifarads write {number} mF."));
        }
    }
    tail(shown, &mut p, rest)?;
    glued_voltage(&mut p);
    Ok(p)
}

fn three_digit_alternatives(p: &mut Parsed, d: &[char], two: Dec, digit: i32, alone: bool, before_volts: Option<char>) {
    let number = text(d);
    let plain = Dec::parse(&number).unwrap_or(two);
    if digit == 0 {
        p.alternatives.push(alternative("the number printed in full in picofarads, as on some old parts", plain));
    }
    if alone && digit == 0 {
        p.alternatives.push(alternative("the number printed in full in µF, as on an electrolytic capacitor", plain.shift(6)));
    }
    if before_volts.is_some() && digit == 0 {
        p.alternatives.push(alternative("the number printed in full in µF, as on a film or electrolytic capacitor", plain.shift(6)));
    }
    if (alone || before_volts == Some('M')) && digit <= 3 {
        p.alternatives.push(alternative("the three-digit code in µF that electrolytic capacitors use (Nichicon)", two.shift(6 + digit)));
    }
    if digit == 8 {
        p.alternatives.push(alternative("a tantalum or polymer capacitor, where 8 means eight zeros (KEMET)", two.shift(8)));
    }
    let usual = |t: u8| tables::EIA.iter().any(|(_, v)| *v == t);
    let value = |a: char, b: char| (a as u8 - b'0') * 10 + (b as u8 - b'0');
    let first = value(d[0], d[1]);
    if !tables::E24.contains(&first) {
        let turn = |c: char| match c { '0' | '1' | '8' => Some(c), '6' => Some('9'), '9' => Some('6'), _ => None };
        if let (Some(a), Some(b), Some(c)) = (turn(d[2]), turn(d[1]), turn(d[0])) {
            if tables::E24.contains(&value(a, b)) && c < '8' {
                p.alternatives.push(alternative(format!("{a}{b}{c}, if you read the part upside down"), Dec::new(u128::from(value(a, b)), c as i32 - 48)));
            }
        }
    }
    if !usual(first) {
        p.notes.push(format!("{first} is not a usual first pair of digits (E24 series). Check the reading, for example for a 6 and a 9 or a date code."));
    }
}

/// `0.1`, `.047`, `4.7`: microfarads, as printed on film and electrolytic capacitors.
fn decimal(shown: &str, number: &str, rest: &[char]) -> Result<Parsed, String> {
    let n = read(number).map_err(|e| format!("\"{shown}\": {e}"))?;
    if number.contains(',') && (!n.plain.contains('.') || n.alternative.is_some() || number.find(',') > Some(1)) {
        return Err(format!("\"{shown}\" can be two capacitors or one number with a comma. Separate capacitors with a semicolon (104; 223), or write one value with its unit (1500 pF)."));
    }
    let value = Dec::parse(&n.plain).filter(|d| d.order().abs() < 40).ok_or_else(|| unclear(shown))?;
    if let Some(l) = rest.first().map(char::to_ascii_uppercase).filter(|l| "BCDGW".contains(*l)) {
        let v = value.plain();
        return Err(format!("\"{shown}\" has no unit. A number with a point is usually µF, but the tolerance {l} is common below 10 pF. Write {v} pF {l} or {v} µF {l}."));
    }
    let mut p = new("plain_microfarads", value.shift(6));
    p.parts.push(part(number, format!("a number with a decimal point and no unit is read as microfarads: {} µF", value.grouped())));
    p.alternatives.push(alternative("picofarads, if it is a very small ceramic capacitor", value));
    if let Some(a) = &n.alternative {
        p.notes.push(format!("The point was read as the decimal mark. If you mean {a}, write it with its unit."));
    }
    tail(shown, &mut p, rest)?;
    glued_voltage(&mut p);
    Ok(p)
}
