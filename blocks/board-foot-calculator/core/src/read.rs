//! Reads the list of boards and the waste. A short list of forms; the rest is refused.
use gizza_ai_number_text::{plain, read, shorten};

use crate::dimension::{dimension, unit, Dimension, Unit};
use crate::{board_feet, MAX_BOARDS, MAX_CHARS, MAX_QUANTITY, MAX_WASTE};

const FORMS: &str = "Write thickness x width x length, for example 2x4x8 (inches, inches, feet), 10 pcs 1x6x8, 5/4 x 8 in x 10 ft, 1x6x96 in or 19 mm x 140 mm x 2.4 m.";

/// Without a unit, more than this is more likely millimetres or a length, in inches.
const MAX_BARE_THICKNESS: f64 = 12.0;
const MAX_BARE_WIDTH: f64 = 24.0;
/// Feet. Longer without a unit is probably inches.
const MAX_BARE_LENGTH: f64 = 24.0;
/// Inches.
const MAX_THICKNESS: f64 = 24.0;
const MAX_WIDTH: f64 = 60.0;
const MAX_LENGTH: f64 = 1200.0;
const MAX_LINEAR: f64 = 1_200_000.0;
/// Characters for one board.
const MAX_LINE: usize = 200;
const MM: f64 = 1.0 / 25.4;
const TINY: f64 = 1e-9;

const PIECES: [&str; 7] = ["pieces", "piece", "boards", "board", "pcs", "pc", "ea"];

/// One line of the list. Sizes in inches.
#[derive(Clone, Debug)]
pub struct Board {
    pub thickness: f64,
    pub width: f64,
    pub length: f64,
    /// None for a total length in linear feet.
    pub quantity: Option<u32>,
    /// Thickness and width as they were entered.
    pub labels: [String; 2],
    pub cross_section_units: [Unit; 2],
    pub length_label: String,
    pub quarters: bool,
}

impl Board {
    /// Of one piece.
    pub fn board_feet(&self) -> f64 {
        board_feet(self.thickness, self.width, self.length)
    }

    pub fn count(&self) -> f64 {
        f64::from(self.quantity.unwrap_or(1))
    }

    /// "2 × 4 in"
    pub fn cross_section(&self) -> String {
        let [t, w] = &self.labels;
        let first = if self.cross_section_units == [Unit::In; 2] { t.strip_suffix(" in").unwrap_or(t) } else { t };
        format!("{first} × {w}")
    }

    /// "2 × 4 in × 8 ft"
    pub fn size(&self) -> String {
        format!("{} × {}", self.cross_section(), self.length_label)
    }
}

/// Things in the list that had no unit, for one note each.
#[derive(Default)]
struct Readings {
    feet: Vec<String>,
    inches: Vec<String>,
    pieces: Vec<String>,
}

/// Takes off harmless wrapping, each kind once: quotes, one mark at the end, the field's name.
pub fn unwrap<'a>(text: &'a str, names: &[&str]) -> &'a str {
    let mut s = text.trim();
    let (mut quotes, mut mark, mut name) = (false, false, false);
    loop {
        let before = s;
        if !quotes {
            for (open, close) in [('"', '"'), ('\'', '\''), ('`', '`'), ('“', '”'), ('«', '»')] {
                // In 2x4x96" and in a list of quoted lines the quotes are not around everything.
                if let Some(inner) = s.strip_prefix(open).and_then(|r| r.strip_suffix(close)).filter(|i| !i.contains([open, close])) {
                    s = inner.trim();
                    quotes = true;
                    break;
                }
            }
        }
        if !mark {
            if let Some(inner) = s.strip_suffix(['.', ',', '?']) {
                s = inner.trim_end();
                mark = true;
            }
        }
        if !name {
            if let Some((left, right)) = s.split_once(':') {
                if names.iter().any(|n| left.trim().eq_ignore_ascii_case(n)) {
                    s = right.trim();
                    name = true;
                }
            }
        }
        if s == before {
            return s;
        }
    }
}

/// Takes off "about" in front, and says if it was there.
pub fn about(s: &str) -> (&str, bool) {
    for word in ["about ", "approx. ", "approx ", "~"] {
        if s.get(..word.len()).is_some_and(|w| w.eq_ignore_ascii_case(word)) {
            return (s.get(word.len()..).unwrap_or("").trim(), true);
        }
    }
    (s, false)
}

/// Typographic quotes, primes, spaces and minus signs as the plain ones.
fn tidy(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\r'))
        .map(|c| match c {
            '’' | '‘' | '′' => '\'',
            '”' | '“' | '″' | '„' => '"',
            '\u{a0}' | '\u{202f}' | '\u{2009}' | '\u{2007}' => ' ',
            '\u{2212}' | '\u{2013}' | '\u{2010}' | '\u{2011}' => '-',
            c => c,
        })
        .collect::<String>()
        .replace("''", "\"")
}

/// 10 or 1,000, without a sign or decimals.
fn quantity(s: &str) -> Result<u32, String> {
    let digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    let mut groups = s.split(',');
    let first = groups.next().unwrap_or("");
    let grouped = s.contains(',') && first.len() <= 3 && groups.all(|g| digits(g) && g.len() == 3);
    let n = (digits(first) && !(first.len() > 1 && first.starts_with('0')) && (grouped || !s.contains(',')))
        .then(|| s.replace(',', "").parse::<u32>().ok())
        .flatten()
        .filter(|n| (1..=MAX_QUANTITY).contains(n));
    n.ok_or_else(|| format!("the quantity \"{}\" is not a whole number from 1 to 100,000", shorten(s, 40)))
}

/// One of the words at the start of the text, with what follows it.
fn piece_word(s: &str) -> Option<&str> {
    PIECES.iter().find_map(|w| {
        let rest = s.get(w.len()..)?;
        (s.get(..w.len())?.eq_ignore_ascii_case(w) && !rest.starts_with(char::is_alphanumeric)).then(|| rest.strip_prefix('.').unwrap_or(rest))
    })
}

fn figures(s: &str) -> (&str, &str) {
    s.split_at(s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).unwrap_or(s.len()))
}

fn skip_of(s: &str) -> &str {
    let s = s.trim_start();
    match s.get(..3) {
        Some(w) if w.eq_ignore_ascii_case("of ") => s.get(3..).unwrap_or("").trim_start(),
        _ => s,
    }
}

/// "10 pcs" in front.
fn head_quantity(s: &str) -> Option<(&str, &str)> {
    let (n, rest) = figures(s);
    if n.is_empty() {
        return None;
    }
    let rest = piece_word(rest.trim_start())?;
    rest.starts_with(char::is_whitespace).then(|| (n, skip_of(rest)))
}

/// "100 lf of" in front.
fn head_linear(s: &str) -> Option<(&str, &str)> {
    let (n, rest) = figures(s);
    let (u, rest) = unit(rest.trim_start())?;
    (!n.is_empty() && u == Unit::LinearFt && rest.starts_with(char::is_whitespace)).then(|| (s.get(..s.len() - rest.len()).unwrap_or(n), skip_of(rest)))
}

/// "8 ft, 10 pcs" or "8 qty 10": the length and the quantity.
fn tail_quantity(s: &str) -> Option<(&str, &str)> {
    let lower = s.to_ascii_lowercase();
    if let Some(at) = lower.rfind("qty") {
        let n = s.get(at + 3..)?.trim_start_matches([':', '=', ' ']);
        let rest = s.get(..at)?;
        let rest = rest.trim_end();
        return Some((rest.strip_suffix(',').unwrap_or(rest), n));
    }
    let word = PIECES.iter().find(|w| lower.ends_with(**w))?;
    let before = s.get(..s.len() - word.len())?.trim_end();
    let start = before.rfind(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).map_or(0, |i| i + before.get(i..).and_then(|r| r.chars().next()).map_or(1, char::len_utf8));
    let (rest, n) = before.split_at(start);
    if n.is_empty() || !(rest.is_empty() || rest.ends_with(char::is_whitespace)) {
        return None;
    }
    let rest = rest.trim_end();
    Some((rest.strip_suffix(',').unwrap_or(rest), n))
}

struct Field<'a> {
    text: &'a str,
    /// As in "8 x10": a space before the x and none after it.
    apart: bool,
}

/// At x, X, ×, * and the word "by".
fn fields(s: &str) -> Vec<Field<'_>> {
    let mut out = Vec::new();
    let (mut start, mut apart, mut skip) = (0, false, 0);
    for (i, c) in s.char_indices() {
        if i < skip {
            continue;
        }
        let (before, here) = s.split_at(i);
        let by = here.get(..2).is_some_and(|w| w.eq_ignore_ascii_case("by"))
            && !before.ends_with(char::is_alphabetic)
            && !here.get(2..).unwrap_or("").starts_with(char::is_alphabetic);
        let len = if by { 2 } else if matches!(c, 'x' | 'X' | '×' | '✕' | '*') { c.len_utf8() } else { continue };
        out.push(Field { text: s[start..i].trim(), apart });
        start = i + len;
        skip = start;
        apart = before.ends_with(char::is_whitespace) && !s[start..].starts_with(char::is_whitespace);
    }
    out.push(Field { text: s[start..].trim(), apart });
    out
}

/// Thickness, width and length as text, and the quantity.
fn parts(s: &str) -> Result<([&str; 3], Option<&str>), String> {
    let (front, rest) = match head_quantity(s) {
        Some((n, rest)) => (Some(n), rest),
        None => (None, s),
    };
    if let Some((linear, rest)) = head_linear(rest) {
        if front.is_some() {
            return Err("a quantity and linear feet together are not clear: it can be the length of each board or of all. Write the total, for example 100 lf of 1x6".into());
        }
        return match fields(rest)[..] {
            [Field { text: t, .. }, Field { text: w, .. }] => Ok(([t, w, linear], None)),
            _ => Err("after linear feet write only thickness x width, for example 100 lf of 1x6".into()),
        };
    }
    let f = fields(rest);
    let twice = || Err("there are two quantities. Write one, for example 10 pcs 1x6x8".into());
    match f[..] {
        [Field { text: t, .. }, Field { text: w, .. }, Field { text: l, .. }] => match (front, tail_quantity(l)) {
            (Some(_), Some(_)) => twice(),
            (_, Some(("", n))) => Err(format!("\"{n}\" is a quantity here, and the length is missing")),
            (front, Some((l, n))) => Ok(([t, w, l], front.or(Some(n)))),
            (front, None) => Ok(([t, w, l], front)),
        },
        [Field { text: t, apart: a, .. }, Field { text: w, apart: b }, Field { text: l, apart: c }, Field { text: n, apart: d }] => {
            let bare = !n.is_empty() && figures(n).1.is_empty();
            let words = matches!(tail_quantity(n), Some(("", _)));
            let long = dimension(l).is_ok_and(|l| matches!(l.unit, Some(Unit::Ft | Unit::M)));
            if words || bare && (long || d && !(a || b || c)) {
                if front.is_some() {
                    return twice();
                }
                return Ok(([t, w, l], Some(figures(n).0)));
            }
            Err("there are four values, and it is not clear which one is the quantity. Write it as in 10 pcs 1x6x8 or 1x6x8 x10, with a space before the last x and none after it".into())
        }
        [_, _] => Err("there are only two sizes, and a board needs a length too. Write for example 2x4x8, or 100 lf of 2x4 for linear feet".into()),
        [_] if s.contains(['\t', ',']) => Err("a table or a list with commas is not read. Write x between the sizes, and one board on each line".into()),
        [_] => Err("this is not thickness x width x length".into()),
        _ => Err("there are more than four values. Put each board on its own line, or write ; between boards".into()),
    }
}

fn limit(name: &str, d: &Dimension, if_bare: Unit, inches: f64, max: f64, limits: &str) -> Result<(), String> {
    let min = if name == "length" { 1.0 } else { MM };
    if inches < min - TINY || inches > max + TINY {
        return Err(format!("the {name} was read as {} and is outside the limits, {limits}", d.shown(if_bare)));
    }
    if let (Some(other), Some(u)) = (d.thousands, d.unit) {
        if other * u.inches() <= max + TINY {
            // With three decimals a zero makes it clear: 1.2340.
            let small = if d.text.split_once('.').is_some_and(|(_, f)| f.len() == 3) { format!("{}0", d.text) } else { d.text.clone() };
            return Err(format!("the point in the {name} can be a decimal mark or separate thousands. Write {small} {1} or {0} {1}", plain(other, 12), u.label()));
        }
    }
    Ok(())
}

fn board(s: &str, readings: &mut Readings) -> Result<Board, String> {
    if s.chars().count() > MAX_LINE {
        return Err("one board has at most 200 characters. Put each board on its own line, or write ; between boards".into());
    }
    if !s.contains(|c: char| c.is_ascii_digit()) {
        return Err("there is no size in it. Leave out headings and remarks".into());
    }
    let ([t, w, l], n) = parts(s)?;
    let read_one = |name: &str, text: &str| if text.is_empty() { Err(format!("the {name} is missing")) } else { dimension(text).map_err(|e| format!("{name}: {e}")) };
    let (t, w, l) = (read_one("thickness", t)?, read_one("width", w)?, read_one("length", l)?);
    if w.quarters || l.quarters {
        return Err("quarters such as 5/4 are a thickness, so they come first. Write for example 5/4 x 6 x 8".into());
    }
    if [&t, &w].iter().any(|d| d.unit == Some(Unit::LinearFt)) {
        return Err("linear feet are a length. Write for example 1x6x100 lf or 100 lf of 1x6".into());
    }
    let linear = l.unit == Some(Unit::LinearFt);
    if linear && n.is_some() {
        return Err("a quantity and linear feet together are not clear: it can be the length of each board or of all. Write the total, for example 1x6x100 lf".into());
    }
    let quantity = match n {
        Some(n) => Some(quantity(n)?),
        None if linear => None,
        None => Some(1),
    };
    if let Some(whole) = t.mixed {
        if whole > 4 {
            return Err(format!("the thickness \"{}\" can be one size or {whole} pieces of a thinner board. Write {whole} pcs in front, or a decimal number such as {} in", t.text, t.text));
        }
    }

    // What a number without a unit means depends on its neighbours.
    let bare = |d: &Dimension| d.unit.is_none() && !d.quarters;
    let odd = |d: &Dimension| d.unit.is_some_and(|u| u.metric() || u == Unit::Ft);
    if (bare(&t) && odd(&w)) || (bare(&w) && odd(&t)) {
        return Err("only one of thickness and width has a unit. Write a unit after each size, for example 19 mm x 140 mm x 2.4 m".into());
    }
    let cross_bare = bare(&t) || bare(&w);
    if l.unit.is_none() {
        let v = &l.text;
        if odd(&t) || odd(&w) {
            return Err(format!("the length {v} has no unit. Write a unit after each size, for example 19 mm x 140 mm x 2.4 m"));
        }
        if l.value > MAX_BARE_LENGTH {
            let feet = if l.value * 12.0 <= MAX_LENGTH { format!("{v} ft for feet") } else { format!("{v} lf for a total in linear feet") };
            return Err(format!("the length {v} has no unit and is probably in inches, because 24 is the most that is read as feet. Write {v} in for inches (that is {} ft), or {feet}", plain(l.value / 12.0, 4)));
        }
    }
    if cross_bare && matches!(l.unit, Some(Unit::Mm | Unit::Cm)) {
        return Err("only the length has a metric unit. Write a unit after each size, for example 19 mm x 140 mm x 2400 mm".into());
    }
    for (name, d, max) in [("thickness", &t, MAX_BARE_THICKNESS), ("width", &w, MAX_BARE_WIDTH)] {
        let max = if l.unit == Some(Unit::M) { MAX_BARE_THICKNESS } else { max };
        if bare(d) && d.value > max {
            return Err(format!("the {name} {0} has no unit and is over {max}, so it may not be inches. Write {0} mm or {0} in, and a unit after each size. The order is thickness x width x length", d.text));
        }
    }

    let (ti, wi, li) = (t.inches(Unit::In), w.inches(Unit::In), l.inches(Unit::Ft));
    limit("thickness", &t, Unit::In, ti, MAX_THICKNESS, "1 mm to 24 in. The order is thickness x width x length")?;
    limit("width", &w, Unit::In, wi, MAX_WIDTH, "1 mm to 60 in. The order is thickness x width x length")?;
    if linear {
        limit("length", &l, Unit::Ft, li, MAX_LINEAR, "1 in to 100,000 linear ft")?;
    } else {
        limit("length", &l, Unit::Ft, li, MAX_LENGTH, "1 in to 100 ft for one board. For a total length write for example 250 lf")?;
    }
    let result = Board {
        thickness: ti,
        width: wi,
        length: li,
        quantity,
        labels: [t.shown(Unit::In), w.shown(Unit::In)],
        cross_section_units: [t.unit.unwrap_or(Unit::In), w.unit.unwrap_or(Unit::In)],
        length_label: l.shown(Unit::Ft),
        quarters: t.quarters,
    };
    // The usual 2x4x8 needs no note: yards sell even lengths from 6 to 16 ft.
    let usual = (6.0..=16.0).contains(&l.value) && l.value % 2.0 == 0.0;
    if l.unit.is_none() && !(usual && t.unit.is_none() && w.unit.is_none()) {
        readings.feet.push(result.size());
    }
    if cross_bare && l.unit == Some(Unit::M) {
        readings.inches.push(result.size());
    }
    if t.mixed.is_some_and(|whole| whole > 1) {
        readings.pieces.push(result.size());
    }
    Ok(result)
}

pub fn boards(text: &str, notes: &mut Vec<String>) -> Result<Vec<Board>, String> {
    if text.trim().is_empty() {
        return Err(format!("boards is missing. {FORMS}"));
    }
    if text.chars().count() > MAX_CHARS {
        return Err("boards: the text is longer than 20,000 characters. Split the list.".into());
    }
    let names = ["boards", "board", "lumber", "size", "sizes"];
    let text = tidy(text);
    let (all, inexact) = about(unwrap(&text, &names));
    let entries: Vec<&str> = all
        .split(['\n', ';'])
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .map(|e| ["- ", "* ", "• "].iter().find_map(|b| e.strip_prefix(b)).unwrap_or(e))
        .map(|e| unwrap(e, &names))
        .collect();
    if entries.is_empty() {
        return Err(format!("boards: there is no size in \"{}\". {FORMS}", shorten(text.trim(), 40)));
    }
    if entries.len() > MAX_BOARDS {
        return Err(format!("boards: the list has {} lines, and 500 is the most. Split the list, or write equal boards as one line, such as 10 pcs 2x4x8.", entries.len()));
    }
    let mut readings = Readings::default();
    let mut found = Vec::new();
    let mut errors = Vec::new();
    for (i, entry) in entries.iter().enumerate() {
        match board(entry, &mut readings) {
            Ok(b) => found.push(b),
            Err(e) => {
                let place = if entries.len() > 1 { format!("Board {} of {}, ", i + 1, entries.len()) } else { String::new() };
                errors.push(format!("{place}\"{}\": {e}.", shorten(entry, 60)));
            }
        }
    }
    if !errors.is_empty() {
        let more = if errors.len() > 3 { format!(" {} more boards could not be read.", errors.len() - 3) } else { String::new() };
        errors.truncate(3);
        return Err(format!("boards: {}{more} {FORMS}", errors.join(" ")));
    }
    if inexact {
        notes.push("\"about\" was left out: the result is for exactly the sizes shown.".into());
    }
    if !readings.feet.is_empty() {
        notes.push(format!("A length without a unit was read as feet: {}. For inches write in after it, such as 20 in.", crate::report::size_list(&readings.feet)));
    }
    if !readings.inches.is_empty() {
        notes.push(format!("A thickness or width without a unit was read as inches, although the length is in metres: {}. Otherwise write mm or cm after each size.", crate::report::size_list(&readings.inches)));
    }
    if !readings.pieces.is_empty() {
        notes.push(format!("A whole number and a fraction were read as one thickness, not as a quantity: {}. For a quantity write pcs after it, such as 3 pcs 3/4 x 6 x 8.", crate::report::size_list(&readings.pieces)));
    }
    Ok(found)
}

/// In percent; 0 if it is not given.
pub fn waste(text: &str) -> Result<f64, String> {
    const HOW: &str = "Write a percentage from 0 to 100, for example 10 for 10% more wood.";
    let s = unwrap(text, &["waste", "waste percent", "waste_percent"]);
    if text.trim().is_empty() {
        return Ok(0.0);
    }
    let wrong = || format!("waste_percent: \"{}\" could not be read as one percentage. {HOW}", shorten(text.trim(), 40));
    let digits = s.strip_suffix('%').unwrap_or(s).trim_end();
    if digits.is_empty() || !figures(digits).1.is_empty() || digits.split_once(',').is_some_and(|(_, d)| d.len() > 2) {
        return Err(wrong());
    }
    let v = read(digits).ok().and_then(|n| n.to_f64().ok()).ok_or_else(wrong)?;
    if v > 0.0 && v < 1.0 {
        return Err(format!("waste_percent: {0} would be {0}%, less than 1%. Write 10 for 10%, or leave it out for no waste.", plain(v, 12)));
    }
    if v > MAX_WASTE {
        return Err(format!("waste_percent: {} is over 100. {HOW}", plain(v, 12)));
    }
    Ok(v)
}
