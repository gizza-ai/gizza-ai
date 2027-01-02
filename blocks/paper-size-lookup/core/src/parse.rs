//! Reads a name ("A4", "US Letter landscape") or two sides ("8½ x 11 in"). A short list of
//! forms; everything else is an error that shows a correct example.
use crate::sizes::{all, Named, Series, LARGEST, TABLOID};
use gizza_ai_number_text::{plain, read, shorten, Number};

pub const MAX_CHARS: usize = 200;
/// Sides in mm. The ratio is below 1000, so "1,189" has only one possible reading.
pub const MIN_MM: f64 = 10.0;
pub const MAX_MM: f64 = 5000.0;
pub const MIN_PX: f64 = 10.0;
pub const MAX_PX: f64 = 200_000.0;
pub const MIN_DPI: f64 = 1.0;
pub const MAX_DPI: f64 = 10_000.0;

const EXAMPLES: &str = "Write a name such as A4, B5, C4, DL, Letter, Legal or Tabloid, or two sides with a unit such as \"210 x 297 mm\" or \"8.5 x 11 in\"";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Portrait,
    Landscape,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Mm,
    Cm,
    M,
    In,
    Pt,
    Px,
}

impl Unit {
    pub fn symbol(self) -> &'static str {
        match self {
            Unit::Mm => "mm",
            Unit::Cm => "cm",
            Unit::M => "m",
            Unit::In => "in",
            Unit::Pt => "pt",
            Unit::Px => "px",
        }
    }

    fn word(self) -> &'static str {
        if self == Unit::In { "inches" } else { self.symbol() }
    }

    /// Millimeters in one unit. Pixels have none without a DPI.
    pub fn mm(self, dpi: f64) -> f64 {
        match self {
            Unit::Mm => 1.0,
            Unit::Cm => 10.0,
            Unit::M => 1000.0,
            Unit::In => 25.4,
            Unit::Pt => 25.4 / 72.0,
            Unit::Px => 25.4 / dpi,
        }
    }

    fn parse(text: &str) -> Option<Unit> {
        Some(match text {
            "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => Unit::Mm,
            "cm" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => Unit::Cm,
            "m" | "meter" | "meters" | "metre" | "metres" => Unit::M,
            "in" | "in." | "inch" | "inches" | "\"" | "″" | "”" | "''" | "′′" | "’’" => Unit::In,
            "pt" | "point" | "points" => Unit::Pt,
            "px" => Unit::Px,
            _ => return None,
        })
    }
}

/// One side in its own unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Side {
    pub value: f64,
    pub unit: Unit,
    /// The last place that was written: 0.1 for 8.3, 0.25 for 11 3/4.
    pub step: f64,
}

impl Side {
    pub fn text(&self) -> String {
        plain(self.value, 9)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Paper {
    Name { size: Named, turn: Turn, notes: Vec<String> },
    Sides { width: Side, height: Side, notes: Vec<String> },
}

pub fn paper(text: &str) -> Result<Paper, String> {
    if text.trim().is_empty() {
        return Err(format!("The paper size is missing. {EXAMPLES}."));
    }
    if text.chars().count() > MAX_CHARS {
        return Err(format!("The paper size is longer than {MAX_CHARS} characters. {EXAMPLES}."));
    }
    let hidden = |c: char| matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}');
    let shown = text.trim_matches(|c: char| c.is_whitespace() || hidden(c));
    let clean: String = shown.chars().map(ascii).collect::<String>().to_lowercase();
    // "2a0" and "4a0" begin with a digit, but are names.
    let begins_with_number = clean.starts_with(|c: char| c.is_ascii_digit() || "+-−.,/".contains(c) || vulgar(c).is_some());
    if begins_with_number && !matches!(clean.as_str(), "2a0" | "4a0") {
        sides(shown, &clean)
    } else {
        name(shown, &clean)
    }
}

/// Full-width characters from East Asian keyboards, and the Cyrillic letters that look like A, B, C and x.
fn ascii(c: char) -> char {
    match c {
        '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
        'А' | 'а' => 'a',
        'В' | 'в' => 'b',
        'С' | 'с' => 'c',
        'Х' | 'х' | '×' | '✕' | '✖' | '*' => 'x',
        '⁄' => '/',
        c => c,
    }
}

fn name(shown: &str, clean: &str) -> Result<Paper, String> {
    let quoted = shorten(shown, 40);
    let unknown = || {
        format!("\"{quoted}\" is not a size that this tool knows. It has ISO A0 to A10, B0 to B10, C0 to C10, DL, Letter, Legal, Tabloid and Ledger. {EXAMPLES}.")
    };
    let words: Vec<&str> = clean.split(|c: char| c.is_whitespace() || "-_()/,".contains(c)).filter(|w| !w.is_empty()).collect();
    let has = |list: &[&str]| words.iter().any(|w| list.contains(w));

    if has(&["jis", "japanese", "japan"]) || words.iter().any(|w| w.strip_prefix("jb").is_some_and(|n| n.parse::<u32>().is_ok())) {
        return Err(format!("\"{quoted}\" is a JIS size. This tool has only the ISO sizes. The JIS B sizes are larger than ISO B with the same number; the JIS A sizes are the same as ISO A, so write for example A4."));
    }
    if has(&["dpi", "ppi"]) {
        return Err(format!("\"{quoted}\" contains a resolution. Write only the size here, for example A4, and the number in dpi."));
    }
    let mut turn = None;
    let (mut iso, mut us, mut envelope, mut sheet, mut din, mut number) = (false, false, false, false, false, None);
    let mut rest: Vec<&str> = Vec::new();
    let mut previous = "";
    for word in &words {
        match *word {
            "portrait" if turn.is_none() => turn = Some(Turn::Portrait),
            "landscape" if turn.is_none() => turn = Some(Turn::Landscape),
            "portrait" | "landscape" => return Err(format!("\"{quoted}\" names the orientation twice. Write for example \"A4 landscape\".")),
            "size" | "format" => {}
            "paper" | "sheet" | "page" => sheet = true,
            "envelope" => envelope = true,
            "din" => (din, iso) = (true, true),
            "iso" => iso = true,
            "en" if previous == "din" => {}
            "216" | "269" | "476" if matches!(previous, "iso" | "din" | "en") => number = Some(*word),
            "us" => us = true,
            word => rest.push(word),
        }
        previous = word;
    }
    let known = |w: &str| all().iter().any(|s| s.name.eq_ignore_ascii_case(w));
    let wanted = match rest.as_slice() {
        ["tabloid" | "ledger"] | ["tabloid", "ledger"] => TABLOID.to_string(),
        ["dl"] => "DL".to_string(),
        ["lang"] if din => "DL".to_string(),
        // "DINA4" is common in German.
        [one] if one.strip_prefix("din").is_some_and(known) => one[3..].to_uppercase(),
        ["letter"] => "Letter".to_string(),
        ["legal"] => "Legal".to_string(),
        [one] => one.to_uppercase(),
        [letter @ ("a" | "b" | "c"), number] => format!("{}{number}", letter.to_uppercase()),
        _ => String::new(),
    };
    let Some(size) = all().into_iter().find(|s| s.name == wanted) else {
        let digits = wanted.strip_prefix(['A', 'B', 'C']);
        return Err(match digits {
            Some("O" | "1O" | "IO" | "LO") => format!("\"{quoted}\" has the letter O. Write the digit zero, for example A0."),
            Some("") => format!("\"{quoted}\" needs a number from 0 to {LARGEST}, for example A4."),
            Some(n) if n.parse::<u32>().is_ok_and(|n| n > LARGEST) => format!("\"{quoted}\" is not in this tool: the numbers go from 0 to {LARGEST}, for example A4."),
            _ if rest.len() > 1 && known(rest[0]) && rest[1..].iter().any(|w| known(w) || w.starts_with(|c: char| c.is_ascii_digit())) => {
                format!("\"{quoted}\" has more than one size or value. Write one name, for example A4, or only the two sides, for example \"210 x 297 mm\".")
            }
            _ if rest.first().is_some_and(|w| known(w)) && has(&["mm", "cm", "in", "inch", "inches", "pt", "points", "px", "pixel", "pixels"]) => {
                format!("\"{quoted}\" contains a unit. Write only the name, for example A4: the result has mm, inches, points and pixels.")
            }
            _ => unknown(),
        });
    };
    let fits = match number {
        Some("216") => matches!(size.series, Series::A | Series::B),
        Some("269") => matches!(size.series, Series::B | Series::C | Series::Dl),
        Some(_) => din && matches!(size.series, Series::A | Series::B | Series::C),
        None => true,
    };
    if (iso && size.series == Series::Us) || (us && size.series != Series::Us) || !fits {
        return Err(format!("\"{quoted}\" names a standard that does not have this size. Write only {}.", size.name.split('/').next().unwrap_or_default()));
    }
    if envelope {
        match size.series {
            Series::A => return Err(format!("\"{quoted}\" could be the sheet or the envelope for it. The envelope for a flat {0} sheet is C{1}. Write C{1} or {0}.", size.name, size.short_name())),
            Series::Us => return Err(format!("\"{quoted}\" is not in this tool: it has the envelopes C0 to C10, B4 to B6 and DL. For the sheet write {}.", size.name.split('/').next().unwrap_or_default())),
            Series::B if !matches!(size.short_name(), "4" | "5" | "6") => return Err(format!("\"{quoted}\" is not an ISO 269 envelope: those are C0 to C10, B4 to B6 and DL. For the sheet write {}.", size.name)),
            _ => {}
        }
    }
    if sheet && size.series == Series::Dl {
        return Err(format!("\"{quoted}\" has two meanings: the DL envelope is 110 x 220 mm, and the sheet that goes into it, one third of A4, is 99 x 210 mm. Write DL or \"99 x 210 mm\"."));
    }
    let mut notes = Vec::new();
    match size.series {
        Series::B => notes.push(format!("This is ISO {0}. In Japan {0} usually means the JIS size, which is larger and is not in this tool.", size.name)),
        Series::C => notes.push(format!("{} is an envelope size: it holds a flat A{} sheet.", size.name, size.short_name())),
        Series::Dl => notes.push("DL is the envelope. The sheet that goes into it, one third of A4, is 99 × 210 mm and is sometimes called DL too.".into()),
        Series::Us if rest == ["ledger"] && turn.is_none() => notes.push("Ledger is the same sheet as Tabloid, often named with the long side first: 17 × 11 in. Write \"Ledger landscape\" for that order.".into()),
        _ => {}
    }
    Ok(Paper::Name { size, turn: turn.unwrap_or(Turn::Portrait), notes })
}

impl Named {
    /// The number in the name: "4" for C4.
    fn short_name(&self) -> &str {
        self.name.trim_start_matches(|c: char| !c.is_ascii_digit())
    }
}

/// What was written for one side, before the unit is known.
struct Raw {
    shown: String,
    number: Written,
    unit: Option<Unit>,
}

enum Written {
    Decimal(Number),
    Fraction { value: f64, step: f64 },
}

fn sides(shown: &str, clean: &str) -> Result<Paper, String> {
    let quoted = shorten(shown, 40);
    let mut text = clean.replace("pixels", "px").replace("pixel", "px").replace("by", "x");
    let mut turn = None;
    for (word, t) in [("portrait", Turn::Portrait), ("landscape", Turn::Landscape)] {
        if let Some(rest) = text.strip_suffix(word) {
            (text, turn) = (rest.trim_end().to_string(), Some(t));
            break;
        }
    }
    // Every x separates, except the one in px.
    let mut parts = vec![String::new()];
    let mut previous = ' ';
    for c in text.chars() {
        if c == 'x' && previous != 'p' {
            parts.push(String::new());
        } else if let Some(part) = parts.last_mut() {
            part.push(c);
        }
        previous = c;
    }
    let [first, second] = parts.as_slice() else {
        return Err(format!("\"{quoted}\" needs exactly two sides, width and height. Write for example \"210 x 297 mm\", \"8.5 x 11 in\" or a name such as A4."));
    };
    let (mut first, mut second) = (raw(first, &quoted)?, raw(second, &quoted)?);
    let mut notes = Vec::new();

    match (first.unit, second.unit) {
        (None, Some(u)) => first.unit = Some(u),
        (Some(u), None) => {
            second.unit = Some(u);
            notes.push(format!("Only the first side has a unit. Both were read in {}.", u.word()));
        }
        (Some(a), Some(b)) if (a == Unit::Px) != (b == Unit::Px) => {
            return Err(format!("\"{quoted}\" has pixels for one side only. Write both sides in px, or both in mm, cm, in or pt."));
        }
        (Some(_), Some(_)) => {}
        (None, None) => {
            let unit = guess(&first, &second, &quoted, &mut notes)?;
            (first.unit, second.unit) = (Some(unit), Some(unit));
        }
    }
    let width = first.side(first.unit.unwrap_or(Unit::Mm), &mut notes)?;
    let height = second.side(second.unit.unwrap_or(Unit::Mm), &mut notes)?;
    // The DPI does not change which of two pixel counts is larger.
    let (w, h) = (width.value * width.unit.mm(1.0), height.value * height.unit.mm(1.0));
    let wrong = match turn {
        Some(Turn::Portrait) => w > h,
        Some(Turn::Landscape) => w < h,
        None => false,
    };
    if wrong {
        return Err(format!("\"{quoted}\" contradicts itself: the width comes first, so the sides say {}. Turn the sides around or leave out the word.", if w > h { "landscape" } else { "portrait" }));
    }
    Ok(Paper::Sides { width, height, notes })
}

/// Without a unit, only if exactly one unit gives a named size.
fn guess(first: &Raw, second: &Raw, quoted: &str, notes: &mut Vec<String>) -> Result<Unit, String> {
    let fraction = |r: &Raw| matches!(r.number, Written::Fraction { .. });
    if fraction(first) || fraction(second) {
        notes.push("No unit was given. Fractions are only used for inches, so the sides were read in inches.".into());
        return Ok(Unit::In);
    }
    let mut found: Vec<(Unit, String)> = Vec::new();
    for unit in [Unit::Mm, Unit::Cm, Unit::In, Unit::Pt, Unit::Px] {
        let (Ok(w), Ok(h)) = (first.side(unit, &mut Vec::new()), second.side(unit, &mut Vec::new())) else { continue };
        let dpis: &[f64] = if unit == Unit::Px { &crate::COMMON_DPI } else { &[1.0] };
        for dpi in dpis {
            if let Some(size) = crate::same_size(&w, &h, *dpi) {
                let at = if unit == Unit::Px { format!("in px at {dpi} DPI") } else { format!("in {}", unit.symbol()) };
                found.push((unit, format!("{} {at}", size.name)));
            }
        }
    }
    let sizes = || found.iter().map(|(_, s)| s.as_str()).collect::<Vec<_>>().join(" or ");
    match found.as_slice() {
        [(unit @ (Unit::Mm | Unit::Cm | Unit::In), _)] => {
            notes.push(format!("No unit was given. The sides were read in {0}, because that gives {1}. For pixels or another unit write it after the numbers.", unit.word(), found[0].1.split(' ').next().unwrap_or_default()));
            Ok(*unit)
        }
        [] => Err(format!("\"{quoted}\" has no unit. Write mm, cm, in, pt or px after it, for example \"210 x 297 mm\".")),
        _ => Err(format!("\"{quoted}\" has no unit. It could be {}. Write mm, cm, in, pt or px after it, for example \"210 x 297 mm\".", sizes())),
    }
}

fn raw(text: &str, quoted: &str) -> Result<Raw, String> {
    let text = text.trim();
    let mut end = text.len();
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let next = chars.peek().map(|(_, c)| *c);
        // 1'189 is a number, 8'' is inches.
        let in_number = c.is_ascii_digit() || c.is_whitespace() || "+-−.,/".contains(c) || vulgar(c).is_some() || ("'’".contains(c) && next.is_some_and(|n| n.is_ascii_digit()));
        if !in_number {
            end = i;
            break;
        }
    }
    let (number, unit) = text.split_at(end);
    let (number, unit) = (number.trim(), unit.trim());
    let parsed = Unit::parse(unit);
    if number.is_empty() {
        return Err(format!("\"{quoted}\" has no number for one of the sides. Write for example \"210 x 297 mm\"."));
    }
    if !unit.is_empty() && parsed.is_none() {
        return Err(if matches!(unit, "'" | "’" | "′" | "ft" | "feet" | "foot") {
            format!("\"{quoted}\" has feet. Write the sides in mm, cm, m, in, pt or px, for example \"24 x 36 in\".")
        } else {
            format!("\"{}\" in \"{quoted}\" is not a unit that is read here. Write only the two sides with mm, cm, m, in, pt or px, for example \"210 x 297 mm\".", shorten(unit, 30))
        });
    }
    let number_text = written(number, quoted)?;
    Ok(Raw { shown: number.to_string(), number: number_text, unit: parsed })
}

fn vulgar(c: char) -> Option<&'static str> {
    Some(match c {
        '½' => "1/2",
        '¼' => "1/4",
        '¾' => "3/4",
        '⅛' => "1/8",
        '⅜' => "3/8",
        '⅝' => "5/8",
        '⅞' => "7/8",
        _ => return None,
    })
}

fn written(text: &str, quoted: &str) -> Result<Written, String> {
    if text.starts_with(['-', '−']) {
        return Err(format!("\"{quoted}\" has a negative side. Both sides must be above 0."));
    }
    let mut spelled = String::new();
    for c in text.chars() {
        match vulgar(c) {
            Some(f) => spelled.push_str(&format!(" {f}")),
            None => spelled.push(c),
        }
    }
    let spelled = spelled.trim();
    if !spelled.contains('/') {
        if spelled.contains(|c: char| c.is_whitespace() || "+-−".contains(c)) {
            return Err(format!("\"{}\" in \"{quoted}\" is not one number. Write each side without spaces, for example \"841 x 1189 mm\".", shorten(text, 30)));
        }
        return read(spelled).map(Written::Decimal).map_err(|_| format!("\"{}\" in \"{quoted}\" could not be read as a number. Write for example \"210 x 297 mm\".", shorten(text, 30)));
    }
    let wrong = || format!("\"{}\" in \"{quoted}\" is not a fraction that can be read. Write for example \"8 1/2 x 11 in\" or \"8.5 x 11 in\".", shorten(text, 30));
    let (whole, fraction) = match spelled.rsplit_once([' ', '-', '\u{a0}']) {
        Some((w, f)) => (w.trim().parse::<u32>().map_err(|_| wrong())?, f),
        None => (0, spelled),
    };
    let (top, bottom) = fraction.split_once('/').ok_or_else(wrong)?;
    let (top, bottom) = (top.parse::<u32>().map_err(|_| wrong())?, bottom.parse::<u32>().map_err(|_| wrong())?);
    // 81/2 is 8 1/2 without the space.
    if top == 0 || top >= bottom || ![2, 4, 8, 16, 32, 64].contains(&bottom) {
        return Err(wrong());
    }
    Ok(Written::Fraction { value: f64::from(whole) + f64::from(top) / f64::from(bottom), step: 1.0 / f64::from(bottom) })
}

impl Raw {
    fn side(&self, unit: Unit, notes: &mut Vec<String>) -> Result<Side, String> {
        let (low, high) = if unit == Unit::Px { (MIN_PX, MAX_PX) } else { (MIN_MM / unit.mm(1.0), MAX_MM / unit.mm(1.0)) };
        let possible = |v: f64| v >= low - 1e-9 && v <= high + 1e-9 && (unit != Unit::Px || v.fract() == 0.0);
        let (value, step) = match &self.number {
            Written::Fraction { .. } if unit != Unit::In => {
                return Err(format!("\"{}\" is a fraction, and those are only read in inches. For {} write a decimal number, for example 210.5.", shorten(&self.shown, 30), unit.symbol()));
            }
            Written::Fraction { value, step } if possible(*value) => (*value, *step),
            Written::Fraction { value, .. } => return Err(self.range(*value, unit)),
            Written::Decimal(number) => {
                let (value, text, note) = choose(number, &self.shown, possible).map_err(|e| e.unwrap_or_else(|| self.range(number.to_f64().unwrap_or(f64::MAX), unit)))?;
                if let Some(note) = note.filter(|n| !notes.contains(n)) {
                    notes.push(note);
                }
                let decimals = text.split_once('.').map_or(0, |(_, f)| f.len().min(9));
                (value, 0.1f64.powi(decimals as i32))
            }
        };
        Ok(Side { value, unit, step })
    }

    fn range(&self, value: f64, unit: Unit) -> String {
        let shown = shorten(&self.shown, 30);
        if unit == Unit::Px {
            return if value.fract() != 0.0 {
                format!("\"{shown}\" px is not a whole number of pixels. Write for example \"2480 x 3508 px\".")
            } else {
                format!("\"{shown}\" px is out of range. Each side can have {MIN_PX} to {MAX_PX} pixels.")
            };
        }
        format!("\"{shown}\" {} is out of range. Each side can be {MIN_MM} mm to {MAX_MM} mm (0.394 to 196.8 in). Check the unit.", unit.symbol())
    }
}

/// "1,189" and "1.189" have two readings. Takes the one that is possible here, and says so.
fn choose(number: &Number, shown: &str, possible: impl Fn(f64) -> bool) -> Result<(f64, String, Option<String>), Option<String>> {
    let shown = shorten(shown, 30);
    let main = number.to_f64().ok().filter(|v| possible(*v));
    let other = number.alternative.as_deref().and_then(|a| a.parse::<f64>().ok().filter(|v| possible(*v)).map(|v| (v, a)));
    let note = |used: f64, not: &str| {
        format!("\"{shown}\" was read as {}. The other reading, {}, is not possible here.", plain(used, 12), not.parse().map_or_else(|_| not.to_string(), |v| plain(v, 12)))
    };
    match (main, other) {
        (Some(a), Some((b, _))) => Err(Some(format!("\"{shown}\" could be {0} or {1}. Write {0} or {1}.", plain(a, 12), plain(b, 12)))),
        (Some(a), None) => Ok((a, number.plain.clone(), number.alternative.as_deref().map(|b| note(a, b)))),
        (None, Some((b, text))) => Ok((b, text.to_string(), Some(note(b, &number.plain)))),
        (None, None) => Err(None),
    }
}

/// Empty is None. "300", "300 dpi" and "300 ppi" are accepted.
pub fn dpi(text: &str, notes: &mut Vec<String>) -> Result<Option<f64>, String> {
    let clean = text.trim().to_lowercase();
    if clean.is_empty() {
        return Ok(None);
    }
    let quoted = shorten(text.trim(), 40);
    let wrong = || format!("DPI: \"{quoted}\" is not a resolution that can be read. Write one number from {MIN_DPI} to {MAX_DPI}, for example 300.");
    let number = clean.strip_suffix("dpi").or_else(|| clean.strip_suffix("ppi")).unwrap_or(&clean).trim_end();
    if number.chars().count() > 40 || number.contains(|c: char| !(c.is_ascii_digit() || ".,".contains(c))) {
        return Err(wrong());
    }
    let (value, _, note) = choose(&read(number).map_err(|_| wrong())?, number, |v| (MIN_DPI..=MAX_DPI).contains(&v)).map_err(|e| e.map_or_else(wrong, |e| format!("DPI: {e}")))?;
    notes.extend(note.map(|n| format!("DPI: {n}")));
    Ok(Some(value))
}
