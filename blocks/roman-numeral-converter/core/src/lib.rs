//! roman-numeral-converter core: Roman numerals to integers and back, shared by
//! the chat skill block and the web page. No wafer or wasm-bindgen dependencies.
//!
//! Numerals are read one decimal place at a time. Each place is a standard pair
//! (IV, IX, XL, ...) or an optional five followed by up to four ones, so the
//! additive forms found on clocks and buildings (IIII, MDCCCCX) are read too.
//! Everything else has no agreed value and is rejected.

/// The largest number that can be written with an overline.
pub const MAX_NUMBER: u32 = 3_999_999;
/// Longest accepted input, in characters.
pub const MAX_CHARS: usize = 10_000;
/// From this number on, the thousands are written with an overline.
const FIRST_OVERLINED: u32 = 4_000;
const OVERLINE: char = '\u{305}';
const NO_ZERO: &str = "There is no Roman numeral for 0. Enter a whole number from 1 to 3999999.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notation {
    /// A combining overline (U+0305) after each letter.
    Overline,
    /// An underscore before each letter, for plain ASCII text.
    Underscore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    pub notation: Notation,
    pub lowercase: bool,
}

impl Style {
    /// Blank means the default.
    pub fn new(large_numbers: &str, letter_case: &str) -> Result<Style, String> {
        let notation = match large_numbers.trim() {
            "" | "overline" => Notation::Overline,
            "underscore" => Notation::Underscore,
            other => return Err(format!("large_numbers must be overline or underscore, not {}.", quote(other))),
        };
        let lowercase = match letter_case.trim() {
            "" | "upper" => false,
            "lower" => true,
            other => return Err(format!("letter_case must be upper or lower, not {}.", quote(other))),
        };
        Ok(Style { notation, lowercase })
    }
}

/// One letter of a numeral. An overlined letter counts a thousand times.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Symbol {
    letter: char,
    over: bool,
}

impl Symbol {
    fn value(self) -> u32 {
        let base = match self.letter {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            'D' => 500,
            _ => 1000,
        };
        if self.over {
            base * 1000
        } else {
            base
        }
    }
}

/// One converted value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conversion {
    /// The value as it was entered.
    pub input: String,
    pub number: u32,
    /// The standard numeral for `number`.
    pub roman: String,
    /// Set if the entered numeral is not the standard one.
    pub note: Option<String>,
    /// The entered numeral in the chosen style; None if a number was entered.
    read_as: Option<String>,
}

/// Converts every value in `text`. Values are separated by commas, semicolons,
/// tabs or line breaks; digits become numerals and numerals become numbers.
pub fn convert(text: &str, style: Style) -> Result<Vec<Conversion>, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The input is longer than {MAX_CHARS} characters. Split it into smaller parts."));
    }
    let text: String = text.chars().map(narrow).collect();
    let mut items = Vec::new();
    for segment in text.split(['\n', '\r', '\t', ';']) {
        let pieces: Vec<&str> = segment.split(',').collect();
        for pair in pieces.windows(2) {
            check_thousands_separator(pair[0], pair[1])?;
        }
        items.extend(pieces.into_iter().map(trim).filter(|item| !item.is_empty()));
    }
    if items.is_empty() {
        return Err("Enter a number such as 2026 or a Roman numeral such as MMXXVI.".into());
    }
    let several = items.len() > 1;
    let one = |(i, item): (usize, &&str)| {
        convert_one(item, style).map_err(|e| if several { format!("Value {}: {e}", i + 1) } else { e })
    };
    items.iter().enumerate().map(one).collect()
}

fn convert_one(item: &str, style: Style) -> Result<Conversion, String> {
    if item.chars().any(char::is_whitespace) {
        return Err(format!(
            "{} has a space in it. Write each number or numeral without spaces, and separate several values with commas or new lines.",
            quote(item)
        ));
    }
    let input = item.to_string();
    if item.chars().any(|c| c.is_numeric() && !is_roman_character(c)) {
        let number = parse_number(item)?;
        return Ok(Conversion { input, number, roman: render(&numeral(number), style), note: None, read_as: None });
    }
    let symbols = parse_symbols(item)?;
    let number = evaluate(&symbols)?;
    let standard = numeral(number);
    let roman = render(&standard, style);
    let read_as = render(&symbols, style);
    let note = (symbols != standard)
        .then(|| format!("{read_as} is not the standard form. The standard form of {number} is {roman}."));
    Ok(Conversion { input, number, roman, note, read_as: Some(read_as) })
}

/// The result as text for the page.
pub fn report(results: &[Conversion], style: Style) -> String {
    let line = |c: &Conversion| match &c.read_as {
        Some(entered) => format!("{entered} = {}", c.number),
        None => format!("{} = {}", c.number, c.roman),
    };
    let [c] = results else {
        let lines = results.iter().map(|c| match &c.note {
            Some(note) => format!("{}\n  Note: {note}", line(c)),
            None => line(c),
        });
        return lines.collect::<Vec<_>>().join("\n");
    };
    // The answer comes first, on a line of its own, so that it is easy to copy.
    let (question, answer) = match &c.read_as {
        Some(entered) => (entered.clone(), c.number.to_string()),
        None => (c.number.to_string(), c.roman.clone()),
    };
    match &c.note {
        Some(note) => format!("{answer}\n\nNote: {note}"),
        None => format!("{answer}\n\n{question} = {}", breakdown(c.number, style)),
    }
}

/// "M (1000) + CM (900) + XC (90) + IV (4)"
fn breakdown(number: u32, style: Style) -> String {
    let mut parts = Vec::new();
    let mut unit = 1_000_000;
    while unit > 0 {
        let part = number / unit % 10 * unit;
        if part > 0 {
            // 1000 is M in 1994, but I with an overline in 6000.
            let symbols = if number >= FIRST_OVERLINED { split_thousands(part) } else { plain(part, false) };
            parts.push(format!("{} ({part})", render(&symbols, style)));
        }
        unit /= 10;
    }
    parts.join(" + ")
}

/// Full-width characters, as typed with an East Asian keyboard, to ASCII.
fn narrow(c: char) -> char {
    match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        _ => c,
    }
}

fn trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || matches!(c, '\u{FEFF}' | '\u{200B}'))
}

/// The value for an error message, shortened if it is long.
fn quote(s: &str) -> String {
    let mut short: String = s.chars().take(40).collect();
    if short.len() < s.len() {
        short.push('…');
    }
    format!("{short:?}")
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// "1,994" can be 1994, or 1 and 994.
fn check_thousands_separator(left: &str, right: &str) -> Result<(), String> {
    let (left, right) = (left.trim_start(), right.trim_end());
    if all_digits(left) && all_digits(right) && left.len() <= 3 && right.len() == 3 {
        return Err(format!(
            "\"{left},{right}\" could be one number or two. Write {left}{right} for one number, or \"{left}, {right}\" with a space after the comma for two."
        ));
    }
    Ok(())
}

fn parse_number(item: &str) -> Result<u32, String> {
    let q = quote(item);
    if all_digits(item) {
        let significant = item.trim_start_matches('0');
        if significant.is_empty() {
            return Err(NO_ZERO.into());
        }
        return match significant.parse::<u32>() {
            Ok(n) if n <= MAX_NUMBER => Ok(n),
            _ => Err(format!("{q} is too large. The largest number that can be converted is {MAX_NUMBER}.")),
        };
    }
    if item.strip_prefix(['-', '−', '–']).is_some_and(all_digits) {
        return Err(format!("{q} is negative. Only whole numbers from 1 to {MAX_NUMBER} can be converted."));
    }
    let parts: Vec<&str> = item.split(['/', '-', '.']).collect();
    // 1.234.567 is a number with thousands separators.
    let grouped = item.contains('.') && parts.iter().skip(1).all(|p| p.len() == 3);
    if parts.len() == 3 && parts.iter().all(|p| all_digits(p)) && !grouped {
        return Err(format!("{q} looks like a date. Enter its parts as separate values, for example 22, 12, 2026."));
    }
    if item.chars().any(|c| c.is_ascii_alphabetic()) {
        return Err(format!("{q} mixes digits and letters. Enter a number such as 2026 or a Roman numeral such as MMXXVI."));
    }
    Err(format!(
        "{q} is not a whole number written only with the digits 0 to 9. Leave out signs, fractions, decimals and thousands separators: write 1994."
    ))
}

/// The Unicode characters that stand for a whole numeral or a large number.
fn single_character(c: char) -> Option<&'static str> {
    const SMALL: [&str; 16] =
        ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "L", "C", "D", "M"];
    match c {
        // Capital letters, then the same in lower case.
        '\u{2160}'..='\u{217F}' => SMALL.get((c as usize - 0x2160) % 16).copied(),
        'ↀ' => Some("M"),
        'ↁ' => Some("_V"),
        'ↂ' => Some("_X"),
        'ↇ' => Some("_L"),
        'ↈ' => Some("_C"),
        'Ī' | 'ī' => Some("_I"),
        _ => None,
    }
}

/// These count as numeric in Unicode, but they are Roman.
fn is_roman_character(c: char) -> bool {
    ('\u{2160}'..='\u{2188}').contains(&c)
}

fn parse_symbols(item: &str) -> Result<Vec<Symbol>, String> {
    let q = quote(item);
    if item.contains(['(', ')', '|']) {
        return Err(format!(
            "{q}: remove the brackets or bars. To multiply by 1000, put an underscore before each letter instead: _I_V is 4000."
        ));
    }
    if item.eq_ignore_ascii_case("n") || item.eq_ignore_ascii_case("nulla") {
        return Err(format!("{q} was sometimes written for zero, but it is not a Roman numeral. {NO_ZERO}"));
    }
    let mut symbols: Vec<Symbol> = Vec::new();
    // Where the letters of the last character start; an overline applies to those.
    let mut last = 0;
    let mut underscore = false;
    for c in item.chars() {
        let mut overline = false;
        match c {
            '_' if !underscore => {
                underscore = true;
                continue;
            }
            // Combining macron and overline.
            '\u{304}' | OVERLINE if !underscore && !symbols.is_empty() => overline = true,
            '_' | '\u{304}' | OVERLINE => {
                return Err(format!(
                    "{q} has a line that does not belong to a letter. Put one underscore before a letter, or one overline after it."
                ))
            }
            _ => {
                last = symbols.len();
                let letter = c.to_ascii_uppercase();
                if matches!(letter, 'I' | 'V' | 'X' | 'L' | 'C' | 'D' | 'M') {
                    symbols.push(Symbol { letter, over: false });
                } else if let Some(text) = single_character(c) {
                    let over = text.starts_with('_');
                    symbols.extend(text.chars().filter(|c| *c != '_').map(|letter| Symbol { letter, over }));
                } else {
                    return Err(unknown_character(&q, c));
                }
            }
        }
        if overline || underscore {
            for s in symbols.iter_mut().skip(last) {
                if s.over {
                    return Err(format!("{q} has two lines on one letter. Only one line, for thousands, is supported."));
                }
                s.over = true;
            }
            underscore = false;
        }
    }
    if underscore {
        return Err(format!("{q} ends with an underscore. Put it before the letter it belongs to: _V is 5000."));
    }
    Ok(symbols)
}

fn unknown_character(q: &str, c: char) -> String {
    // Greek and Cyrillic letters that look the same.
    let latin = match c {
        'І' | 'і' | 'Ι' | 'ι' => 'I',
        'Х' | 'х' | 'Χ' | 'χ' => 'X',
        'С' | 'с' => 'C',
        'М' | 'м' | 'Μ' => 'M',
        _ => {
            return format!(
                "{q} is not a Roman numeral, because it contains {}. Use only the letters I, V, X, L, C, D and M, or enter a number.",
                quote(&c.to_string())
            )
        }
    };
    format!("{q} contains U+{:04X}, a Greek or Cyrillic letter that looks like {latin}. Type the Latin letter {latin} instead.", c as u32)
}

fn evaluate(symbols: &[Symbol]) -> Result<u32, String> {
    let values: Vec<u32> = symbols.iter().map(|s| s.value()).collect();
    let (mut total, mut pos) = (0, 0);
    let mut one = 1_000_000;
    while one > 0 {
        // There is no letter for 5,000,000 or more.
        let top = one == 1_000_000;
        match values.get(pos..pos + 2) {
            Some(&[a, b]) if !top && a == one && (b == 5 * one || b == 10 * one) => {
                total += b - a;
                pos += 2;
            }
            _ => {
                if !top && values.get(pos) == Some(&(5 * one)) {
                    total += 5 * one;
                    pos += 1;
                }
                let most = if top { 3 } else { 4 };
                let ones = values.iter().skip(pos).take(most).take_while(|v| **v == one).count();
                total += ones as u32 * one;
                pos += ones;
            }
        }
        one /= 10;
    }
    if pos < values.len() {
        return Err(explain(symbols, pos));
    }
    Ok(total)
}

/// Why the letter at `pos` cannot stand there. The first letter always can.
fn explain(symbols: &[Symbol], pos: usize) -> String {
    let show = |s: &[Symbol]| render(s, Style { notation: Notation::Underscore, lowercase: false });
    let (before, here) = (symbols[pos - 1], symbols[pos]);
    let earlier = pos.checked_sub(2).map(|i| symbols[i]);
    let (a, b) = (before.value(), here.value());
    let (sa, sb) = (show(&[before]), show(&[here]));
    let is_five = |v: u32| v.to_string().starts_with('5');
    let reason = if b > a {
        match earlier {
            Some(e) if !is_five(a) && (b == 5 * a || b == 10 * a) => {
                format!("{sa} cannot be subtracted from {sb} here, because it comes after {}", show(&[e]))
            }
            _ => format!(
                "{sa} cannot stand before {sb}. Only the pairs IV, IX, XL, XC, CD and CM subtract. If {sa}{sb} is meant to be {}, write {}",
                b - a,
                show(&numeral(b - a))
            ),
        }
    } else if a == b && is_five(b) {
        format!("{sb} cannot be repeated")
    } else if a == b && b == 1_000_000 {
        format!("it is larger than {MAX_NUMBER}, the largest number that can be converted")
    } else if let Some(e) = earlier.filter(|e| e.value() < a) {
        format!("{sb} cannot follow {}", show(&[e, before]))
    } else {
        format!("{sb} is repeated more than four times")
    };
    format!(
        "{} is not a valid Roman numeral: {reason}. If you know the number, enter it to get the numeral.",
        quote(&show(symbols))
    )
}

/// The standard numeral.
fn numeral(number: u32) -> Vec<Symbol> {
    if number >= FIRST_OVERLINED {
        split_thousands(number)
    } else {
        plain(number, false)
    }
}

fn split_thousands(number: u32) -> Vec<Symbol> {
    [plain(number / 1000, true), plain(number % 1000, false)].concat()
}

fn plain(mut number: u32, over: bool) -> Vec<Symbol> {
    const STEPS: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = Vec::new();
    for (value, letters) in STEPS {
        while number >= value {
            out.extend(letters.chars().map(|letter| Symbol { letter, over }));
            number -= value;
        }
    }
    out
}

fn render(symbols: &[Symbol], style: Style) -> String {
    let mut out = String::new();
    for s in symbols {
        if s.over && style.notation == Notation::Underscore {
            out.push('_');
        }
        out.push(if style.lowercase { s.letter.to_ascii_lowercase() } else { s.letter });
        if s.over && style.notation == Notation::Overline {
            out.push(OVERLINE);
        }
    }
    out
}

#[cfg(test)]
mod tests;
