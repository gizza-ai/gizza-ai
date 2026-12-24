//! Text to rows of value and weight. The text is read in every way the separators
//! allow. One reading that works is used; if two work, the result says which one was
//! taken, or the input is refused with both readings in the message.
use crate::number::{bare, is_currency, is_grouped, parse as number, pow10, Mark, Number, Unit, NOT_A_NUMBER};
use crate::{shorten, Comma, Order, MAX_CHARS, MAX_ITEMS};
use num_bigint::BigInt;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Row {
    pub label: String,
    pub value: Number,
    pub weight: Number,
}

pub struct Table {
    pub rows: Vec<Row>,
    pub notes: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum CommaIs {
    Separator,
    Thousands,
    Decimal,
}

/// One way to read the whole input.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Reading {
    /// A semicolon ends an item, instead of separating the columns of one.
    semicolon_ends_item: bool,
    comma: CommaIs,
}

/// A row before it is known which number is the weight.
struct Pair {
    label: String,
    first: Number,
    second: Number,
    /// "Exam 1 90": a label and two numbers with only spaces between them.
    loose: bool,
}

struct Pairs {
    pairs: Vec<Pair>,
    /// Which column comes first according to a header row.
    header: Option<Header>,
    /// Says that a label has numbers in it, for the first such row.
    label_note: Option<String>,
}

#[derive(Clone)]
struct Header {
    weight_first: bool,
    note: String,
}

struct Failure {
    place: usize,
    message: String,
}

pub const HINT: &str = "Write one item per line as \"label, value, weight\" or \"value weight\", for example \"Homework, 90, 30%\"";

pub fn parse(input: &str, order: Order, comma: Comma) -> Result<Table, String> {
    if input.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The input is longer than {MAX_CHARS} characters. Split it into parts."));
    }
    let (text, spaced) = join_spaced_groups(input);
    if text.trim().is_empty() {
        return Err(format!("There are no values and weights. {HINT}."));
    }
    let border = ['\t', '|'].into_iter().find(|c| text.contains(*c));
    let table = border.is_some();
    let semicolons = text.contains(';');
    // Only a comma between two digits can be read in more than one way.
    let commas = tight_runs(&text).next().is_some();

    let ends_item: &[bool] = match (semicolons, table) {
        (false, _) => &[false],
        (true, true) => &[true],
        (true, false) => &[true, false],
    };
    let modes: &[CommaIs] = match comma {
        Comma::Separator => &[CommaIs::Separator],
        Comma::Thousands => &[CommaIs::Thousands],
        Comma::Decimal => &[CommaIs::Decimal],
        Comma::Auto if commas => &[CommaIs::Separator, CommaIs::Thousands, CommaIs::Decimal],
        Comma::Auto => &[CommaIs::Thousands],
    };
    let mut found: Vec<(Reading, Pairs)> = Vec::new();
    let mut failure: Option<Failure> = None;
    for &semicolon_ends_item in ends_item {
        for &mode in modes {
            // Tabs, pipes or semicolons separate the columns, so a comma does not.
            let columns = table || (semicolons && !semicolon_ends_item);
            if columns && comma == Comma::Auto && mode == CommaIs::Separator {
                continue;
            }
            let reading = Reading { semicolon_ends_item, comma: mode };
            match read(&text, border, reading) {
                Ok(pairs) => {
                    // Without a decimal comma in it there is no reason to read 3.667 as 3667.
                    let commas = pairs.pairs.iter().any(|p| p.first.raw.contains(',') || p.second.raw.contains(','));
                    let pointless = comma == Comma::Auto && mode == CommaIs::Decimal && !commas;
                    if !pointless && !found.iter().any(|(_, other)| same(other, &pairs)) {
                        found.push((reading, pairs));
                    }
                }
                Err(f) => {
                    if failure.as_ref().is_none_or(|old| f.place > old.place) {
                        failure = Some(f);
                    }
                }
            }
        }
    }
    if found.is_empty() {
        let mut message = failure.map_or_else(|| format!("There are no values and weights. {HINT}."), |f| f.message);
        if text.trim_start().starts_with(['[', '{']) {
            message = format!("The input looks like JSON or a list from code. {HINT}.");
        } else if let Some(run) = tight_runs(&text).find(|r| is_lakh_grouped(r)) {
            message += &format!(" If \"{run}\" is one number, leave out the commas.");
        } else if text.contains('(') {
            message += " Write a weight without brackets, as in \"90, 0.3\".";
        }
        if border == Some('|') {
            message += " The | characters were read as borders between columns.";
        }
        return Err(message);
    }
    let mut notes = Vec::new();
    let (reading, pairs) = choose(found, &mut notes)?;
    check_commas(&text, table, reading, &pairs, comma, &mut notes)?;
    if let Some(example) = spaced {
        notes.push(format!("\"{example}\" was read as one number, with a space between the thousands."));
    }
    check_label_numbers(&pairs)?;
    number_notes(&pairs, reading.comma, &mut notes);
    let weight_first = which_first(&pairs, order, &mut notes)?;
    let rows: Vec<Row> = pairs
        .pairs
        .into_iter()
        .map(|p| {
            let (value, weight) = if weight_first { (p.second, p.first) } else { (p.first, p.second) };
            Row { label: p.label, value, weight }
        })
        .collect();
    one_unit(&rows, "values", |r| &r.value)?;
    one_unit(&rows, "weights", |r| &r.weight)?;
    Ok(Table { rows, notes })
}

/// A copied "1 500" with a no-break, narrow, thin or figure space is one number.
/// Also drops invisible characters. Returns the first number that was joined.
fn join_spaced_groups(input: &str) -> (String, Option<String>) {
    if input.is_ascii() {
        return (input.to_string(), None);
    }
    let special = |c: char| matches!(c, '\u{a0}' | '\u{202f}' | '\u{2009}' | '\u{2007}');
    let c: Vec<char> = input
        .chars()
        .filter(|c| !matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{2060}'))
        .collect();
    let digit = |i: usize| c.get(i).is_some_and(char::is_ascii_digit);
    let mut out = String::with_capacity(input.len());
    let mut example = None;
    let mut i = 0;
    while i < c.len() {
        let starts = digit(i) && (i == 0 || !(digit(i - 1) || matches!(c[i - 1], '.' | ',')));
        if starts {
            let mut end = i;
            while digit(end) {
                end += 1;
            }
            let mut joined = end;
            if end - i <= 3 && c[i] != '0' {
                while c.get(joined).is_some_and(|c| special(*c))
                    && (1..4).all(|k| digit(joined + k))
                    && !digit(joined + 4)
                {
                    joined += 4;
                }
            }
            if joined > end {
                example.get_or_insert_with(|| c[i..joined].iter().collect::<String>());
            }
            out.extend(c[i..joined].iter().filter(|c| !special(**c)));
            i = joined.max(end);
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    (out, example)
}

fn same(a: &Pairs, b: &Pairs) -> bool {
    a.pairs.len() == b.pairs.len()
        && a.pairs.iter().zip(&b.pairs).all(|(x, y)| {
            x.label == y.label
                && (&x.first.value, x.first.unit, &x.second.value, x.second.unit)
                    == (&y.first.value, y.first.unit, &y.second.value, y.second.unit)
        })
}

/// "2 items, the first with value 90 and weight 30"
fn describe(p: &Pairs) -> String {
    let n = p.pairs.len();
    let (a, b) = (&p.pairs[0].first, &p.pairs[0].second);
    format!(
        "{n} item{}, starting with the numbers {} and {}",
        if n == 1 { "" } else { "s" },
        a.unit.on(&a.value.plain()),
        b.unit.on(&b.value.plain())
    )
}

fn choose(mut found: Vec<(Reading, Pairs)>, notes: &mut Vec<String>) -> Result<(Reading, Pairs), String> {
    if found.len() == 1 {
        return Ok(found.remove(0));
    }
    // The average of a single item is just its value, so nobody asks for it if the
    // same text is also a list.
    if found.iter().any(|(_, p)| p.pairs.len() > 1) && found.iter().any(|(_, p)| p.pairs.len() == 1) {
        found.retain(|(_, p)| p.pairs.len() > 1);
        notes.push(format!("The separators can be read in more than one way. They were read as {}.", describe(&found[0].1)));
    }
    let semicolon = found[0].0.semicolon_ends_item;
    if found.len() > 1
        && found.iter().all(|(r, _)| r.semicolon_ends_item == semicolon && r.comma != CommaIs::Separator)
    {
        found.truncate(1); // Thousands; check_commas adds the note.
    }
    if found.len() > 1 {
        return Err(format!(
            "The separators can be read in two ways: as {}, or as {}. Put a space after each comma that separates two numbers, write decimals with a point, and put each item on its own line. Or set comma to separator, thousands or decimal.",
            describe(&found[0].1),
            describe(&found[1].1)
        ));
    }
    Ok(found.remove(0))
}

/// Runs of digits, points and commas with a comma directly between two digits.
fn tight_runs(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_ascii_digit() || c == ',' || c == '.'))
        .map(|run| run.trim_matches([',', '.']))
        .filter(|run| run.contains(','))
}

/// "1,00,000", as written in India.
fn is_lakh_grouped(run: &str) -> bool {
    let parts: Vec<&str> = run.split(',').collect();
    let n = parts.len();
    n > 2 && parts.iter().enumerate().all(|(i, p)| {
        p.bytes().all(|b| b.is_ascii_digit())
            && match i {
                0 => (1..=2).contains(&p.len()),
                i if i == n - 1 => p.len() == 3,
                _ => p.len() == 2,
            }
    })
}

fn check_commas(
    text: &str,
    table: bool,
    reading: Reading,
    pairs: &Pairs,
    asked: Comma,
    notes: &mut Vec<String>,
) -> Result<(), String> {
    let inside: Vec<&str> =
        pairs.pairs.iter().flat_map(|p| [&p.first, &p.second]).map(|n| bare(&n.raw)).filter(|r| r.contains(',')).collect();
    if let Some(raw) = inside.first() {
        let plain = number(raw, mark(reading.comma)).map(|n| n.value.plain()).unwrap_or_default();
        notes.push(if reading.comma == CommaIs::Decimal {
            format!("Commas were read as decimal marks: \"{raw}\" is {plain}.")
        } else {
            format!("Commas inside numbers were read as thousands separators: \"{raw}\" is {plain}. If the comma is a decimal mark, set comma to decimal.")
        });
    }
    if reading.comma == CommaIs::Decimal {
        let raws = || pairs.pairs.iter().flat_map(|p| [&p.first, &p.second]).map(|n| bare(&n.raw));
        if let Some(raw) = raws().find(|r| is_grouped(r, '.')) {
            let plain = raw.replace('.', "");
            let settled = asked == Comma::Decimal || raws().any(|r| r.contains('.') && r.contains(','));
            if !settled {
                return Err(format!(
                    "It is not clear what the point in \"{raw}\" means: it could be {plain}, because \"{}\" has a decimal comma, or a number with a decimal point. Write all numbers the same way, or set comma to decimal if {plain} is right.",
                    inside.first().unwrap_or(&"")
                ));
            }
            notes.push(format!("Points were read as thousands separators: \"{raw}\" is {plain}."));
        }
    }
    if asked != Comma::Auto || table || reading.comma != CommaIs::Separator {
        return Ok(());
    }
    // Commas between two numbers. A quoted "1,500" was read as one number above.
    let runs: Vec<&str> = tight_runs(text).filter(|r| !inside.contains(r)).collect();
    let Some(example) = runs.iter().find(|r| r.matches(',').count() == 1) else { return Ok(()) };
    let (a, b) = example.split_once(',').unwrap_or((example, ""));
    let unlabelled = pairs.header.is_none() && pairs.pairs.iter().all(|p| p.label.is_empty());
    if unlabelled && runs.iter().all(|r| is_grouped(r, ',')) {
        return Err(format!(
            "\"{example}\" could be the number {a}{b} without a weight, or the two numbers {a} and {b}. Put a space after a comma that separates two numbers ({a}, {b}), and leave out thousands separators. Or set comma to separator."
        ));
    }
    notes.push(format!("Commas were read as separators: \"{example}\" is the two numbers {a} and {b}."));
    Ok(())
}

/// "Exam 1 90" is an item without a weight if other rows show that 1 is its number.
fn check_label_numbers(pairs: &Pairs) -> Result<(), String> {
    let mut names: BTreeMap<String, Vec<&Pair>> = BTreeMap::new();
    let mut numbered = Vec::new();
    for p in &pairs.pairs {
        let label = p.label.to_lowercase();
        if p.loose && !p.label.is_empty() {
            names.entry(label).or_default().push(p);
        } else if let Some((base, last)) = label.rsplit_once(char::is_whitespace) {
            if last.bytes().all(|b| b.is_ascii_digit()) {
                numbered.push(base.trim().to_string());
            }
        }
    }
    for (name, rows) in &names {
        let whole: Vec<u32> = rows.iter().filter_map(|p| p.first.raw.parse().ok()).collect();
        let counts_up = rows.len() > 1
            && whole.len() == rows.len()
            && whole[0] <= 1
            && whole.windows(2).all(|w| w[0].checked_add(1) == Some(w[1]));
        let others_numbered = !whole.is_empty() && numbered.contains(name);
        if counts_up || others_numbered {
            let p = rows.iter().find(|p| p.first.raw.parse::<u32>().is_ok()).unwrap_or(&rows[0]);
            let (label, a, b) = (shorten(&p.label), &p.first.raw, &p.second.raw);
            return Err(format!(
                "\"{label} {a} {b}\" could be the item \"{label} {a}\" with {b} and no weight, or the item \"{label}\" with the numbers {a} and {b}. Put a colon after the label and give every item a value and a weight, as in \"{label} {a}: {b} 30\"."
            ));
        }
    }
    Ok(())
}

fn number_notes(pairs: &Pairs, comma: CommaIs, notes: &mut Vec<String>) {
    if let Some(header) = &pairs.header {
        notes.push(header.note.clone());
    }
    notes.extend(pairs.label_note.clone());
    let bare_rows = pairs.pairs.iter().all(|p| p.loose && p.label.is_empty());
    let p = &pairs.pairs[0];
    if bare_rows
        && pairs.pairs.iter().all(|p| is_grouped(&format!("{},{}", p.first.raw, p.second.raw), ','))
    {
        let (a, b) = (&p.first.raw, &p.second.raw);
        notes.push(format!("\"{a} {b}\" was read as the two numbers {a} and {b}, not as {a}{b}."));
    }
    // 1.500 is 1.5 here, but 1500 in much of Europe. One number with other than three
    // decimals settles it.
    if comma != CommaIs::Decimal {
        let mut dotted = pairs
            .pairs
            .iter()
            .flat_map(|p| [&p.first, &p.second])
            .filter(|n| n.raw.contains('.') && !n.raw.contains(','))
            .peekable();
        if let Some(n) = dotted.peek().copied() {
            if dotted.all(|n| is_grouped(bare(&n.raw), '.')) {
                let raw = bare(&n.raw);
                notes.push(format!(
                    "The point in {raw} was read as a decimal point. If it separates thousands, leave it out: {}.",
                    raw.replace('.', "")
                ));
            }
        }
    }
}

/// "100" or "1" if the numbers add up to exactly that, as weights often do.
fn adds_up<'a>(numbers: impl Iterator<Item = &'a Number> + Clone) -> Option<&'static str> {
    let scale = numbers.clone().map(|n| n.value.scale).max().unwrap_or(0);
    let percent = numbers.clone().any(|n| n.unit == Unit::Percent);
    let sum: BigInt = numbers.map(|n| n.value.at_scale(scale)).sum();
    let one = pow10(scale);
    if sum == &one * 100 {
        Some(if percent { "100%" } else { "100" })
    } else {
        (!percent && sum == one).then_some("1")
    }
}

/// True if the first number of each row is the weight.
fn which_first(pairs: &Pairs, order: Order, notes: &mut Vec<String>) -> Result<bool, String> {
    if let Some(header) = &pairs.header {
        return match (order, header.weight_first) {
            (Order::ValueFirst, true) | (Order::WeightFirst, false) => Err(format!(
                "The order setting says the {} comes first, but the header row says the {} does. Set order to auto, or remove the header row.",
                if header.weight_first { "value" } else { "weight" },
                if header.weight_first { "weight" } else { "value" },
            )),
            _ => Ok(header.weight_first),
        };
    }
    if order != Order::Auto {
        return Ok(order == Order::WeightFirst);
    }
    let rows = &pairs.pairs;
    let first = || rows.iter().map(|p| &p.first);
    let second = || rows.iter().map(|p| &p.second);
    const FIX: &str = "Set order to value-first or weight-first";
    if rows.len() > 1 && adds_up(second()).is_none() {
        if let Some(sum) = adds_up(first()) {
            return Err(format!(
                "It is not clear which number is the weight. The first number of each item is normally the value, but here the first numbers add up to exactly {sum}, as weights often do. {FIX}."
            ));
        }
        if let [a, b] = &rows[..] {
            let second_row = adds_up([&b.first, &b.second].into_iter());
            if let (true, true, Some(sum)) = (a.label.is_empty(), b.label.is_empty(), second_row) {
                return Err(format!(
                    "It is not clear if each line is one item, or if the first line has the values and the second the weights: {} and {} add up to {sum}, as weights often do. Put the value and the weight of one item on each line. If they already are, set order to value-first.",
                    b.first.raw, b.second.raw
                ));
            }
        }
    }
    let currency = |n: &Number| matches!(n.unit, Unit::Currency(_));
    if second().all(currency) && first().all(|n| n.unit == Unit::None) {
        let p = &rows[0];
        return Err(format!(
            "It is not clear which number is the weight: {} and {} could be a value with an amount of money as its weight, or a quantity and a price. {FIX}.",
            p.first.raw, p.second.raw
        ));
    }
    if first().all(|n| n.unit == Unit::Percent) && second().all(|n| n.unit == Unit::None) {
        notes.push(format!(
            "The first number of each item ({}) was read as the value and the second ({}) as the weight. If the percentages are the weights, set order to weight-first.",
            rows[0].first.raw, rows[0].second.raw
        ));
    }
    Ok(false)
}

fn one_unit(rows: &[Row], what: &str, get: impl Fn(&Row) -> &Number) -> Result<(), String> {
    let first = get(&rows[0]);
    match rows.iter().map(&get).find(|n| n.unit != first.unit) {
        None => Ok(()),
        Some(other) => Err(format!(
            "The {what} do not all have the same unit: \"{}\" has {} and \"{}\" has {}. Write all {what} the same way.",
            shorten(&first.raw),
            first.unit.name(),
            shorten(&other.raw),
            other.unit.name()
        )),
    }
}

// ---- One reading ----

enum Layout {
    Position,
    Columns { value: usize, weight: usize, label: Option<usize>, count: usize },
}

fn read(text: &str, border: Option<char>, reading: Reading) -> Result<Pairs, Failure> {
    let mut segments: Vec<(usize, &str)> = Vec::new();
    let items = reading.semicolon_ends_item;
    let pipes = border == Some('|');
    for (i, line) in text.lines().enumerate() {
        if pipes && is_rule(line, segments.len() == 1) {
            continue;
        }
        if items {
            segments.extend(line.split(';').filter(|s| !s.trim().is_empty()).map(|s| (0, s)));
        } else if !line.trim().is_empty() {
            segments.push((i + 1, line));
        }
    }
    let many = segments.len() > 1;
    let mut out = Pairs { pairs: Vec::new(), header: None, label_note: None };
    let mut layout = Layout::Position;
    let delimiter = border.unwrap_or(if text.contains(';') && !items { ';' } else { ',' });
    for (index, (line, segment)) in segments.iter().enumerate() {
        let fail = |message: String| Failure {
            place: index,
            message: match (many, items) {
                (false, _) => message,
                (true, true) => format!("Item {}: {message}", index + 1),
                (true, false) => format!("Line {line}: {message}"),
            },
        };
        let fields = split_fields(if pipes { inside_pipes(segment) } else { segment }, delimiter, reading.comma);
        if fields.len() > MAX_PARTS || (fields.len() == 1 && fields[0].split_whitespace().nth(MAX_PARTS).is_some()) {
            return Err(fail(too_long(segment)));
        }
        if index == 0 {
            if let Some((found, header)) = header(&fields).map_err(fail)? {
                layout = found;
                out.header = Some(header);
                continue;
            }
        }
        let pair = read_row(segment, &fields, &layout, reading, border.is_some(), &mut out.label_note).map_err(fail)?;
        let name = pair.label.to_lowercase();
        if ["total", "totals", "sum", "subtotal", "grand total", "average", "weighted average", "overall"]
            .contains(&name.as_str())
        {
            return Err(fail(format!("\"{}\" looks like a row with totals, which would be counted twice. Remove the row, or rename it if it is an item.", pair.label)));
        }
        if out.pairs.len() == MAX_ITEMS {
            return Err(fail(format!("There are more than {MAX_ITEMS} items. Combine some of them first.")));
        }
        out.pairs.push(pair);
    }
    if out.pairs.is_empty() {
        let place = if out.header.is_some() { " below the header row" } else { "" };
        return Err(Failure { place: 0, message: format!("There are no values and weights{place}. {HINT}.") });
    }
    Ok(out)
}

/// Columns or words of one item. More are not worth reading: nobody means one item.
const MAX_PARTS: usize = 1000;

fn too_long(segment: &str) -> String {
    format!(
        "\"{}\" has more than {MAX_PARTS} columns or words, but an item is one value and one weight. Put each item on its own line or end it with a semicolon.",
        shorten(segment.trim())
    )
}

/// The line under the header of a Markdown table, |---|:-:|, or a border such as +----+.
fn is_rule(line: &str, second: bool) -> bool {
    line.chars().all(|c| c.is_whitespace() || matches!(c, '|' | '-' | ':' | '+' | '='))
        && (second || line.contains("--") || !line.contains('-'))
}

/// A table row without the pipes at its two ends.
fn inside_pipes(line: &str) -> &str {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    line.strip_suffix('|').unwrap_or(line)
}

/// Columns of one line, at most one more than MAX_PARTS. A field may be quoted, as in
/// CSV files.
fn split_fields(line: &str, delimiter: char, comma: CommaIs) -> Vec<String> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut previous = ' ';
    let mut chars = line.chars().peekable();
    let closes = |rest: &str| rest.contains('"');
    let mut seen = 0;
    while let Some(c) = chars.next() {
        seen += c.len_utf8();
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    seen += 1;
                    field.push('"');
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
        } else if c == '"' && field.trim().is_empty() && line.get(seen..).is_some_and(closes) {
            quoted = true;
            field.clear();
        } else if c == delimiter {
            let inside_number = delimiter == ','
                && comma != CommaIs::Separator
                && previous.is_ascii_digit()
                && chars.peek().is_some_and(char::is_ascii_digit);
            if inside_number {
                field.push(c);
            } else {
                fields.push(field.trim().to_string());
                field.clear();
                if fields.len() > MAX_PARTS {
                    return fields;
                }
            }
        } else {
            field.push(c);
        }
        previous = c;
    }
    fields.push(field.trim().to_string());
    // "90, 30," and empty spreadsheet columns on the right.
    while fields.len() > 1 && fields.last().is_some_and(String::is_empty) {
        fields.pop();
    }
    fields
}

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Value,
    Weight,
}

fn role(name: &str) -> Option<Role> {
    let lower = name.to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphabetic()).collect();
    let has = |list: &[&str]| words.iter().any(|w| list.contains(w));
    if has(&["weighted", "product", "contribution"]) {
        None
    } else if has(&["weight", "weights", "weighting", "weightage", "wt"]) {
        Some(Role::Weight)
    } else if has(&[
        "value", "values", "score", "scores", "grade", "grades", "mark", "marks", "rate", "rates", "rating", "ratings",
        "return", "returns", "price", "prices", "cost", "gpa", "average", "mean", "yield", "result", "results",
    ]) {
        Some(Role::Value)
    } else if has(&[
        "credit", "credits", "hours", "units", "quantity", "qty", "shares", "allocation", "amount", "balance",
        "principal", "count", "frequency", "volume", "votes", "students", "ects", "share", "proportion", "coefficient",
        "coefficients", "importance",
    ]) {
        Some(Role::Weight)
    } else {
        None
    }
}

/// "Points" and "Percent" can be scores or say how much an item counts. Next to a
/// weight column they are scores.
fn maybe_value(name: &str) -> bool {
    let lower = name.to_lowercase();
    role(name).is_none()
        && !lower.contains("weighted")
        && lower.split(|c: char| !c.is_alphabetic()).any(|w| ["points", "point", "percent", "percentage"].contains(&w))
}

/// "Max", "Points possible", "Out of", but not "Max drawdown" or "Score (out of 100)".
fn is_maximum(name: &str) -> bool {
    let lower = name.split('(').next().unwrap_or("").to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).collect();
    let has = |w: &str| words.contains(&w);
    (has("max") || has("maximum") || has("possible") || has("full") || (has("out") && has("of")))
        && words.iter().all(|w| {
            ["max", "maximum", "possible", "full", "out", "of", "total", "score", "scores", "mark", "marks", "point", "points", "pts", "grade"]
                .contains(w)
        })
}

fn header(fields: &[String]) -> Result<Option<(Layout, Header)>, String> {
    const RENAME: &str = "Name the columns \"value\" and \"weight\", or remove the header row and set order";
    // "Score (out of 100)" is a name; any other digit makes it a row.
    let has_digit = |f: &String| f.split('(').next().is_some_and(|f| f.chars().any(|c| c.is_ascii_digit()));
    if fields.iter().any(has_digit) {
        return Ok(None);
    }
    let one: Vec<String>;
    let single = fields.len() == 1;
    let columns: &[String] = if single {
        one = fields[0].split_whitespace().map(str::to_string).collect();
        &one
    } else {
        fields
    };
    if let Some(max) = columns.iter().find(|c| columns.len() > 1 && is_maximum(c)) {
        return Err(format!(
            "The column \"{}\" looks like the highest possible score, and scores are not divided by it here. Work out each percentage first (18 out of 20 is 90%) and enter it as the value. The weight is how much the item counts; if every point counts the same, that is the highest possible score. Name the columns \"value\" and \"weight\".",
            shorten(max)
        ));
    }
    let find = |r: Role| columns.iter().enumerate().filter(move |(_, c)| role(c) == Some(r)).map(|(i, _)| i);
    let (values, weights): (Vec<usize>, Vec<usize>) = (find(Role::Value).collect(), find(Role::Weight).collect());
    if single {
        // "Course Grade Credit Hours": the order is all that spaces can tell.
        let (Some(v), Some(w)) = (values.first(), weights.first()) else { return Ok(None) };
        let weight_first = w < v;
        let note = format!(
            "The first line was read as a header: the {} comes first.",
            if weight_first { "weight" } else { "value" }
        );
        return Ok(Some((Layout::Position, Header { weight_first, note })));
    }
    let count = columns.len();
    let scores: Vec<usize> = (0..count).filter(|i| maybe_value(&columns[*i])).collect();
    let missing = |known: &str, column: usize, other: &str| {
        Err(format!("The header row names the {known} (\"{}\") but not the {other}. {RENAME}.", shorten(&columns[column])))
    };
    // A column is never taken for the value or the weight only because it is left over:
    // it could be a maximum, a date or a result.
    let (value, weight) = match (&values[..], &weights[..], &scores[..]) {
        ([], [], _) => return Ok(None),
        ([v], [w], _) | ([], [w], [v]) => (*v, *w),
        ([v], [], _) => return missing("value", *v, "weight"),
        ([], [w], []) => return missing("weight", *w, "value"),
        _ => return Err(format!("The header row does not show which column is the value and which is the weight. {RENAME}.")),
    };
    let label = (0..count).find(|i| *i != value && *i != weight);
    let note = format!(
        "The first line was read as a header: \"{}\" is the value and \"{}\" the weight.",
        shorten(&columns[value]),
        shorten(&columns[weight])
    );
    Ok(Some((Layout::Columns { value, weight, label, count }, Header { weight_first: weight < value, note })))
}

fn mark(comma: CommaIs) -> Mark {
    match comma {
        CommaIs::Decimal => Mark::Comma,
        // A comma left inside a field comes from quotes: "1,500".
        _ => Mark::Point,
    }
}

const OPERATORS: [&str; 9] = ["/", "x", "×", "*", "+", "of", "over", "÷", "@"];
const CALCULATION: &str = "There is a calculation in the item. Work it out first (45 out of 50 is 90%), then enter the value and the weight";

const PLAIN: &str = "Enter plain numbers such as 90, 30%, $12.50 or 1500";

fn is_letter_grade(t: &str) -> bool {
    let mut letters = t.chars();
    matches!(letters.next(), Some('A'..='F'))
        && matches!(letters.next(), None | Some('+' | '-' | '−'))
        && letters.next().is_none()
}

/// Why a piece of text is not a number and what to enter instead.
fn explain(token: &str, reason: &str) -> String {
    let t = token.trim();
    let shown = shorten(t);
    let digit = t.chars().any(|c| c.is_ascii_digit());
    if t.is_empty() {
        "is empty".into()
    } else if digit && reason != NOT_A_NUMBER {
        // The number reader knows what is wrong. The guesses below are for the rest.
        format!("\"{shown}\" {reason}. {PLAIN}")
    } else if is_letter_grade(t) {
        format!("\"{shown}\" is a letter grade. Enter its grade points or percentage")
    } else if OPERATORS.contains(&t) {
        CALCULATION.into()
    } else if !digit {
        format!("\"{shown}\" is not a number. Leave out items that have no value yet")
    } else if t.starts_with('(') && t.ends_with(')') {
        format!("\"{shown}\" has brackets, which can also mean a negative number. Write the number without them, with a minus sign if it is negative")
    } else if t.starts_with(['–', '—']) {
        format!("\"{shown}\" starts with a dash. Write a minus sign directly before a negative number, as in -5")
    } else if t.contains('/') || t.contains('÷') {
        format!("\"{shown}\" looks like a fraction. Work it out first: 45/50 is 90%, and the weights 1/3 and 2/3 are the same as 1 and 2")
    } else if t.trim_start_matches(['-', '−', '–']).contains(['-', '−', '–']) {
        format!("\"{shown}\" could be a range or a subtraction. Enter one number")
    } else if t.contains(['*', '×', '+', '^', '=']) {
        format!("\"{shown}\" is a calculation. Put the value and the weight next to each other, separated by a comma or a space")
    } else {
        format!("\"{shown}\" {reason}. {PLAIN}")
    }
}

fn read_number(token: &str, comma: CommaIs) -> Result<Number, String> {
    number(token, mark(comma)).map_err(|reason| format!("{}.", explain(token, &reason)))
}

fn too_many(segment: &str, n: usize) -> String {
    format!(
        "\"{}\" has {n} numbers, but an item is one value and one weight. Put each item on its own line or end it with a semicolon, put a colon after a label with numbers in it (\"Room 12 34: 90 30\"), and leave out separators inside numbers (1500, not 1,500 or 1 500).",
        shorten(segment.trim())
    )
}

/// `word` is what else the item has: "A" in "A 90" can be a label or a letter grade.
fn no_weight(segment: &str, word: Option<&str>) -> String {
    let mut message = format!(
        "\"{}\" has only one number. Every item needs a value and a weight, as in \"Homework, 90, 30%\".",
        shorten(segment.trim())
    );
    if let Some(grade) = word.map(str::trim).filter(|w| is_letter_grade(w)) {
        message += &format!(" If \"{grade}\" is a letter grade, enter its grade points or percentage instead.");
    }
    message
}

/// The numbers in a label. They do not count, so it matters if they are data.
#[derive(Default)]
struct LabelNumbers {
    count: usize,
    /// Two numbers next to each other, like a value and a weight.
    pair: bool,
    /// The same with a word after them, like the label of the next item.
    pair_then_text: bool,
    /// A number with a unit, a sign, decimals or 5 digits, so not one that counts
    /// things, as in "Chapter 3 quiz".
    amount: bool,
}

/// `split`: also look for numbers inside words, as in "30|Exam" or "90/30".
fn label_numbers(label: &str, split: bool) -> LabelNumbers {
    let mut out = LabelNumbers::default();
    let mut after_number = false;
    let in_number = |c: char| c.is_alphanumeric() || is_currency(c) || matches!(c, '.' | ',' | '\'' | '’' | '+' | '-' | '−' | '–' | '%');
    for word in label.split_whitespace() {
        let date = is_date(word);
        // "90x30" is 90 and 30, but "3x" and "x3" are words.
        let times = |i: usize| {
            let digit = |c: Option<&u8>| c.is_some_and(u8::is_ascii_digit);
            i > 0 && matches!(word.as_bytes()[i], b'x' | b'X') && digit(word.as_bytes().get(i - 1)) && digit(word.as_bytes().get(i + 1))
        };
        let mut start = 0;
        let mut parts = Vec::new();
        for (i, c) in word.char_indices().filter(|_| split && !date) {
            if !in_number(c) || times(i) {
                parts.push(&word[start..i]);
                start = i + c.len_utf8();
            }
        }
        parts.push(&word[start..]);
        for part in parts {
            let part = part.trim_matches(|c: char| !in_number(c) || matches!(c, '.' | ','));
            if !part.chars().any(char::is_alphanumeric) || OPERATORS.contains(&part) {
                continue;
            }
            let digits = part.trim_start_matches(|c: char| matches!(c, '+' | '-' | '−') || is_currency(c));
            if date || !digits.starts_with(|c: char| c.is_ascii_digit()) || is_ordinal(part) {
                out.pair_then_text |= out.pair;
                after_number = false;
                continue;
            }
            out.count += 1;
            out.pair |= after_number;
            after_number = true;
            let counts = digits.len() == part.len()
                && part.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '–'))
                && !(part.len() > 4 && part.bytes().all(|b| b.is_ascii_digit()));
            out.amount |= !counts;
        }
        // "Homework 1: 5 problems"
        after_number &= !word.ends_with(':');
    }
    out
}

/// "2024-01-05", "1/5/2024" or "5.1.2024".
fn is_date(word: &str) -> bool {
    ['-', '/', '.'].iter().any(|sep| {
        let parts: Vec<&str> = word.trim_end_matches([',', '.']).split(*sep).take(4).collect();
        parts.len() == 3 && parts.iter().all(|p| (1..=4).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// "1st", "22nd"
fn is_ordinal(word: &str) -> bool {
    let end = word.trim_start_matches(|c: char| c.is_ascii_digit());
    end.len() < word.len() && ["st", "nd", "rd", "th"].contains(&end.to_lowercase().as_str())
}

/// "HW: 90 30 Exam" before the last colon: a colon with a number after it, but not 10:30.
fn has_inner_item(label: &str) -> bool {
    label.char_indices().filter(|(_, c)| *c == ':').any(|(i, _)| {
        let (before, after) = (&label[..i], &label[i + 1..]);
        let time = before.ends_with(|c: char| c.is_ascii_digit()) && after.starts_with(|c: char| c.is_ascii_digit());
        !time && after.split_whitespace().next().is_some_and(|w| label_numbers(w, false).count > 0)
    })
}

fn read_row(
    segment: &str,
    fields: &[String],
    layout: &Layout,
    reading: Reading,
    table: bool,
    label_note: &mut Option<String>,
) -> Result<Pair, String> {
    let read = |t: &str| read_number(t, reading.comma);
    let is_number = |t: &str| number(t, mark(reading.comma)).is_ok();
    if let [field] = fields {
        if matches!(layout, Layout::Columns { count, .. } if *count > 3) {
            return Err(format!("\"{}\" does not have the columns of the header row.", shorten(field)));
        }
        return read_words(field, reading, label_note);
    }
    let pair = |label: &str, first: Number, second: Number| Pair { label: clean(label), first, second, loose: false };
    if let Layout::Columns { value, weight, label, count } = layout {
        if fields.len() > *count {
            return Err(format!("\"{}\" has {} columns, but the header row has {count}. If a comma is part of a number, leave it out.", shorten(segment.trim()), fields.len()));
        }
        let get = |i: usize, what: &str| match fields.get(i).map(String::as_str) {
            None | Some("") => Err(format!("the {what} is empty in \"{}\". Leave out items that have no value or weight yet.", shorten(segment.trim()))),
            Some(t) => read(t),
        };
        let (v, w) = (get(*value, "value")?, get(*weight, "weight")?);
        let (first, second) = if weight < value { (w, v) } else { (v, w) };
        let name = label.and_then(|i| fields.get(i)).map_or("", String::as_str);
        note_label(name, label_note);
        return Ok(pair(name, first, second));
    }
    // "HW 90 30 Exam, 80, 70" is two items. In a table the borders are clear, so the
    // label is one, but the result says so.
    let mut check = |label: &str, last: bool| {
        let found = label_numbers(label, false);
        if table {
            note_label(label, label_note);
        } else if found.pair_then_text || (last && found.pair) {
            return Err(too_many(segment, found.count + 2));
        }
        Ok(())
    };
    // Numbers in all fields together, also in a field with more than one.
    let several = || {
        let count = |f: &String| if is_number(f) { 1 } else { f.split_whitespace().filter(|t| is_number(t)).count() };
        let n = fields.iter().map(count).sum();
        if n == 2 {
            format!("\"{}\" has only a space between two numbers, but another separator elsewhere. Separate all columns the same way, as in \"Homework, 90, 30%\".", shorten(segment.trim()))
        } else {
            too_many(segment, n)
        }
    };
    let crowded = |f: &str| !is_number(f) && f.split_whitespace().filter(|t| is_number(t)).count() > 1;
    let numbers = fields.iter().filter(|f| is_number(f)).count();
    match fields {
        [a, b] if numbers == 2 => Ok(pair("", read(a)?, read(b)?)),
        // "Homework: 90, 30%"
        [a, b] if is_number(b) => {
            if let Some((label, rest)) = a.rsplit_once(':') {
                if !rest.trim().is_empty() {
                    let first = read(rest)?;
                    if has_inner_item(label) {
                        return Err(too_many(segment, label_numbers(label, false).count + 2));
                    }
                    check(label, false)?;
                    return Ok(pair(label, first, read(b)?));
                }
            }
            match a.rsplit_once(char::is_whitespace) {
                Some((label, last)) if is_number(last) && !is_number(label) => Err(format!(
                    "\"{0}\" could be a label that ends in {last}, without a weight, or the label \"{1}\" with the value {last}. Write \"{1} {last}, {b}, weight\" or \"{1}, {last}, {b}\".",
                    shorten(segment.trim()),
                    shorten(&clean(label)),
                )),
                // "90pts, 3" and "1e400, 3" are wrong numbers, "2nd exam, 90" and "HW, 90" labels.
                _ if a.chars().any(char::is_alphabetic)
                    && (a.contains(char::is_whitespace) || is_ordinal(a) || label_numbers(a, false).count == 0) =>
                {
                    Err(no_weight(segment, Some(a)))
                }
                _ => Err(read(a).err().unwrap_or_else(|| no_weight(segment, None))),
            }
        }
        [_, b] if crowded(b) => Err(several()),
        [a, b] if is_number(a) && is_letter_grade(b) => Err(no_weight(segment, Some(b))),
        [_, b] => Err(read(b).err().unwrap_or_else(|| no_weight(segment, None))),
        [a, b, c] => {
            if let Some(i) = fields.iter().position(|f| f.is_empty()).filter(|i| *i > 0) {
                return Err(format!("column {} is empty in \"{}\". Leave out items that have no value or weight yet.", i + 1, shorten(segment.trim())));
            }
            match (is_number(a), is_number(b), is_number(c)) {
                (true, true, true) => Err(too_many(segment, 3)),
                (false, true, true) => check(a, false).and_then(|()| Ok(pair(a, read(b)?, read(c)?))),
                (true, true, false) if c.chars().any(char::is_alphabetic) => {
                    check(c, true).and_then(|()| Ok(pair(c, read(a)?, read(b)?)))
                }
                (true, false, true) if b.chars().any(char::is_alphabetic) => {
                    check(b, true).and_then(|()| Ok(pair(b, read(a)?, read(c)?)))
                }
                _ if crowded(b) || crowded(c) => Err(several()),
                (_, false, _) => Err(read(b).err().unwrap_or_default()),
                _ => Err(read(c).err().unwrap_or_default()),
            }
        }
        _ if numbers > 2 => Err(too_many(segment, numbers)),
        _ => Err(format!(
            "\"{}\" has {} columns. Use a label, a value and a weight, or add a header row that names the value and weight columns. Put a label that contains a comma in double quotes.",
            shorten(segment.trim()),
            fields.len()
        )),
    }
}

fn note_label(label: &str, note: &mut Option<String>) {
    if note.is_none() && label_numbers(label, false).pair_then_text {
        *note = Some(format!("\"{}\" was read as a label. The numbers in it do not count.", shorten(label)));
    }
}

/// Label, value and weight with only spaces between them.
fn read_words(text: &str, reading: Reading, label_note: &mut Option<String>) -> Result<Pair, String> {
    let read = |t: &str| read_number(t, reading.comma);
    let is_number = |t: &str| number(t, mark(reading.comma)).is_ok();
    let (label, rest) = match text.rsplit_once(':') {
        Some((label, rest)) => (Some(label), rest),
        None => (None, text),
    };
    // "30 %" is one number.
    let mut tokens: Vec<String> = Vec::new();
    for t in rest.split_whitespace() {
        match tokens.last_mut() {
            Some(last) if t == "%" => last.push('%'),
            _ => tokens.push(t.to_string()),
        }
    }
    if tokens.iter().any(|t| t.chars().count() == 1 && t.chars().all(is_currency)) {
        return Err(format!("\"{}\" has a currency sign on its own. Put it directly next to its number, as in $12.50.", shorten(text)));
    }
    let n = tokens.len();
    let numeric = tokens.iter().rev().take_while(|t| is_number(t)).count();
    // The last thing that is not a number.
    let word = tokens.iter().rev().find(|t| !is_number(t)).map(String::as_str);
    let odd = word.filter(|t| t.chars().any(|c| c.is_ascii_digit()) || OPERATORS.contains(t));
    if let Some(label) = label {
        return match (n, numeric) {
            (2, 2) => {
                let found = label_numbers(label, false);
                if found.pair_then_text || has_inner_item(label) {
                    return Err(too_many(text, found.count + 2));
                }
                Ok(Pair { label: clean(label), first: read(&tokens[0])?, second: read(&tokens[1])?, loose: false })
            }
            (1, 1) => Err(no_weight(text, None)),
            (_, k) if k == n && n > 2 => Err(too_many(text, n)),
            _ => Err(match tokens.iter().find(|t| !is_number(t)) {
                Some(t) => read(t).err().unwrap_or_default(),
                None => no_weight(text, None),
            }),
        };
    }
    if numeric < 2 {
        let count = tokens.iter().filter(|t| is_number(t)).count();
        let adjacent = tokens.windows(2).any(|w| is_number(&w[0]) && is_number(&w[1]));
        return Err(match (count, odd) {
            // "HW 90 30 Exam 80"
            (3.., _) if adjacent => too_many(text, count),
            (_, Some(t)) => read(t).err().unwrap_or_default(),
            (0, None) => match word.filter(|t| n == 1 && is_letter_grade(t)) {
                Some(t) => read(t).err().unwrap_or_default(),
                None => format!("\"{}\" has no numbers. {HINT}. A header row must name the value and the weight column.", shorten(text)),
            },
            (1, None) => no_weight(text, word),
            (_, None) if adjacent => format!(
                "\"{}\" has text after the numbers. Put the label first, then the value and the weight, and leave out units.",
                shorten(text)
            ),
            _ => format!(
                "\"{}\" has text between its numbers. Put the label first, then the value and the weight, leave out units, and put each item on its own line.",
                shorten(text)
            ),
        });
    }
    if numeric > 3 || (numeric == n && n > 2) {
        return Err(too_many(text, numeric));
    }
    let words = &tokens[..n - 2];
    let label = words.join(" ");
    let found = label_numbers(&label, true);
    if found.pair {
        return Err(too_many(text, found.count + 2));
    }
    if let Some(last) = words.last() {
        let after_number = words[..words.len() - 1].iter().any(|w| is_number(w));
        let dash = matches!(last.as_str(), "-" | "–" | "−" | "—");
        let operator = OPERATORS.contains(&last.as_str());
        if (operator || dash) && after_number {
            return Err(format!("{CALCULATION}: \"{}\".", shorten(text)));
        }
        if (operator || dash) && words.len() == 1 {
            return Err(format!(
                "\"{}\" starts with \"{last}\". Leave it out, or write a minus sign directly before a negative number.",
                shorten(text)
            ));
        }
    }
    if found.amount {
        return Err(too_many(text, found.count + 2));
    }
    if found.count > 0 {
        let numbers = if found.count == 1 { "number before them is" } else { "numbers before them are" };
        label_note.get_or_insert_with(|| {
            format!("\"{}\": the last two numbers are the value and the weight, and the {numbers} part of the label.", shorten(text))
        });
    }
    Ok(Pair { label: clean(&label), first: read(&tokens[n - 2])?, second: read(&tokens[n - 1])?, loose: numeric == 2 })
}

fn clean(label: &str) -> String {
    let label: String = label.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    label
        .trim()
        .trim_end_matches(|c: char| c.is_whitespace() || matches!(c, ':' | '=' | '-' | '–' | '—'))
        .to_string()
}
