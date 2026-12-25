//! Reads one tire size. Text that could mean two things is an error, or is read the usual
//! way with a note.

/// Per field.
pub const MAX_CHARS: usize = 100;
pub const MM_PER_IN: f64 = 25.4;
/// mm.
pub const METRIC_WIDTH: (f64, f64) = (50.0, 600.0);
/// Percent of the width.
pub const PROFILE: (f64, f64) = (15.0, 100.0);
/// Second number of a size such as 245/680R19: the overall diameter in mm.
pub const DIAMETER_AS_PROFILE: (f64, f64) = (400.0, 1600.0);
/// Inches.
pub const RIM_IN: (f64, f64) = (4.0, 30.0);
/// Rims of a few tires, such as Michelin TRX, are measured in mm.
pub const RIM_MM: (f64, f64) = (300.0, 700.0);
/// Inches.
pub const FLOTATION_DIAMETER: (f64, f64) = (12.0, 60.0);
pub const FLOTATION_WIDTH: (f64, f64) = (3.0, 30.0);
/// mm, for a diameter typed on its own.
pub const MEASURED: (f64, f64) = (400.0, 1600.0);
/// Inches. Up to here a whole or half number is also a rim size.
pub const LARGEST_COMMON_RIM: f64 = 26.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// 225/45R17
    Metric,
    /// 31x10.50R15
    Flotation,
    /// 185R14 and 7.50R16: the diameter comes from a table.
    Table,
    /// 803 mm
    Measured,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tire {
    /// Without the service description.
    pub name: String,
    /// How the numbers were read.
    pub read_as: String,
    pub kind: Kind,
    pub diameter_mm: f64,
    pub width_mm: Option<f64>,
    pub rim_mm: Option<f64>,
    pub load_index: Option<u32>,
    /// Letter, such as W.
    pub speed_rating: Option<char>,
}

/// Outer diameter in mm of radial sizes without an aspect ratio: Council Directive
/// 92/23/EEC, Annex II, Appendix 5, part A table 3 and part B table 14. By rim, then width.
type Row = (f64, f64);
const FULL_PROFILE: [(f64, &[Row]); 6] = [
    (10.0, &[(125.0, 459.0), (145.0, 492.0)]),
    (12.0, &[(125.0, 510.0), (135.0, 522.0), (145.0, 542.0), (155.0, 550.0)]),
    (13.0, &[(125.0, 536.0), (135.0, 548.0), (145.0, 566.0), (155.0, 578.0), (165.0, 596.0), (175.0, 608.0), (185.0, 624.0)]),
    (14.0, &[(125.0, 562.0), (135.0, 574.0), (145.0, 590.0), (155.0, 604.0), (165.0, 622.0), (175.0, 634.0), (185.0, 650.0), (195.0, 666.0), (205.0, 686.0), (215.0, 700.0), (225.0, 714.0), (235.0, 728.0)]),
    (15.0, &[(125.0, 588.0), (135.0, 600.0), (145.0, 616.0), (155.0, 630.0), (165.0, 646.0), (175.0, 660.0), (185.0, 674.0), (195.0, 690.0), (205.0, 710.0), (215.0, 724.0), (225.0, 738.0), (235.0, 752.0)]),
    (16.0, &[(155.0, 656.0), (165.0, 672.0), (175.0, 686.0), (185.0, 698.0), (195.0, 716.0), (205.0, 736.0), (215.0, 750.0), (225.0, 764.0), (235.0, 778.0)]),
];

/// Width in inches, rim, suffix, outer diameter in mm: the same directive, part B tables 1, 3
/// and 10, and for LT table 21 (highway tread).
const INCH_SIZES: [(f64, f64, &str, f64); 33] = [
    (6.0, 16.0, "C", 728.0), (6.5, 16.0, "C", 742.0), (7.0, 16.0, "C", 778.0), (7.5, 16.0, "C", 802.0),
    (6.0, 16.0, "LT", 732.0), (6.5, 16.0, "LT", 755.0), (7.0, 15.0, "LT", 752.0), (7.0, 16.0, "LT", 778.0),
    (7.5, 15.0, "LT", 782.0), (7.5, 16.0, "LT", 808.0), (8.25, 16.0, "LT", 859.0), (9.0, 16.0, "LT", 890.0),
    (7.0, 16.0, "", 784.0), (7.5, 16.0, "", 802.0), (8.25, 16.0, "", 860.0), (9.0, 16.0, "", 912.0),
    (8.25, 20.0, "", 962.0), (9.0, 20.0, "", 1018.0), (10.0, 20.0, "", 1052.0), (11.0, 20.0, "", 1082.0), (12.0, 20.0, "", 1122.0),
    (8.0, 17.5, "", 784.0), (8.5, 17.5, "", 802.0), (9.5, 17.5, "", 842.0), (10.0, 17.5, "", 858.0),
    (8.0, 19.5, "", 856.0), (8.0, 22.5, "", 936.0), (9.0, 22.5, "", 970.0), (10.0, 22.5, "", 1020.0),
    (11.0, 22.5, "", 1050.0), (11.0, 24.5, "", 1100.0), (12.0, 22.5, "", 1084.0), (13.0, 22.5, "", 1124.0),
];

/// Slowest to fastest. H is above U for historical reasons.
const SPEED_RATINGS: &str = "BCDEFGJKLMNPQRSTUHVWY";

pub fn speed_rank(letter: char) -> Option<usize> {
    SPEED_RATINGS.find(letter)
}

/// For messages: at most 40 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// Up to 6 decimals, without zeros at the end.
pub fn plain(v: f64) -> String {
    let s = format!("{v:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn within(v: f64, (min, max): (f64, f64)) -> bool {
    (min..=max).contains(&v)
}

fn whole(v: f64) -> bool {
    v.fract() == 0.0
}

struct Scanner {
    chars: Vec<char>,
    at: usize,
}

#[derive(Debug)]
struct Number {
    text: String,
    value: f64,
}

/// Between two numbers of a size.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Separator {
    None,
    Space,
    Slash,
    Times,
    Dash,
}

impl Scanner {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn spaces(&mut self) -> bool {
        let start = self.at;
        while self.peek() == Some(' ') {
            self.at += 1;
        }
        self.at > start
    }

    fn take(&mut self, word: &str) -> bool {
        let end = self.at + word.chars().count();
        let found = self.chars.get(self.at..end).is_some_and(|c| c.iter().copied().eq(word.chars()));
        if found {
            self.at = end;
        }
        found
    }

    /// Digits, with one decimal point or comma between them.
    fn number(&mut self) -> Option<Number> {
        let digit = |at: usize| self.chars.get(at).is_some_and(char::is_ascii_digit);
        let mut end = self.at;
        while digit(end) {
            end += 1;
        }
        if end == self.at {
            return None;
        }
        if matches!(self.chars.get(end), Some('.' | ',')) && digit(end + 1) {
            end += 1;
            while digit(end) {
                end += 1;
            }
        }
        let text: String = self.chars[self.at..end].iter().collect();
        self.at = end;
        let value = text.replace(',', ".").parse().ok()?;
        Some(Number { text, value })
    }

    /// Moves only if a number follows.
    fn separator(&mut self) -> Separator {
        let start = self.at;
        let mut found = if self.spaces() { Separator::Space } else { Separator::None };
        let sign = match self.peek() {
            Some('/') => Some(Separator::Slash),
            Some('X') => Some(Separator::Times),
            Some('-') => Some(Separator::Dash),
            _ => None,
        };
        if let Some(sign) = sign {
            self.at += 1;
            found = sign;
            self.spaces();
        }
        let after = self.at;
        if self.construction().is_none() && !self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.at = start;
            return Separator::None;
        }
        self.at = after;
        found
    }

    /// Letters between the width or profile and the rim, such as R or ZR: the letter that
    /// goes in the name and the speed rating in front of it. Moves only if a number follows.
    fn construction(&mut self) -> Option<(char, Option<char>)> {
        let start = self.at;
        self.spaces();
        let mut speed = None;
        if let (Some(letter), Some('R')) = (self.peek(), self.chars.get(self.at + 1)) {
            if "QSTUHVWYZ".contains(letter) {
                speed = Some(letter).filter(|c| *c != 'Z');
                self.at += 1;
            }
        }
        let letter = self.peek().filter(|c| "RBD".contains(*c));
        if letter.is_some() {
            self.at += 1;
            // RF: a run-flat or reinforced tire.
            if letter == Some('R') {
                self.take("F");
            }
            self.spaces();
            self.take("-");
            self.spaces();
        }
        if letter.is_none() || !self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.at = start;
            return None;
        }
        letter.map(|l| (l, speed))
    }
}

const FORMATS: &str = "Write it as on the sidewall, such as 225/45R17, LT265/70R17, 31x10.50R15 or 185R14C, or enter the overall diameter, such as 803 mm or 31.6 in";

/// None for an empty field.
pub fn parse(field: &str, input: &str, notes: &mut Vec<String>) -> Result<Option<Tire>, String> {
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{field} is too long. At most {MAX_CHARS} characters are possible."));
    }
    let typed = input.trim();
    if typed.is_empty() {
        return Ok(None);
    }
    let shown = shorten(typed);
    let bad = |why: &str| format!("{field}: {why} in \"{shown}\". {FORMATS}.");
    let mut chars: Vec<char> = typed
        .chars()
        .map(|c| match c {
            c if c.is_whitespace() => ' ',
            '×' | '*' | '✕' => 'X',
            '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
            '⁄' | '∕' | '\\' => '/',
            '\u{2033}' | '\u{201d}' | '\u{201c}' => '"',
            c => c.to_ascii_uppercase(),
        })
        .collect();
    // 31"x10.50"R15"
    if chars.contains(&'X') {
        chars.retain(|c| *c != '"');
    }
    let mut s = Scanner { chars, at: 0 };

    let named_diameter = ["DIAMETER", "DIA", "Ø"].iter().any(|word| s.take(word));
    if named_diameter {
        while matches!(s.peek(), Some(' ' | ':' | '=')) {
            s.at += 1;
        }
    }
    let mut prefix = "";
    if !named_diameter {
        // HL is "high load"; the size is the same without it.
        s.take("HL");
        let found = ["LT", "ST", "P", "T"].iter().find(|word| s.take(word));
        prefix = found.copied().unwrap_or("");
        s.spaces();
    }
    if s.peek() == Some('-') {
        return Err(bad("a tire size cannot be negative"));
    }
    let Some(mut first) = s.number() else {
        let letters = s.peek().is_some_and(|c| c.is_ascii_alphabetic());
        return Err(bad(if letters { "the size must come first and start with its width or diameter; sizes with letters for the width, such as E78-14 or MT90B16, are not supported" } else { "no tire size was found" }));
    };

    if let Some(tire) = measured(field, &shown, &mut s, &first, named_diameter, prefix, notes)? {
        return Ok(Some(tire));
    }

    // 2254517 and 22545R17, as typed into shop search fields.
    let mut second = None;
    let compact = first.text.clone();
    let digits_only = compact.chars().all(|c| c.is_ascii_digit());
    let mut rim_from_compact = None;
    if digits_only && matches!(compact.len(), 5 | 7) {
        let part = |range: std::ops::Range<usize>| {
            let text = compact.get(range).unwrap_or("").to_string();
            Number { value: text.parse().unwrap_or(0.0), text }
        };
        first = part(0..3);
        second = Some(part(3..5));
        if compact.len() == 7 {
            rim_from_compact = Some(part(5..7));
        }
    }

    let mut separator = Separator::None;
    let mut construction = None;
    let mut before_rim = Separator::None;
    let rim;
    if second.is_none() {
        separator = s.separator();
        construction = s.construction();
        let Some(number) = s.number() else {
            return Err(bad("there is only one number, but a size needs its width, profile and rim"));
        };
        second = Some(number);
    }
    let mut second = second.unwrap_or(Number { text: String::new(), value: 0.0 });
    if let Some(number) = rim_from_compact {
        rim = Some(number);
    } else if construction.is_some() {
        rim = None;
    } else {
        before_rim = s.separator();
        construction = s.construction();
        rim = s.number();
        if rim.is_none() && separator != Separator::Dash {
            return Err(bad("the rim diameter is missing"));
        }
    }
    let letter = construction.map(|(letter, _)| letter);
    let speed_before_r = construction.and_then(|(_, speed)| speed);
    let rest = read_rest(field, &shown, &s, notes)?;
    let suffix = if prefix == "LT" || rest.lt { "LT" } else if rest.c { "C" } else { "" };
    // 60/100-12 is a diagonal tire. 225/45/17 only leaves out the R.
    let dashed = rim.is_none() || before_rim == Separator::Dash;
    let joined = letter.unwrap_or(if dashed { '-' } else { 'R' });
    let tail = if prefix.is_empty() { suffix } else { "" };

    let finish = |name: String, read_as: String, kind, diameter_mm, width_mm, rim_mm| Tire {
        name,
        read_as,
        kind,
        diameter_mm,
        width_mm: Some(width_mm),
        rim_mm: Some(rim_mm),
        load_index: rest.load_index,
        speed_rating: rest.speed_rating.or(speed_before_r),
    };

    let Some(rim) = rim else {
        return without_profile(field, &shown, first, second, letter, suffix, notes)
            .map(|(name, read_as, d, w, r)| Some(finish(format!("{prefix}{name}{tail}"), read_as, Kind::Table, d, w, r)));
    };
    let (rim_mm, rim_text) = rim_size(field, &shown, &rim, notes)?;

    let (a, b) = (first.value, second.value);
    let small_width = b <= FLOTATION_WIDTH.1 && a <= FLOTATION_DIAMETER.1;
    if within(a, METRIC_WIDTH) && !(small_width && separator == Separator::Times) {
        if !whole(a) || !whole(b) {
            return Err(bad("the width in mm and the profile must be whole numbers"));
        }
        let name = format!("{prefix}{}/{}{joined}{}{tail}", plain(a), plain(b), rim.text.replace(',', "."));
        if within(b, DIAMETER_AS_PROFILE) {
            if b < rim_mm + 2.0 * MM_PER_IN {
                return Err(bad("the overall diameter must be at least 2 inches larger than the rim"));
            }
            notes.push(format!("{shown}: {} is too large for a profile, so it was read as the overall diameter in mm.", plain(b)));
            let read_as = format!("{} mm wide, {} mm overall diameter, {rim_text} rim", plain(a), plain(b));
            return Ok(Some(finish(name, read_as, Kind::Metric, b, a, rim_mm)));
        }
        if !within(b, PROFILE) {
            return Err(bad(&format!("{} is not a possible profile (15 to 100 percent of the width)", second.text)));
        }
        if compact.len() >= 5 && digits_only {
            notes.push(format!("{shown} was read as {name}."));
        }
        if a % 5.0 != 0.0 || b % 5.0 != 0.0 && b != 78.0 && b != 82.0 {
            notes.push(format!("{shown}: widths and profiles normally end in 0 or 5. Check the number for a typing error."));
        }
        let read_as = format!("{} mm wide, sidewall {}% of the width, {rim_text} rim", plain(a), plain(b));
        return Ok(Some(finish(name, read_as, Kind::Metric, rim_mm + 2.0 * a * b / 100.0, a, rim_mm)));
    }

    if within(a, FLOTATION_DIAMETER) {
        // 31x1050R15, as shops write it.
        if whole(b) && within(b, (300.0, 3000.0)) && second.text.len() >= 3 {
            let width = b / 100.0;
            notes.push(format!("{shown}: {} was read as {width:.2} inches wide.", second.text));
            second = Number { text: format!("{width:.2}"), value: width };
        } else if separator == Separator::Times && within(b, (31.0, 299.0)) {
            return Err(format!("{field}: {} in \"{shown}\" is not a width in inches. Write it with a decimal point, such as {}x{:.2}R{} if that is the size.", second.text, first.text, b / 10.0, rim.text));
        } else if whole(a) && within(b, (100.0, METRIC_WIDTH.1)) {
            return Err(format!("{field}: width and profile are swapped in \"{shown}\". Write {}/{}R{} if that is the size.", plain(b), plain(a), rim.text));
        }
        let b = second.value;
        if within(b, FLOTATION_WIDTH) {
            let diameter_mm = a * MM_PER_IN;
            if diameter_mm < rim_mm + 2.0 * MM_PER_IN {
                return Err(bad("the overall diameter must be at least 2 inches larger than the rim"));
            }
            for number in [&first, &second] {
                if number.text.contains(',') {
                    notes.push(format!("{shown}: {} was read with a decimal comma.", number.text));
                }
            }
            let name = format!("{prefix}{}x{}{joined}{}{tail}", first.text.replace(',', "."), second.text.replace(',', "."), rim.text.replace(',', "."));
            let read_as = format!("{} in overall diameter, {} in wide, {rim_text} rim", plain(a), plain(b));
            return Ok(Some(finish(name, read_as, Kind::Flotation, diameter_mm, b * MM_PER_IN, rim_mm)));
        }
    }
    if within(a, FLOTATION_WIDTH) && within(b, FLOTATION_DIAMETER) {
        return Err(format!("{field}: the diameter comes first in inch sizes. Write {}x{}R{} instead of \"{shown}\" if that is the size.", second.text, first.text, rim.text));
    }
    Err(bad("the numbers do not fit a tire size (width 50 to 600 mm with a profile of 15 to 100%, or 12 to 60 inches x 3 to 30 inches)"))
}

/// Rim in mm and as text.
fn rim_size(field: &str, shown: &str, rim: &Number, notes: &mut Vec<String>) -> Result<(f64, String), String> {
    let r = rim.value;
    if within(r, RIM_IN) && whole(r * 2.0) {
        return Ok((r * MM_PER_IN, format!("{} in", plain(r))));
    }
    if within(r, RIM_MM) && whole(r) {
        notes.push(format!("{shown}: the rim {} was read as mm. Such a tire does not fit a rim measured in inches.", plain(r)));
        return Ok((r, format!("{} mm", plain(r))));
    }
    Err(format!("{field}: {} in \"{shown}\" is not a rim diameter. Possible are 4 to 30 inches in steps of 0.5, or 300 to 700 mm.", rim.text))
}

/// 803 mm, 31.6 in, 80.3 cm.
fn measured(field: &str, shown: &str, s: &mut Scanner, number: &Number, named: bool, prefix: &str, notes: &mut Vec<String>) -> Result<Option<Tire>, String> {
    let rest: String = s.chars[s.at..].iter().filter(|c| **c != ' ').collect();
    let unit = rest.trim_end_matches("DIAMETER").trim_end_matches("OVERALL").trim_end_matches('.');
    let named = named || rest.ends_with("DIAMETER");
    let per_unit = match unit {
        "MM" | "MILLIMETERS" | "MILLIMETRES" => 1.0,
        "CM" | "CENTIMETERS" | "CENTIMETRES" => 10.0,
        "IN" | "INCH" | "INCHES" | "\"" | "''" => MM_PER_IN,
        "" if named => return Err(format!("{field}: the diameter \"{shown}\" has no unit. Write in or mm after it, such as 31.6 in or 803 mm.")),
        "" if number.text.len() < 5 => {
            return Err(format!("{field}: \"{shown}\" is only one number, which could be a width, a rim or an overall diameter. {FORMATS}."));
        }
        _ if named => return Err(format!("{field}: the diameter \"{shown}\" could not be read. Write one number and in or mm, such as 31.6 in or 803 mm.")),
        _ => return Ok(None),
    };
    if !prefix.is_empty() {
        return Ok(None);
    }
    let inches = per_unit == MM_PER_IN;
    if inches && !named && number.value <= LARGEST_COMMON_RIM && whole(number.value * 2.0) {
        return Err(format!("{field}: \"{shown}\" could be the rim or the overall diameter. Enter the full size, such as 225/45R17, or write \"diameter {} in\".", plain(number.value)));
    }
    let diameter_mm = number.value * per_unit;
    if !within(diameter_mm, MEASURED) {
        return Err(format!("{field}: an overall diameter must be from 400 to 1600 mm (15.75 to 62.99 in), but \"{shown}\" is {} mm.", plain(diameter_mm)));
    }
    let text = number.text.replace(',', ".");
    if number.text.contains(',') {
        notes.push(format!("{shown}: {} was read as {text}, with a decimal comma.", number.text));
    }
    let name = match per_unit {
        1.0 => format!("{text} mm"),
        10.0 => format!("{text} cm"),
        _ => format!("{text} in"),
    };
    Ok(Some(Tire { name, read_as: "overall diameter as entered".into(), kind: Kind::Measured, diameter_mm, width_mm: None, rim_mm: None, load_index: None, speed_rating: None }))
}

/// Name, reading, diameter, width and rim in mm.
type FromTable = (String, String, f64, f64, f64);

/// 185R14 and 7.50R16.
fn without_profile(field: &str, shown: &str, width: Number, rim: Number, letter: Option<char>, suffix: &str, notes: &mut Vec<String>) -> Result<FromTable, String> {
    let (rim_mm, rim_text) = rim_size(field, shown, &rim, notes)?;
    let source = "the standard value of EU Directive 92/23/EEC";
    let joined = letter.map_or("-".to_string(), |l| l.to_string());
    let rim_name = rim.text.replace(',', ".");
    let w = width.value;
    // 750R16 is 7.50R16, as on some off-road tires.
    let short_inch = whole(w) && width.text.len() == 3 && INCH_SIZES.iter().any(|(inch, r, _, _)| *r == rim.value && inch * 100.0 == w);
    if within(w, METRIC_WIDTH) && !short_inch {
        let row = FULL_PROFILE.iter().find(|(r, _)| *r == rim.value).and_then(|(_, rows)| rows.iter().find(|(listed, _)| *listed == w));
        let Some((_, listed)) = row.filter(|_| letter == Some('R')) else {
            return Err(format!("{field}: \"{shown}\" has no profile (the number after the slash). Without it only common radial sizes with 10 to 16 inch rims are known, such as 185R14. Write the profile, such as {}/80R{rim_name}, or enter the overall diameter, such as 650 mm.", plain(w)));
        };
        // The table for vans differs in two sizes.
        let diameter = match (w as u32, suffix) {
            (175, "C") if rim.value == 16.0 => 684.0,
            (185, "C") if rim.value == 16.0 => 700.0,
            _ => *listed,
        };
        let name = format!("{}R{rim_name}", plain(w));
        notes.push(format!("{name}{suffix} has no profile in its name. Its diameter is not calculated: {} mm is {source}, close to a profile of 80%.", plain(diameter)));
        return Ok((name, format!("{} mm wide, full profile, {rim_text} rim", plain(w)), diameter, w, rim_mm));
    }
    let inches = if short_inch { w / 100.0 } else { w };
    let fits = |s: &str| INCH_SIZES.iter().find(|(inch, r, kind, _)| *inch == inches && *r == rim.value && *kind == s).map(|row| row.3);
    let width_text = if short_inch { format!("{inches:.2}") } else { width.text.replace(',', ".") };
    // The LT table is the same for radial and diagonal tires.
    let Some(diameter) = fits(suffix).filter(|_| letter == Some('R') || suffix == "LT") else {
        let written: Vec<String> = ["", "C", "LT"].iter().filter(|s| fits(s).is_some()).map(|s| format!("{width_text}R{rim_name}{s}")).collect();
        let hint = if written.is_empty() { String::new() } else { format!(" Known are: {}.", written.join(", ")) };
        return Err(format!("{field}: \"{shown}\" has no profile, and its diameter is not in the built-in table.{hint} Enter the overall diameter from the maker's data sheet, such as 803 mm."));
    };
    if short_inch {
        notes.push(format!("{shown} was read as {width_text}{joined}{rim_name}, a width of {width_text} inches."));
    }
    let name = format!("{width_text}{joined}{rim_name}");
    notes.push(format!("{name}{suffix} has no profile in its name. Its diameter is not calculated: {} mm is {source}; makers differ by some mm.", plain(diameter)));
    Ok((name, format!("{} in wide, {rim_text} rim", plain(inches)), diameter, inches * MM_PER_IN, rim_mm))
}

#[derive(Default)]
struct Rest {
    lt: bool,
    c: bool,
    load_index: Option<u32>,
    speed_rating: Option<char>,
}

/// Load index and speed rating, such as 94W, (94Y) or 120/116S.
fn service(token: &str) -> Option<(u32, Option<char>)> {
    let token = token.trim_start_matches('(').trim_end_matches(')');
    let letter = token.chars().next_back().filter(|c| c.is_ascii_alphabetic());
    if letter.is_some_and(|c| speed_rank(c).is_none()) {
        return None;
    }
    let digits = if letter.is_some() { token.get(..token.len() - 1)? } else { token };
    let mut indexes = digits.split('/').map(|part| {
        let two_or_three = matches!(part.len(), 2 | 3) && part.chars().all(|c| c.is_ascii_digit());
        part.parse::<u32>().ok().filter(|i| two_or_three && (30..=210).contains(i))
    });
    let first = indexes.next()??;
    match (indexes.next(), indexes.next()) {
        (None, _) | (Some(Some(_)), None) => Some((first, letter)),
        _ => None,
    }
}

/// Everything after the rim.
fn read_rest(field: &str, shown: &str, s: &Scanner, notes: &mut Vec<String>) -> Result<Rest, String> {
    let mut found = Rest::default();
    let text: String = s.chars[s.at..].iter().collect();
    let mut ignored = Vec::new();
    let text = text.replace("LT/", "LT ").replace("C/", "C ");
    for (i, token) in text.split([' ', ',', ';']).filter(|t| !t.is_empty()).enumerate() {
        let attached = i == 0 && !text.starts_with([' ', ',', ';']);
        let token = if i == 0 { token.trim_start_matches('/') } else { token };
        let starts_with_digit = token.starts_with(|c: char| c.is_ascii_digit());
        let digits = token.chars().filter(char::is_ascii_digit).count();
        match token {
            "" | "-" => {}
            "LT" => found.lt = true,
            "C" => found.c = !found.lt,
            "VS" | "VS." | "TO" | "AND" | "OR" | "&" | "+" | "->" | "→" | "=>" => {
                return Err(format!("{field}: \"{shown}\" holds more than one size. Enter one size here and the other one in the other field."));
            }
            _ if token.strip_prefix('X').is_some_and(|t| t.is_empty() || t.starts_with(|c: char| c.is_ascii_digit())) => return Err(format!("{field}: a rim width does not belong in \"{shown}\". Enter only the tire size, such as 225/45R17.")),
            _ if service(token).is_some() && !(attached && starts_with_digit) => {
                if let (None, Some((index, letter))) = (found.load_index, service(token)) {
                    found.load_index = Some(index);
                    found.speed_rating = letter;
                }
            }
            // The letter of "94 W". Up to N it is a load range.
            _ if token.len() == 1 && found.load_index.is_some() && found.speed_rating.is_none() && "PQRSTUHVWY".contains(token) => {
                found.speed_rating = token.chars().next();
            }
            // Another size, or a rim such as 8J.
            _ if digits >= 5 || (i == 0 && starts_with_digit && !token.contains("PR") && !token.contains("PLY")) || (attached && digits > 0 && !token.starts_with('(')) || (token.contains('/') && digits > 0) => {
                return Err(format!("{field}: \"{}\" after the size in \"{shown}\" could not be read. Enter one tire size, such as 225/45R17 or 225/45R17 94W.", shorten(token)));
            }
            _ if token.trim_matches(['(', ')']).chars().count() == 1 => {}
            "XL" | "SL" | "LL" | "HL" | "RF" | "RFT" | "TL" | "TT" | "EXTRA" | "LOAD" | "RANGE" | "REINFORCED" | "M+S" | "M/S" | "MS" | "M/C" | "3PMSF" | "STANDARD" => {}
            _ if starts_with_digit && (token.ends_with("PR") || token.ends_with("PLY")) => {}
            _ => ignored.push(token),
        }
    }
    if !ignored.is_empty() {
        notes.push(format!("Not used, after the size: {}.", shorten(&ignored.join(" ").to_lowercase())));
    }
    Ok(found)
}
