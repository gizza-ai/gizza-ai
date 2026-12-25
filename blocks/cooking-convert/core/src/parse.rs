//! Reads recipe lines such as "1 1/2 cups + 2 tbsp flour, sifted".
use crate::units::{Size, System, Unit};
use crate::{MAX_AMOUNT, MAX_CHARS, MAX_LINES};

/// One amount with its ingredient, before the conversion.
pub struct Entry {
    /// As written, without the target unit.
    pub text: String,
    pub size: Size,
    /// First unit, for notes.
    pub unit: Unit,
    /// Ingredient, split at commas; empty if there is none.
    pub ingredient: Vec<String>,
    pub target: Option<Target>,
    pub notes: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Target {
    pub unit: Unit,
    pub system: Option<System>,
}

/// One amount with its unit.
struct Quantity<'a> {
    amount: f64,
    unit: Unit,
    system: Option<System>,
    /// "1 packed cup": belongs to the ingredient.
    packed: bool,
    rest: &'a str,
    notes: Vec<String>,
}

/// Quoted for a message, at most 60 characters.
pub fn quote(text: &str) -> String {
    let text = text.trim();
    match text.char_indices().nth(60) {
        Some((end, _)) => format!("\"{}…\"", &text[..end]),
        None => format!("\"{text}\""),
    }
}

/// Text that could not be read, and why.
pub struct Failure {
    pub text: String,
    pub message: String,
}

/// One item for each amount. A line that is not understood does not stop the others.
pub fn entries(input: &str, system: System) -> Result<Vec<Result<Entry, Failure>>, String> {
    if input.trim().is_empty() {
        return Err("The input is empty. Enter an amount, a unit and an ingredient, such as \"2 1/4 cups all-purpose flour\".".into());
    }
    if input.chars().count() > MAX_CHARS {
        return Err(format!("The input is too long: at most {MAX_CHARS} characters."));
    }
    let mut all = Vec::new();
    // A semicolon ends an entry, but not in "1/2 cup (115 g; 1 stick) butter".
    let mut open = false;
    let lines = input.split(|c: char| {
        open = match c {
            '(' | '[' => true,
            ')' | ']' | '\n' | '\r' => false,
            _ => open,
        };
        c == '\n' || c == '\r' || (c == ';' && !open)
    });
    for line in lines {
        let line = plain(line);
        let line = strip_bullet(line.trim());
        if !line.is_empty() {
            read_line(line, system, &mut all);
        }
        if all.len() > MAX_LINES {
            return Err(format!("Too many amounts: at most {MAX_LINES} at a time."));
        }
    }
    if all.is_empty() {
        return Err("No amounts found. Enter an amount, a unit and an ingredient, such as \"2 1/4 cups all-purpose flour\".".into());
    }
    Ok(all)
}

/// Plain spaces, hyphens and fractions.
fn plain(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    for c in line.chars() {
        let fraction = match c {
            '½' => "1/2", '⅓' => "1/3", '⅔' => "2/3", '¼' => "1/4", '¾' => "3/4",
            '⅕' => "1/5", '⅖' => "2/5", '⅗' => "3/5", '⅘' => "4/5", '⅙' => "1/6", '⅚' => "5/6",
            '⅛' => "1/8", '⅜' => "3/8", '⅝' => "5/8", '⅞' => "7/8",
            '⁄' | '∕' => "/",
            '–' | '—' | '−' | '‐' | '‑' => "-",
            '×' => "x",
            c if c.is_whitespace() => " ",
            // Invisible characters that come with copied text.
            '\u{200b}'..='\u{200f}' | '\u{feff}' | '\u{ad}' | '\u{2060}' => "",
            c => {
                out.push(c);
                continue;
            }
        };
        // 1½ is one and a half, not 11/2.
        if fraction.len() == 3 && out.ends_with(|l: char| l.is_ascii_digit()) {
            out.push(' ');
        }
        out.push_str(fraction);
    }
    out
}

fn strip_bullet(line: &str) -> &str {
    for bullet in ['-', '*', '•', '·', '▢', '☐', '□', '◦', '▪'] {
        if let Some(rest) = line.strip_prefix(bullet) {
            if rest.starts_with(' ') || !bullet.is_ascii() {
                return rest.trim_start();
            }
        }
    }
    line
}

/// A line may hold several entries: "1 cup flour, 2 cups sugar".
fn read_line(line: &str, system: System, all: &mut Vec<Result<Entry, Failure>>) {
    let written = line;
    let (line, brackets) = strip_brackets(line);
    let mut open = line.trim();
    let mut first = true;
    while !open.is_empty() && all.len() <= MAX_LINES {
        let mut step = || -> Result<(Entry, &str), String> {
            let end = next_entry(open, system)?;
            let (text, rest) = match end {
                Some((end, start)) => (&open[..end], &open[start..]),
                None => (open, ""),
            };
            let mut entry = read_entry(text.trim(), system)?;
            if (end.is_some() || !first) && entry.ingredient.is_empty() {
                return Err(format!(
                    "{} has an amount without an ingredient. Put each ingredient on its own line; write two amounts of one ingredient as \"1 cup plus 2 tbsp flour\".",
                    quote(&line)
                ));
            }
            if first {
                if end.is_none() && !brackets.is_empty() {
                    entry.text = split_target(written).0.trim().into();
                }
                if brackets.contains(|c: char| c.is_ascii_digit()) {
                    entry.notes.insert(
                        0,
                        format!("{} in brackets was ignored; the result comes from the amount outside.", quote(&brackets)),
                    );
                }
            }
            first = false;
            Ok((entry, rest))
        };
        match step() {
            Ok((entry, rest)) => {
                all.push(Ok(entry));
                open = rest.trim();
            }
            Err(message) => {
                let text = if first { written } else { open };
                all.push(Err(Failure { text: text.trim().into(), message }));
                return;
            }
        }
    }
}

/// Text in brackets becomes a part after a comma; amounts in brackets are left out and returned
/// second (a blank there means that there were brackets without one).
fn strip_brackets(line: &str) -> (String, String) {
    let mut out = String::new();
    let mut ignored = String::new();
    let mut open = line;
    while let Some(start) = open.find(['(', '[']) {
        out.push_str(&open[..start]);
        let inside = &open[start + 1..];
        let end = inside.find([')', ']']).unwrap_or(inside.len());
        let text = inside[..end].trim();
        // "(2%)" describes the milk and is no amount.
        if text.contains(|c: char| c.is_ascii_digit()) && !text.contains('%') {
            ignored = format!("{} {text}", ignored.trim_end());
        } else {
            if ignored.is_empty() {
                ignored.push(' ');
            }
            if !text.is_empty() {
                out.truncate(out.trim_end().len());
                out = out + ", " + text + ", ";
            }
        }
        open = inside.get(end + 1..).unwrap_or("");
    }
    out.push_str(open);
    (out, ignored)
}

/// Where the first entry of `text` ends and the next one starts, if there is another.
fn next_entry(text: &str, system: System) -> Result<Option<(usize, usize)>, String> {
    let Some((first, _)) = amounts(text, system)? else { return Ok(None) };
    let from = text.len() - first.rest.len();
    // Only ASCII is looked for, so every index is a character boundary.
    for (i, byte) in text.bytes().enumerate().skip(from) {
        let separator = match byte {
            b',' => ",",
            b'+' => "+",
            b'&' => "&",
            b' ' => match [" and ", " plus "].iter().find(|w| text[i..].starts_with(**w)) {
                Some(word) => word,
                None => continue,
            },
            _ => continue,
        };
        let start = i + separator.len();
        let next = text[start..].trim_start();
        // "a" and "one" are too common inside an ingredient to start an entry.
        if next.starts_with(|c: char| c.is_ascii_digit() || c == '.') && quantity(next)?.is_some() {
            return Ok(Some((i, start)));
        }
    }
    Ok(None)
}

fn read_entry(text: &str, system: System) -> Result<Entry, String> {
    let (body, target) = split_target(text);
    let negative = body.strip_prefix('-').is_some_and(|b| b.starts_with(|c: char| c.is_ascii_digit() || c == '.'));
    if negative {
        return Err(format!("{}: amounts must be greater than 0.", quote(body)));
    }
    let (found, before) = match amounts(body, system)? {
        Some(found) => (found, ""),
        // "flour: 200 g"
        None => match body.find(|c: char| c.is_ascii_digit()) {
            Some(at) if at > 0 => match amounts(&body[at..], system)? {
                Some(found) if found.0.rest.trim().is_empty() => (found, &body[..at]),
                Some(_) => {
                    return Err(format!(
                        "{} is unclear. Write the amount first and one ingredient per line: \"200 g flour\".",
                        quote(text)
                    ))
                }
                None => return Err(no_amount(body)),
            },
            _ => return Err(no_amount(body)),
        },
    };
    let (quantity, size) = found;
    let ingredient = if before.is_empty() { quantity.rest } else { before };
    let ingredient = ingredient.trim();
    let ingredient = ingredient.strip_prefix("of ").unwrap_or(ingredient);
    let mut parts: Vec<String> = ingredient
        .split(',')
        .map(|p| p.trim_matches(|c: char| c.is_whitespace() || matches!(c, ':' | '-' | '.' | '=' | '?')).to_string())
        .filter(|p| !p.is_empty())
        .collect();
    if quantity.packed {
        match parts.first_mut() {
            Some(first) => first.insert_str(0, "packed "),
            None => parts.push("packed".into()),
        }
    }
    Ok(Entry { text: body.trim().into(), size, unit: quantity.unit, ingredient: parts, target, notes: quantity.notes })
}

/// "2 cups flour to grams" or "in grams"
fn split_target(text: &str) -> (&str, Option<Target>) {
    let text = text.trim_end_matches(['?', ' ', '.', '=']);
    for word in [" to ", " into ", " in "] {
        if let Some(at) = text.rfind(word) {
            if let Ok(Some((unit, system, false, rest))) = unit(&text[at + word.len()..]) {
                if rest.trim().is_empty() {
                    return (&text[..at], Some(Target { unit, system }));
                }
            }
        }
    }
    (text, None)
}

fn no_amount(text: &str) -> String {
    if text.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return format!(
            "{} has no unit this converter knows. Use g, kg, oz, lb, ml, l, cup, tbsp, tsp, fl oz, pint, quart, gallon or stick (of butter). Pieces, cans and pinches have no fixed weight.",
            quote(text)
        );
    }
    format!("{} has no amount with a unit. Write it as \"2 1/4 cups all-purpose flour\".", quote(text))
}

/// One or more amounts that belong together: "1 cup + 2 tbsp", "1 lb 4 oz".
fn amounts(text: &str, system: System) -> Result<Option<(Quantity<'_>, Size)>, String> {
    let Some(mut total) = quantity(text)? else { return Ok(None) };
    let mut size = scaled(&total, system)?;
    let mut last = (total.unit, size);
    loop {
        let rest = total.rest.trim_start();
        let mut added = false;
        let mut next_text = rest;
        for word in ["+", "plus ", "and ", "& ", ","] {
            if let Some(r) = rest.strip_prefix(word) {
                next_text = r.trim_start();
                added = word != ",";
            }
        }
        let Some(next) = quantity(next_text)? else { break };
        let next_size = scaled(&next, system)?;
        let first = text.get(..text.len() - next.rest.len()).unwrap_or(text);
        size = match (size, next_size) {
            (Size::Grams(a), Size::Grams(b)) => Size::Grams(a + b),
            (Size::Milliliters(a), Size::Milliliters(b)) => Size::Milliliters(a + b),
            _ => {
                return Err(format!(
                    "{} has a weight and a volume. Enter one of them, or each with its ingredient on its own line.",
                    quote(first)
                ))
            }
        };
        // "200 g 7 oz butter" is one amount given twice, "1 lb 4 oz" is a sum.
        let smaller = match (last.1, next_size) {
            (Size::Grams(a), Size::Grams(b)) | (Size::Milliliters(a), Size::Milliliters(b)) => b < a,
            _ => false,
        };
        if !added && (!smaller || next.unit == last.0 || next.unit.is_metric() != last.0.is_metric()) {
            return Err(format!(
                "{} has two amounts. Enter one of them, or write \"plus\" between them if they add up.",
                quote(first)
            ));
        }
        last = (next.unit, next_size);
        total.packed |= next.packed;
        total.notes.extend(next.notes);
        total.rest = next.rest;
    }
    Ok(Some((total, size)))
}

fn scaled(q: &Quantity, system: System) -> Result<Size, String> {
    Ok(match q.unit.size(q.system.unwrap_or(system))? {
        Size::Grams(g) => Size::Grams(g * q.amount),
        Size::Milliliters(ml) => Size::Milliliters(ml * q.amount),
    })
}

/// None if `text` does not start with a number and a known unit.
fn quantity(text: &str) -> Result<Option<Quantity<'_>>, String> {
    let (amount, rest, mut notes) = match number(text)? {
        Some(found) => found,
        None => match number_word(text) {
            Some((amount, rest)) => (amount, rest, Vec::new()),
            None => return Ok(None),
        },
    };
    let Some((unit, system, packed, rest)) = unit(rest)? else { return Ok(None) };
    let written = &text[..text.len() - rest.len()];
    if amount <= 0.0 {
        return Err(format!("{}: amounts must be greater than 0.", quote(written)));
    }
    if amount > MAX_AMOUNT {
        return Err(format!("{} is too much: at most {MAX_AMOUNT} of a unit.", quote(written)));
    }
    let word = written.trim_end().trim_end_matches('.').rsplit(|c: char| !c.is_alphabetic()).next().unwrap_or_default();
    match word {
        "T" => notes.push("\"T\" was read as tablespoon (\"t\" is teaspoon).".into()),
        "t" => notes.push("\"t\" was read as teaspoon (\"T\" is tablespoon).".into()),
        "gr" => notes.push("\"gr\" was read as gram.".into()),
        _ => {}
    }
    if system == Some(System::Uk) && unit == Unit::Cup {
        notes.push(
            "The UK cup was read as 284 ml, half an imperial pint. Newer UK recipes often use 250 ml: write \"metric cup\" for that."
                .into(),
        );
    }
    Ok(Some(Quantity { amount, unit, system, packed, rest, notes }))
}

fn number_word(text: &str) -> Option<(f64, &str)> {
    let words = [
        ("half a ", 0.5), ("half ", 0.5), ("a ", 1.0), ("an ", 1.0), ("one ", 1.0), ("two ", 2.0), ("three ", 3.0),
        ("four ", 4.0), ("five ", 5.0), ("six ", 6.0), ("seven ", 7.0), ("eight ", 8.0), ("nine ", 9.0), ("ten ", 10.0),
    ];
    words.iter().find_map(|(word, value)| {
        let start = text.get(..word.len())?;
        start.eq_ignore_ascii_case(word).then(|| (*value, &text[word.len()..]))
    })
}

/// Digits at the start, and the rest.
fn digits(text: &str) -> (&str, &str) {
    text.split_at(text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len()))
}

/// `/4` with optional spaces: the digits after the slash, and the rest.
fn denominator(text: &str) -> Option<(&str, &str)> {
    let (digits, rest) = digits(text.trim_start().strip_prefix('/')?.trim_start());
    (!digits.is_empty()).then_some((digits, rest))
}

type Number<'a> = (f64, &'a str, Vec<String>);

/// 2, 1.5, 1/2, 1 1/2, 1-1/2. None if there is no number or it is a percentage.
fn number(text: &str) -> Result<Option<Number<'_>>, String> {
    let end = text.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).unwrap_or(text.len());
    let raw = text[..end].trim_end_matches(['.', ',']);
    if !raw.contains(|c: char| c.is_ascii_digit()) {
        return Ok(None);
    }
    let mut notes = Vec::new();
    let mut rest = &text[raw.len()..];
    let whole_number = raw.bytes().all(|b| b.is_ascii_digit());
    let mut value;
    if let Some((below, after)) = denominator(rest).filter(|_| whole_number) {
        value = fraction(raw, below, false)?;
        rest = after;
    } else {
        value = decimal(raw, &mut notes)?;
        let joined = rest.strip_prefix('-').or_else(|| {
            let spaced = rest.trim_start();
            let spaced = spaced.strip_prefix("and ").or_else(|| spaced.strip_prefix("& ")).unwrap_or(spaced);
            (spaced.len() < rest.len()).then_some(spaced)
        });
        if let Some(joined) = joined.filter(|_| whole_number) {
            let (above, after) = digits(joined);
            if let Some((below, after)) = denominator(after).filter(|_| !above.is_empty()) {
                let part = fraction(above, below, true)?;
                // 1-1/2 is a common way to write 1 1/2; as a range it would run backwards.
                if part < 1.0 {
                    if rest.starts_with('-') {
                        notes.push(format!("\"{raw}-{above}/{below}\" was read as {raw} {above}/{below}."));
                    }
                    value += part;
                    rest = after;
                }
            }
        }
    }
    let after = rest.trim_start();
    let written = || {
        let used = text.len() - after.len();
        let more = after.find(|c: char| c.is_whitespace() && !after.starts_with(c)).unwrap_or(after.len());
        quote(&text[..used + more])
    };
    let is_number = |s: &str| s.trim_start().starts_with(|c: char| c.is_ascii_digit() || c == '.');
    if after.starts_with('%') {
        return Ok(None);
    }
    if is_number(after) {
        return Err(format!(
            "{} has two numbers next to each other. Write 1500 without a space, or 1 1/2 for a fraction.",
            quote(text)
        ));
    }
    if after.starts_with('/') {
        return Err(format!("{} is not a number. Write a fraction as 1/2 or 1 1/2.", written()));
    }
    if ["-", "to ", "or "].iter().any(|w| after.strip_prefix(w).is_some_and(is_number)) {
        return Err(format!(
            "{} is a range. Convert the lower and the upper amount on separate lines.",
            quote(text)
        ));
    }
    if ["x", "X", "*"].iter().any(|w| after.strip_prefix(w).is_some_and(is_number)) {
        return Err(format!("{} is a multiplication. Enter the total amount.", quote(text)));
    }
    Ok(Some((value, rest, notes)))
}

fn fraction(above: &str, below: &str, after_whole: bool) -> Result<f64, String> {
    let written = format!("\"{above}/{below}\"");
    let (Ok(a), Ok(b)) = (above.parse::<u32>(), below.parse::<u32>()) else {
        return Err(format!("{} is too long for a fraction.", quote(&format!("{above}/{below}"))));
    };
    if b == 0 {
        return Err(format!("{written} divides by zero."));
    }
    if after_whole && a >= b {
        return Err(format!("{written} after a whole number must be less than 1, as in 1 1/2."));
    }
    // 11/2 is often 1 1/2 (or 1½) that lost its space.
    if !after_whole && a > b {
        for split in 1..above.len() {
            let (whole, part) = above.split_at(split);
            if part.parse::<u32>().is_ok_and(|p| p > 0 && p < b) && !part.starts_with('0') {
                return Err(format!(
                    "{written} could be {whole} {part}/{below} without the space or {}. Write \"{whole} {part}/{below}\" or the decimal number.",
                    crate::round(f64::from(a) / f64::from(b), 3)
                ));
            }
        }
    }
    Ok(f64::from(a) / f64::from(b))
}

/// Points and commas as in 1.5, 1,5 or 1,234.5. 1,500 is refused.
fn decimal(raw: &str, notes: &mut Vec<String>) -> Result<f64, String> {
    let bad = || format!("{} is not a number. Write 1500 or 1.5.", quote(raw));
    if raw.len() > 20 {
        return Err(format!("{} is too long for a number.", quote(raw)));
    }
    // Groups of three after the first: 1,234 or 1.234.567
    let grouped = |text: &str, mark: char| {
        let mut groups = text.split(mark);
        let first = groups.next().unwrap_or_default();
        (1..=3).contains(&first.len()) && !first.starts_with('0') && groups.all(|g| g.len() == 3)
    };
    let commas = raw.matches(',').count();
    let points = raw.matches('.').count();
    let text = match (commas, points) {
        (0, 0) => raw.to_string(),
        (0, 1) => {
            let (whole, part) = raw.split_once('.').unwrap_or((raw, ""));
            if part.len() == 3 && !whole.is_empty() && whole != "0" {
                notes.push(format!("{raw} was read with a decimal point, not as {whole}{part}."));
            }
            raw.to_string()
        }
        (1, 0) => {
            let (whole, part) = raw.split_once(',').unwrap_or((raw, ""));
            if whole.is_empty() {
                return Err(bad());
            }
            if part.len() == 3 && whole != "0" {
                return Err(format!("\"{raw}\" could be {whole}{part} or {whole}.{part}. Write it without a comma."));
            }
            let text = format!("{whole}.{part}");
            notes.push(format!("{raw} was read as {text}."));
            text
        }
        (_, 0) if grouped(raw, ',') => raw.replace(',', ""),
        (0, _) if grouped(raw, '.') => raw.replace('.', ""),
        (_, 1) if raw.rfind(',') < raw.find('.') && grouped(raw.split('.').next().unwrap_or(""), ',') => {
            raw.replace(',', "")
        }
        (1, _) if raw.rfind('.') < raw.find(',') && grouped(raw.split(',').next().unwrap_or(""), '.') => {
            raw.replace('.', "").replace(',', ".")
        }
        _ => return Err(bad()),
    };
    text.parse().map_err(|_| bad())
}

type FoundUnit<'a> = (Unit, Option<System>, bool, &'a str);

/// The unit at the start with words such as "US", "level" or "packed" before it.
fn unit(text: &str) -> Result<Option<FoundUnit<'_>>, String> {
    let mut rest = text.trim_start();
    // "8-oz"
    rest = rest.strip_prefix('-').unwrap_or(rest);
    let (mut system, mut packed) = (None, false);
    loop {
        rest = rest.trim_start();
        let end = rest.find(|c: char| !(c.is_alphabetic() || c == '.')).unwrap_or(rest.len());
        let word = rest[..end].replace('.', "");
        rest = &rest[end..];
        match word.to_lowercase().as_str() {
            "" => return Ok(None),
            "us" | "usa" | "american" => system = Some(System::Us),
            "metric" => system = Some(System::Metric),
            "imperial" | "uk" | "british" => system = Some(System::Uk),
            "australian" | "aus" | "au" => system = Some(System::Australia),
            "level" => {}
            "packed" => packed = true,
            "firmly" if rest.trim_start().starts_with("packed ") => {}
            "heaped" | "heaping" | "rounded" | "scant" | "generous" => {
                return Err(format!(
                    "A \"{}\" measure has no fixed size. Enter level cups or spoons.",
                    word.to_lowercase()
                ))
            }
            "fl" | "fluid" => {
                let next = rest.trim_start_matches([' ', '-']);
                let end = next.find(|c: char| !(c.is_alphabetic() || c == '.')).unwrap_or(next.len());
                let ounces = Unit::from_word(&next[..end].replace('.', "")) == Some(Unit::Ounce);
                return Ok(ounces.then(|| (Unit::FluidOunce, system, packed, &next[end..])));
            }
            _ => return Ok(Unit::from_word(&word).map(|unit| (unit, system, packed, rest))),
        }
    }
}
