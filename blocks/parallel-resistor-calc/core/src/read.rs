//! Reads the list and the target. Only the documented forms are accepted; text with two
//! plausible readings is refused, or read the usual way with a note.
use crate::show::{amount, fraction, ten};
use crate::{Component, Connection};
use gizza_ai_number_text::shorten;
use num_rational::BigRational;
use num_traits::Zero;

/// Of the whole list.
pub const MAX_CHARS: usize = 2000;
pub const MAX_PARTS: usize = 50;
/// Of one value.
pub const MAX_VALUE_CHARS: usize = 30;
const MAX_DIGITS: usize = 12;

/// Notes on values, collected so that fifty values do not give fifty notes.
#[derive(Default)]
struct Seen {
    small_m: Vec<String>,
    chip_code: Vec<String>,
    point: Vec<String>,
}

struct Value {
    size: BigRational,
    /// Only digits, so it was read in Ω.
    bare: bool,
    /// Has a prefix such as k.
    prefixed: bool,
    /// The unit is written in full or after a space: "47 kΩ", but not "47k".
    full_unit: bool,
}

fn examples(component: Component) -> &'static str {
    match component {
        Component::Resistor => "470, 4.7k, 4k7, 4R7, 1 MΩ or 10 mΩ",
        Component::Capacitor => "100n, 4.7 µF, 4u7 or 220 pF",
        Component::Inductor => "10 mH, 4.7 µH, 4u7 or 100n",
    }
}

/// Without invisible characters, a pair of quotes, one mark at the end, or the name of the field in front.
fn unwrap(text: &str, names: &[&str]) -> String {
    let text: String = text
        .chars()
        .filter(|c| !matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{2060}'))
        .map(|c| match c {
            '\u{a0}' | '\u{202f}' | '\u{2009}' | '\u{2007}' | '\t' => ' ',
            'μ' => 'µ',
            '\u{2126}' => 'Ω',
            '\r' => '\n',
            c => c,
        })
        .collect();
    let mut text = text.trim();
    for (open, close) in [('"', '"'), ('\'', '\''), ('“', '”'), ('`', '`')] {
        if let Some(inner) = text.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
            text = inner.trim();
            break;
        }
    }
    if let Some((name, rest)) = text.split_once(':') {
        if names.contains(&name.trim().to_lowercase().as_str()) {
            text = rest.trim();
        }
    }
    text.strip_suffix(['.', '?', ',']).unwrap_or(text).trim().to_string()
}

/// The target, and whether it has a prefix such as k.
pub fn target(text: &str, component: Component, notes: &mut Vec<String>) -> Result<Option<(BigRational, bool)>, String> {
    if text.chars().nth(100).is_some() {
        return Err(format!("Target: enter one value, such as {}.", examples(component)));
    }
    let text = unwrap(text, &["target", "target total"]);
    if text.is_empty() || text.eq_ignore_ascii_case("none") {
        return Ok(None);
    }
    exponent(&text).map_err(|e| format!("Target: {e}"))?;
    if text.contains([',', ';', '\n', '|', '+', '∥']) {
        return Err(format!("Target: \"{}\" is not one value. Use a point for decimals and no other marks, such as {}.", shorten(&text, 40), examples(component)));
    }
    let mut seen = Seen::default();
    let v = value(&text, component, &mut seen).map_err(|e| format!("Target: {e}"))?;
    if v.size.is_zero() {
        return Err(format!("Target: it must be above 0 {}.", component.unit()));
    }
    seen.write(component, notes);
    if v.bare {
        notes.push(format!("The target has no unit and was read as {}.", amount(&v.size, component, 12).0));
    }
    Ok(Some((v.size, v.prefixed)))
}

/// E is an exponent in some countries and means ohm in others. This runs on the whole text,
/// because the + in 1e+3 would split it.
fn exponent(text: &str) -> Result<(), String> {
    let chars: Vec<char> = text.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        let after_digit = i > 0 && (chars[i - 1].is_ascii_digit() || chars[i - 1] == '.');
        let word = chars.get(i + 1).is_some_and(|c| c.is_alphabetic());
        if matches!(c, 'e' | 'E') && after_digit && !word {
            let start = chars[..i].iter().rposition(|c| !c.is_ascii_digit() && *c != '.').map_or(0, |p| p + 1);
            let end = (i + 1..chars.len()).find(|j| !(chars[*j].is_ascii_digit() || *j == i + 1 && matches!(chars[*j], '+' | '-'))).unwrap_or(chars.len());
            let shown: String = chars[start..end].iter().collect();
            return Err(format!("\"{}\" contains an E, which is an exponent in some countries and means ohm in others. Write the number in full or with a prefix, such as 1000 or 1k, 4R7 or 4.7, and 100.", shorten(&shown, 40)));
        }
    }
    Ok(())
}

/// A comma between two digits, without a space: "100,220" is a list, "1,500" and "4,7k" can be one value.
fn tight_commas(text: &str, component: Component, strict: bool, notes: &mut Vec<String>) -> Result<(), String> {
    let chars: Vec<char> = text.chars().collect();
    let digit = |i: usize| chars.get(i).is_some_and(char::is_ascii_digit);
    let tight: Vec<usize> = (1..chars.len()).filter(|&i| chars[i] == ',' && digit(i - 1) && digit(i + 1)).collect();
    // With another separator next to it, the comma probably belongs to a number.
    let other = (0..chars.len()).any(|i| matches!(chars[i], ';' | '\n' | '|' | '+' | '∥') || chars[i] == ',' && (chars.get(i + 1) == Some(&' ') || i > 0 && chars[i - 1] == ' '));
    let mut first = None;
    for i in tight {
        // What belongs to the values on both sides
        let start = (0..i).rev().find(|&j| !(chars[j].is_alphanumeric() || chars[j] == '.')).map_or(0, |j| j + 1);
        let end = (i + 1..chars.len()).find(|&j| !digit(j)).unwrap_or(chars.len());
        let before = &chars[start..i];
        let after = &chars[i + 1..end];
        let next = chars[end..].iter().find(|c| **c != ' ').copied();
        // 4k7,10k: the first value cannot go on after the comma. 1.500,25 can.
        let whole = before.iter().all(char::is_ascii_digit);
        let pointed = before.iter().rposition(|c| *c == '.').is_some_and(|p| before.len() - p == 4 && p <= 3 && before.iter().filter(|c| c.is_alphabetic()).count() == 0);
        if !whole && !pointed {
            continue;
        }
        // 10,4k7: the second value has its own decimals. So has 100,4.7k, but not 1,500.5.
        let own = chars.get(end).is_some_and(|c| (c.is_alphabetic() && digit(end + 1)) || (*c == '.' && after.len() != 3));
        let unit = next.is_some_and(char::is_alphabetic);
        let thousands = after.len() == 3 && (before.len() == 1 || next == Some('.') || before.len() == 2 && after[1..] == ['0', '0']);
        if strict || other || pointed || after[0] == '0' || before[0] == '0' || (!own && (unit || thousands)) {
            let stop = (end..chars.len()).find(|&j| !(chars[j].is_alphanumeric() || chars[j] == '.')).unwrap_or(chars.len());
            let shown: String = chars[start..stop].iter().collect();
            return Err(format!(
                "\"{}\" has a comma between digits, which can be a decimal comma, a thousands separator or the end of a value. Use a point for decimals, no thousands separators, and a comma with a space between values, such as {}.",
                shorten(&shown, 40),
                ["4.7k, 1500, 220", "4.7 µF, 1500 nF, 220 nF", "4.7 mH, 1500 µH, 220 µH"][component as usize]
            ));
        }
        // 100,4.7k has one reading.
        if own {
            continue;
        }
        first.get_or_insert_with(|| (before.iter().collect::<String>(), after.iter().collect::<String>()));
    }
    if let Some((a, b)) = first {
        notes.push(format!("Commas separate the values, so \"{a},{b}\" was read as two values, {a} and {b}. For decimals use a point."));
    }
    Ok(())
}

pub fn list(text: &str, component: Component, connection: Connection, target_prefix: Option<bool>, notes: &mut Vec<String>) -> Result<Vec<BigRational>, String> {
    let kind = component.name();
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("Values: the list is longer than {MAX_CHARS} characters. Enter at most {MAX_PARTS} values."));
    }
    let text = unwrap(text, &["values", "value", &format!("{kind}s"), kind]);
    exponent(&text).map_err(|e| format!("Values: {e}"))?;
    let text = text.replace("//", "||").replace('∥', "||");
    let (plus, bars) = (text.contains('+'), text.contains("||"));
    match (plus, bars, connection) {
        (true, true, _) => return Err("Values: the list has both + (series) and || (parallel). Mixed circuits are not supported: calculate one group first, then enter its total as a value.".into()),
        (true, _, Connection::Parallel) => return Err("Values: + stands for series, but the connection is parallel. Choose series, or write commas: 100, 220.".replace("100, 220", sample(component))),
        (_, true, Connection::Series) => return Err("Values: || stands for parallel, but the connection is series. Choose parallel, or write commas: 100, 220.".replace("100, 220", sample(component))),
        _ => {}
    }
    tight_commas(&text, component, target_prefix.is_some(), notes).map_err(|e| format!("Values: {e}"))?;

    let mut pieces: Vec<&str> = Vec::new();
    for line in text.split('\n').map(str::trim).filter(|l| !l.is_empty()) {
        // "100," at the end of a line
        let line = line.strip_suffix([',', ';']).unwrap_or(line);
        for part in line.split([',', ';', '+']).flat_map(|p| p.split("||")) {
            pieces.push(part.trim());
        }
    }
    if pieces.len() > MAX_PARTS {
        return Err(format!("Values: there are {} values. At most {MAX_PARTS} are possible.", pieces.len()));
    }
    let mut seen = Seen::default();
    let mut values = Vec::new();
    for (i, piece) in pieces.iter().enumerate() {
        if piece.is_empty() {
            return Err(format!("Values: value {} is empty. Write one separator between two values, such as {}.", i + 1, sample(component)));
        }
        values.push(value(piece, component, &mut seen).map_err(|e| format!("Value {}: {e}", i + 1))?);
    }

    // "10, 22, 47 kΩ": is the unit for all of them?
    let bare: Vec<&str> = pieces.iter().zip(&values).filter(|(_, v)| v.bare && !v.size.is_zero()).map(|(p, _)| *p).collect();
    if let (Some(example), Some((last, v))) = (bare.first(), pieces.iter().zip(&values).rev().find(|(_, v)| v.prefixed)) {
        let ends = values.last().is_some_and(|l| l.prefixed) && values.iter().filter(|v| v.prefixed).count() == 1;
        if ends && v.full_unit {
            return Err(format!("Values: {example} has no unit and \"{last}\" has one, so it is not clear if that unit is for all values. Write a unit behind each value: {example} Ω, or {example} with the other unit."));
        }
        notes.push(format!("{} without a unit: read in Ω, although \"{last}\" has a prefix. Write for example {example}k for kΩ.", some(&bare)));
    }
    if target_prefix == Some(true) && !bare.is_empty() && !values.iter().any(|v| v.prefixed) {
        notes.push(format!("{} without a unit: read in Ω, although the target has a prefix. Write for example {}k for kΩ.", some(&bare), bare[0]));
    }
    seen.write(component, notes);
    Ok(values.into_iter().map(|v| v.size).collect())
}

fn sample(component: Component) -> &'static str {
    ["100, 220", "10 µF, 22 µF", "10 mH, 22 mH"][component as usize]
}

/// At most three of them.
fn some<S: AsRef<str>>(items: &[S]) -> String {
    let mut names: Vec<&str> = Vec::new();
    for item in items {
        if !names.contains(&item.as_ref()) {
            names.push(item.as_ref());
        }
    }
    let more = names.len().saturating_sub(3);
    names.truncate(3);
    let text = names.join(", ");
    if more > 0 { format!("{text} and {more} more") } else { text }
}

impl Seen {
    fn write(&self, component: Component, notes: &mut Vec<String>) {
        if !self.small_m.is_empty() {
            let (read, other) = match component {
                Component::Resistor => ("milliohms", "For megohms write a capital M"),
                _ => ("millifarads, 1000 µF each", "For microfarads write µF or uF"),
            };
            notes.push(format!("Small m is milli: {} read as {read}. {other}.", some(&self.small_m)));
        }
        if !self.chip_code.is_empty() {
            notes.push(format!("Read as plain ohms: {}. Printed on a chip resistor this would be a code: 472 is 4.7 kΩ there.", some(&self.chip_code)));
        }
        if !self.point.is_empty() {
            notes.push(format!("The point is the decimal mark: {}. For thousands leave it out.", some(&self.point)));
        }
    }
}

/// The power of ten of a unit, without spaces, and whether it has a prefix.
fn unit(text: &str, component: Component) -> Option<(i32, bool)> {
    let text = text.replace('Ω', "ohm");
    let lower = text.to_lowercase();
    let small = text.starts_with('m');
    Some(match component {
        Component::Resistor => {
            if lower == "r" {
                return Some((0, false));
            }
            let prefix = lower.strip_suffix("ohms").or_else(|| lower.strip_suffix("ohm")).unwrap_or(&lower);
            match prefix {
                "" => (0, false),
                "k" | "kil" | "kilo" => (3, true),
                "meg" | "mega" => (6, true),
                "m" if !small => (6, true),
                "m" | "milli" => (-3, true),
                "gig" | "giga" => (9, true),
                "g" if text.starts_with('G') => (9, true),
                "µ" | "u" | "micro" if lower != prefix => (-6, true),
                _ => return None,
            }
        }
        _ => {
            let words: [&str; 3] = if component == Component::Capacitor { ["farads", "farad", "f"] } else { ["henries", "henry", "h"] };
            let prefix = words.iter().find_map(|w| lower.strip_suffix(w)).unwrap_or(&lower);
            match prefix {
                "" if !lower.is_empty() => (0, false),
                "m" if small => (-3, true),
                "milli" => (-3, true),
                "µ" | "u" | "micro" => (-6, true),
                "n" | "nano" => (-9, true),
                "p" | "pico" => (-12, true),
                _ => return None,
            }
        }
    })
}

/// A number, and a unit or a letter at the place of the decimal point.
fn value(text: &str, component: Component, seen: &mut Seen) -> Result<Value, String> {
    let shown = shorten(text, 40);
    let use_one = format!("Write for example {}.", examples(component));
    if text.starts_with(['-', '−', '–']) {
        return Err(format!("\"{shown}\" is negative. The value of {} {} is never below 0.", component.article(), component.name()));
    }
    if text.chars().nth(MAX_VALUE_CHARS).is_some() {
        return Err(format!("\"{shown}\" is longer than {MAX_VALUE_CHARS} characters. {use_one}"));
    }
    let end = text.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(text.len());
    let (digits, rest) = text.split_at(end);
    if !digits.bytes().any(|b| b.is_ascii_digit()) {
        let mut chars = text.chars();
        let code = chars.next().is_some_and(char::is_alphabetic) && chars.next().is_some_and(|c| c.is_ascii_digit());
        return Err(match code {
            true => format!("\"{shown}\" starts with a letter. That can be the name of a part, or a code such as R47 for 0.47 Ω. Leave names out, and write a value with a digit in front, such as {}.", ["0.47 or 0R47", "470n or 0.47 µF", "470n or 0.47 µH"][component as usize]),
            false => format!("\"{shown}\" is not a value. {use_one}"),
        });
    }
    if digits.matches('.').count() > 1 || digits.ends_with('.') {
        return Err(format!("\"{shown}\" is not a number. Use one point for decimals and no other marks, such as 4.7 or 1500."));
    }

    // "1 100" and "4k7 10k", but "3 x 100" and "100 5%" get another message below.
    let mut words = text.split(' ').filter(|w| !w.is_empty());
    if words.clone().skip(1).any(|w| w.starts_with(|c: char| c.is_ascii_digit())) && words.all(|w| w != "x" && w.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '|')) {
        return Err(format!("\"{shown}\" has a space between numbers. Write a comma between two values, such as {}, and no spaces inside a number.", sample(component)));
    }

    // 4k7 is 4.7k
    let mut after = rest.chars();
    let letter = after.next().filter(|_| after.as_str().starts_with(|c: char| c.is_ascii_digit()));
    let (number, tail) = match letter {
        Some(letter) if letter.is_alphabetic() => {
            let more = after.as_str();
            let (decimals, tail) = more.split_at(more.find(|c: char| !c.is_ascii_digit()).unwrap_or(more.len()));
            let tail: String = tail.chars().filter(|c| *c != ' ').collect();
            let whole = match component {
                Component::Resistor => ["", "ohm", "ohms", "Ω"].iter().any(|u| tail.eq_ignore_ascii_case(u)),
                Component::Capacitor => tail.is_empty() || tail == "F",
                Component::Inductor => tail.is_empty() || tail == "H",
            };
            if digits.contains('.') || !whole {
                return Err(format!("\"{shown}\" has more after the letter than decimals. In 4k7 the letter stands at the place of the decimal point, and nothing but the unit follows. {use_one}"));
            }
            (format!("{digits}.{decimals}"), letter.to_string())
        }
        _ => (digits.to_string(), rest.to_string()),
    };
    let name: String = tail.chars().filter(|c| *c != ' ').collect();
    let (power, prefixed) = match unit(&name, component) {
        // F and H do not stand for a decimal point.
        Some((0, _)) if letter.is_some() && component != Component::Resistor => return Err(bad_unit(&shown, digits, &name, component)),
        Some(found) => found,
        None => return Err(bad_unit(&shown, digits, tail.trim(), component)),
    };
    let significant = number.trim_start_matches(['0', '.']).bytes().filter(u8::is_ascii_digit).count();
    if significant > MAX_DIGITS {
        return Err(format!("\"{shown}\" has more than {MAX_DIGITS} digits. Round it, or use a prefix. {use_one}"));
    }
    let read = gizza_ai_number_text::read(&number)?;
    let size = fraction(&read.plain).ok_or_else(|| format!("\"{shown}\" is not a number. {use_one}"))? * ten(power);
    let (low, high, range) = component.range();
    if size.is_zero() {
        if component == Component::Capacitor {
            return Err(format!("\"{shown}\" is 0, but a capacitor has a value above 0. {use_one}"));
        }
    } else if size < ten(low) || size > ten(high) {
        return Err(format!("\"{shown}\" is out of range. Values from {range} are possible."));
    }

    if component != Component::Inductor && power == -3 && !name.to_lowercase().starts_with("milli") {
        seen.small_m.push(shown.clone());
    }
    let b = number.as_bytes();
    // Two digits of the E24 series and a number of zeros
    if component == Component::Resistor && name.is_empty() && b.len() == 3 && (b'1'..=b'6').contains(&b[2]) {
        const E24: [&str; 24] = ["10", "11", "12", "13", "15", "16", "18", "20", "22", "24", "27", "30", "33", "36", "39", "43", "47", "51", "56", "62", "68", "75", "82", "91"];
        if E24.contains(&&number[..2]) {
            seen.chip_code.push(number.clone());
        }
    }
    // 1.500 can be a thousands separator. In 6.875 that is unlikely.
    if let (None, Some(other), true) = (letter, &read.alternative, number.ends_with('0')) {
        seen.point.push(format!("{number} is {}, not {other}", gizza_ai_number_text::plain(read.to_f64()?, MAX_DIGITS)));
    }
    Ok(Value { size, bare: name.is_empty(), prefixed, full_unit: prefixed && letter.is_none() && (name.chars().count() > 1 || rest.starts_with(' ')) })
}

/// What is wrong with the text after the number.
fn bad_unit(shown: &str, digits: &str, name: &str, component: Component) -> String {
    let use_one = format!("Write for example {}.", examples(component));
    let lower = name.to_lowercase();
    if name.is_empty() {
        let code = match component {
            Component::Capacitor => "A number such as 104 on a capacitor is a code: 104 is 100 nF, and the capacitor code decoder reads the others. ",
            _ => "A number such as 101 on an inductor is a code: 101 is 100 µH. ",
        };
        return format!("\"{shown}\" has no unit. {code}{use_one}");
    }
    if name.contains(['%', '±']) {
        return format!("\"{shown}\" has a tolerance, which is not used here. Enter only the value. {use_one}");
    }
    if lower.starts_with(['x', '×', '*']) {
        return format!("\"{shown}\" is a calculation. Write each value in full, also if they are equal, such as {}.", ["100, 100, 100", "10 µF, 10 µF, 10 µF", "10 mH, 10 mH, 10 mH"][component as usize]);
    }
    let fits = |other: Component| unit(&name.replace(' ', ""), other).is_some();
    for other in [Component::Resistor, Component::Capacitor, Component::Inductor] {
        let own = match other {
            Component::Resistor => lower.starts_with(['k', 'r']) || lower.contains('Ω') || lower.contains('ω') || lower.ends_with("ohm") || lower.ends_with("ohms"),
            Component::Capacitor => lower.ends_with('f') || lower.ends_with("farad") || lower.ends_with("farads"),
            Component::Inductor => lower.ends_with('h') || lower.ends_with("henry") || lower.ends_with("henries"),
        };
        if other != component && own && fits(other) {
            let marking = if lower == "r" && !shown.ends_with(['r', 'R']) { format!(" A marking such as 4R7 on {} is {}.", ["", "a capacitor", "an inductor"][component as usize], ["", "4.7 pF: write 4p7", "4.7 µH: write 4u7"][component as usize]) } else { String::new() };
            return format!("\"{shown}\" is the value of {} {}, but the component is {}. Choose {}, or change the value.{marking}", other.article(), other.name(), component.name(), other.name());
        }
    }
    if component == Component::Resistor && ["u", "µ", "n", "p"].contains(&lower.as_str()) {
        return format!("\"{shown}\" looks like a capacitor or an inductor, but the component is resistor. Choose the component, or change the value.");
    }
    if component != Component::Resistor && ["m", "mf", "mfd", "mh"].contains(&lower.as_str()) {
        let (micro, milli) = if component == Component::Capacitor { ("µF", "mF") } else { ("µH", "mH") };
        return format!("\"{shown}\": \"{}\" can be micro, milli or mega. Write {digits} {micro} or {digits} {milli}.", shorten(name, 20));
    }
    format!("\"{shown}\": \"{}\" is not a unit for {} {}. Only a unit may follow the number. {use_one}", shorten(name, 20), component.article(), component.name())
}
