//! Reads lists of hours ("8, 8:30, 7.5", "Mon-Fri 8, Sat 7h 30m"), single durations, rates and
//! multipliers. Text with two plausible readings is an error, or a note says which one was used.

/// Durations are counted in 1/90000 hour, so that minutes, seconds and 0.0001 hour are all exact.
pub const HOUR: i64 = 90_000;
const MINUTE: i64 = HOUR / 60;
pub const DAY: i64 = 24 * HOUR;
pub const WEEK: i64 = 7 * DAY;
pub const MAX_CHARS: usize = 1000;
/// Rates and multipliers are counted in millionths.
pub const MILLION: i64 = 1_000_000;

pub const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// For messages: at most 40 characters.
fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", s.get(..end).unwrap_or_default()),
        None => s.to_string(),
    }
}

/// 7:30, or 7:19:48 if it is not a whole number of minutes.
pub fn clock(units: i64) -> String {
    let seconds = (units.abs() + HOUR / 7200) / (HOUR / 3600);
    let sign = if units < 0 && seconds > 0 { "-" } else { "" };
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if s == 0 { format!("{sign}{h}:{m:02}") } else { format!("{sign}{h}:{m:02}:{s:02}") }
}

#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Num(String),
    Word(String),
    Dash,
    /// , ; | or a tab
    Sep(char),
    Newline,
    Slash,
}

struct Token {
    kind: Kind,
    space_before: bool,
}

fn tokens(name: &str, text: &str) -> Result<Vec<Token>, String> {
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name} is too long: at most {MAX_CHARS} characters."));
    }
    let mut out: Vec<Token> = Vec::new();
    let mut chars = text.chars().peekable();
    let mut space_before = false;
    while let Some(c) = chars.next() {
        let kind = match c {
            '\n' => Kind::Newline,
            ',' | ';' | '|' | '\t' => Kind::Sep(c),
            c if c.is_whitespace() => {
                space_before = true;
                continue;
            }
            '/' => Kind::Slash,
            '-' | '\u{2010}'..='\u{2015}' | '\u{2212}' => Kind::Dash,
            // After the name of a day: "Mon: 8", "Mon = 8".
            ':' | '=' if matches!(out.last(), Some(Token { kind: Kind::Word(_), .. })) => {
                space_before = true;
                continue;
            }
            c if c.is_ascii_digit() || (c == '.' && chars.peek().is_some_and(char::is_ascii_digit)) => {
                let mut s = String::from(c);
                while let Some(&next) = chars.peek() {
                    let mut ahead = chars.clone();
                    ahead.next();
                    let digit_follows = ahead.peek().is_some_and(char::is_ascii_digit);
                    if next.is_ascii_digit() || (matches!(next, '.' | ',' | ':') && digit_follows) {
                        s.push(next);
                    } else if next != '.' {
                        break;
                    }
                    chars.next();
                }
                Kind::Num(s)
            }
            c if c.is_alphabetic() => {
                let mut s: String = c.to_lowercase().collect();
                while let Some(next) = chars.next_if(|c| c.is_alphabetic() || *c == '.') {
                    if next != '.' {
                        s.extend(next.to_lowercase());
                    }
                }
                Kind::Word(s)
            }
            '+' => return Err(format!("{name}: + is not possible. Add up the shifts of one day yourself and enter one value for it.")),
            c => return Err(format!("{name}: the character {c:?} is not understood. {FORMAT}")),
        };
        out.push(Token { kind, space_before });
        space_before = false;
    }
    Ok(out)
}

pub const FORMAT: &str = "Write one value for each day, as in 8, 8:30, 7.5, 7h 30m, or with the days, as in Mon-Fri 8, Sat 4:30.";

fn weekday(word: &str) -> Option<usize> {
    Some(match word {
        "monday" | "mon" | "mo" => 0,
        "tuesday" | "tues" | "tue" | "tu" => 1,
        "wednesday" | "weds" | "wed" | "we" => 2,
        "thursday" | "thurs" | "thur" | "thu" | "th" => 3,
        "friday" | "fri" | "fr" => 4,
        "saturday" | "sat" | "sa" => 5,
        "sunday" | "sun" | "su" => 6,
        _ => return None,
    })
}

fn is_hours(word: &str) -> bool {
    matches!(word, "h" | "hr" | "hrs" | "hour" | "hours")
}

fn is_minutes(word: &str) -> bool {
    matches!(word, "m" | "min" | "mins" | "minute" | "minutes")
}

enum Value {
    /// The number as written, and whether "h" follows it.
    Hours(String, bool),
    /// Already clear.
    Exact(i64),
}

struct Item {
    /// The days it is for; empty if they are not named.
    days: Vec<usize>,
    value: Value,
}

struct Items {
    items: Vec<Item>,
    /// "46 per week"
    weekly: bool,
    /// Something other than ; | tab and new line stands between two items.
    loose: bool,
}

fn whole(s: &str) -> Option<i64> {
    if s.len() > 9 || !s.bytes().all(|b| b.is_ascii_digit()) { None } else { s.parse().ok() }
}

fn unknown_word(name: &str, word: &str) -> String {
    let shown = shorten(word);
    match word {
        "am" | "pm" | "a" | "p" | "to" | "until" => format!("{name}: enter hours worked, not start and end times. From 9:00 to 17:30 with an unpaid break of 30 minutes is 8:00."),
        "s" | "t" => format!("{name}: \"{shown}\" can be two days. Write at least two letters, such as Tu, Th, Sa or Su."),
        "sick" | "holiday" | "vacation" | "pto" | "leave" | "ill" => format!("{name}: \"{shown}\" is not understood. Paid leave does not count as hours worked for overtime. Enter 0 for a day off."),
        _ => format!("{name}: \"{shown}\" is not understood. {FORMAT}"),
    }
}

fn items(name: &str, text: &str) -> Result<Items, String> {
    let all = tokens(name, text)?;
    let kind = |i: usize| all.get(i).map(|t| &t.kind);
    let word = |i: usize| match kind(i) {
        Some(Kind::Word(w)) => Some(w.as_str()),
        _ => None,
    };
    let mut out = Items { items: Vec::new(), weekly: false, loose: false };
    let mut i = 0;
    // Separators since the last item, to find empty entries.
    let (mut seps, mut newlines, mut comma) = (0, 0, false);
    while let Some(token) = all.get(i) {
        match &token.kind {
            Kind::Sep(c) => {
                (seps, comma) = (seps + 1, comma || *c == ',');
                i += 1;
                continue;
            }
            Kind::Newline => {
                newlines += 1;
                i += 1;
                continue;
            }
            _ => {}
        }
        // "46 per week", "46 a week", "46/week", "46 weekly", "46 total"
        if !out.items.is_empty() && seps + newlines == 0 {
            let skip = usize::from(matches!(kind(i), Some(Kind::Slash)) || matches!(word(i), Some("per" | "a")));
            if matches!(word(i + skip), Some("week" | "wk")) || (skip == 0 && matches!(word(i), Some("weekly" | "total"))) {
                out.weekly = true;
                i += skip + 1;
                continue;
            }
        }
        let mut days = Vec::new();
        if let Some(first) = word(i).and_then(weekday) {
            i += 1;
            let range = matches!(kind(i), Some(Kind::Dash)) || matches!(word(i), Some("to"));
            if let Some(last) = word(i + 1).and_then(weekday).filter(|_| range) {
                i += 2;
                days = (0..7).map(|n| (first + n) % 7).take((last + 7 - first) % 7 + 1).collect();
            } else {
                days.push(first);
            }
        }
        if days.is_empty() {
            if (seps > usize::from(!out.items.is_empty()) || (seps == 0 && newlines > 1 && !out.items.is_empty())) && !out.items.iter().any(|i| !i.days.is_empty()) {
                return Err(format!("{name} has an empty entry. Write 0 for a day without work, so that the days stay in order."));
            }
        }
        if !out.items.is_empty() {
            out.loose |= comma || seps + newlines == 0;
        }
        let value = match kind(i) {
            Some(Kind::Num(n)) => {
                i += 1;
                if word(i).is_some_and(is_hours) {
                    i += 1;
                    let minutes = match (kind(i), all.get(i)) {
                        (Some(Kind::Num(m)), Some(t)) if word(i + 1).is_some_and(is_minutes) || (!t.space_before && word(i + 1).is_none_or(|w| !is_hours(w))) => Some(m),
                        _ => None,
                    };
                    if let Some(m) = minutes {
                        let named = word(i + 1).is_some_and(is_minutes);
                        i += 1 + usize::from(named);
                        match (whole(n), whole(m)) {
                            (Some(h), Some(min)) if min < 60 && (named || m.len() == 2) && h <= 100_000 => Value::Exact(h * HOUR + min * MINUTE),
                            _ => return Err(format!("{name}: \"{}h{}\" is not clear. Write hours and minutes as 7h 30m or 7:30.", shorten(n), shorten(m))),
                        }
                    } else {
                        Value::Hours(n.clone(), true)
                    }
                } else if word(i).is_some_and(is_minutes) {
                    i += 1;
                    match whole(n) {
                        Some(m) if m <= 1_000_000 => Value::Exact(m * MINUTE),
                        _ => return Err(format!("{name}: \"{} min\" is not clear. Write whole minutes, or hours and minutes as 7:30.", shorten(n))),
                    }
                } else {
                    Value::Hours(n.clone(), false)
                }
            }
            Some(Kind::Word(w)) if w == "off" => {
                i += 1;
                Value::Exact(0)
            }
            Some(Kind::Word(w)) => return Err(unknown_word(name, w)),
            Some(Kind::Dash) if days.is_empty() && !out.items.is_empty() && seps + newlines == 0 => {
                return Err(format!("{name}: enter hours worked, not start and end times. From 9:00 to 17:30 with an unpaid break of 30 minutes is 8:00."));
            }
            Some(Kind::Dash) => return Err(format!("{name}: the - is not clear. Write Mon 8 or Mon: 8, and 0 for a day without work. Hours cannot be negative.")),
            Some(Kind::Slash) => return Err(format!("{name}: / is not understood. {FORMAT}")),
            _ => return Err(format!("{name}: a day has no hours after its name. {FORMAT}")),
        };
        out.items.push(Item { days, value });
        (seps, newlines, comma) = (0, 0, false);
    }
    Ok(out)
}

/// Digits with at most one point, as millionths of `scale`, rounded to the nearest unit.
fn decimal(s: &str, scale: i64) -> Option<i64> {
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if !digits(int) || !digits(frac) || int.len() > 9 || (int.is_empty() && frac.is_empty()) {
        return None;
    }
    let frac: String = frac.chars().chain("000000000".chars()).take(9).collect();
    let value = i128::from(int.parse::<i64>().unwrap_or(0)) * 1_000_000_000 + i128::from(frac.parse::<i64>().ok()?);
    i64::try_from((value * i128::from(scale) + 500_000_000) / 1_000_000_000).ok()
}

fn fraction(s: &str) -> &str {
    s.split_once('.').map_or("", |(_, f)| f)
}

/// One duration. `proof` is a value in the same list whose fraction cannot be minutes, such as 7.75.
fn duration(name: &str, value: &Value, proof: Option<&str>, notes: &mut Vec<String>) -> Result<i64, String> {
    let (text, unit) = match value {
        Value::Exact(units) => return Ok(*units),
        Value::Hours(text, unit) => (text, *unit),
    };
    let shown = shorten(text);
    let unclear = || format!("{name}: \"{shown}\" is not clear. Write hours as 8, 7.5, 7:30 or 7h 30m.");
    if text.contains(':') {
        let parts: Vec<&str> = text.split(':').collect();
        if let [h, m] = parts[..] {
            if m.len() == 1 && whole(h).is_some() && whole(m).is_some() {
                return Err(format!("{name}: \"{shown}\" is not clear. Write {h}:0{m} or {h}:{m}0."));
            }
        }
        let number = |s: &str| whole(s).filter(|_| s.len() == 2);
        let (h, m, s) = match parts[..] {
            [h, m] => (whole(h), number(m), Some(0)),
            [h, m, s] => (whole(h), number(m), number(s)),
            _ => return Err(unclear()),
        };
        return match (h, m, s) {
            (Some(h), Some(m @ 0..=59), Some(s @ 0..=59)) if h <= 100_000 => Ok(h * HOUR + m * MINUTE + s * (MINUTE / 60)),
            (Some(_), Some(_), Some(_)) => Err(format!("{name}: \"{shown}\" has more than 59 minutes or seconds after a colon. Write decimal hours with a point, such as 7.75.")),
            _ => Err(unclear()),
        };
    }
    let plain = text.replace(',', ".");
    let units = decimal(&plain, HOUR).ok_or_else(unclear)?;
    if text.contains(',') {
        note(notes, format!("{name}: {shown} was read as {}, with a decimal comma.", shorten(&plain)));
    }
    let frac = fraction(&plain);
    if !unit && frac.len() == 2 && frac < "60" && frac != "00" {
        let whole_part = plain.split('.').next().unwrap_or("0");
        if let Some(proof) = proof {
            note(notes, format!("{name}: {shown} was read as decimal hours, {}, like {proof} in the same list.", clock(units)));
        } else if frac == "50" || frac == "25" {
            note(notes, format!("{name}: {shown} was read as decimal hours, {}. For hours and minutes write {whole_part}:{frac}.", clock(units)));
        } else {
            return Err(format!("{name}: \"{shown}\" is not clear. Write {whole_part}:{frac} for {whole_part} hours {frac} minutes, or {plain}h for decimal hours ({}).", clock(units)));
        }
    } else if !unit && matches!(frac, "1" | "2" | "3" | "4") {
        note(notes, format!("{name}: {shown} was read as decimal hours, {}, not as {}:{frac}0.", clock(units), plain.split('.').next().unwrap_or("0")));
    }
    Ok(units)
}

/// The same note once is enough.
fn note(notes: &mut Vec<String>, text: String) {
    if !notes.contains(&text) {
        notes.push(text);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Hours {
    /// Hours in the order they were written. `days` is empty if the days are not named.
    List { hours: Vec<i64>, days: Vec<usize> },
    Total(i64),
}

const ONE_WEEK: &str = "Enter one workweek at a time. Under US law hours may not be averaged over two or more weeks.";

pub fn hours(name: &str, text: &str, notes: &mut Vec<String>) -> Result<Hours, String> {
    let Items { mut items, weekly, loose } = items(name, text)?;
    if items.is_empty() {
        return Err(format!("{name}: no hours found. {FORMAT}"));
    }
    let named = items.iter().filter(|i| !i.days.is_empty()).count();
    if named != 0 && named != items.len() {
        return Err(format!("{name}: some values have the name of a day and others do not. Name every day or none. {FORMAT}"));
    }

    // Commas without a space: separators, or decimal commas?
    let commas = |v: &Value| match v {
        Value::Hours(s, false) => s.matches(',').count(),
        _ => 0,
    };
    if named == 0 && items.iter().any(|i| commas(&i.value) > 0) {
        if let [Item { value: Value::Hours(text, _), .. }] = &items[..] {
            let parts: Vec<&str> = text.split(',').collect();
            let certain = text.contains([':', '.']);
            let decimals = parts.len() % 2 == 0 && parts.iter().skip(1).step_by(2).all(|p| matches!(*p, "5" | "25" | "50" | "75" | "00"));
            if !certain && (parts.len() == 2 || decimals) {
                let points: Vec<String> = parts.chunks(2).map(|p| p.join(".")).collect();
                return Err(format!(
                    "{name}: the commas in \"{}\" are not clear. For {} days put a space after each comma: {}. For decimal hours write points: {}.",
                    shorten(text), parts.len(), shorten(&parts.join(", ")), shorten(&points.join(", "))
                ));
            }
            items = parts.iter().map(|p| Item { days: Vec::new(), value: Value::Hours(p.to_string(), false) }).collect();
        } else if loose {
            return Err(format!("{name}: the commas are not clear, because some have a space after them and others do not. Put a space after each comma between two days, and write decimals with a point: 7.5, 8, 8."));
        }
    }

    let proof = items.iter().find_map(|i| match &i.value {
        Value::Hours(s, _) if !s.contains(':') => Some(s.replace(',', ".")).filter(|s| fraction(s).len() == 2 && fraction(s) >= "60"),
        _ => None,
    });
    let mut read: Vec<(Option<usize>, i64)> = Vec::new();
    for item in &items {
        let units = duration(name, &item.value, proof.as_deref(), notes)?;
        if item.days.is_empty() {
            read.push((None, units));
        }
        read.extend(item.days.iter().map(|d| (Some(*d), units)));
    }

    if let [(day, units)] = read[..] {
        if weekly || (day.is_none() && units > DAY) {
            if day.is_some() {
                return Err(format!("{name}: give either the total of the week, such as 46, or hours for each day, not both."));
            }
            if units > WEEK {
                return Err(format!("{name}: {} is more than the 168 hours of a week. For 7 hours 30 minutes write 7:30.", clock(units)));
            }
            return Ok(Hours::Total(units));
        }
    } else if weekly {
        return Err(format!("{name}: give either the total of the week, such as 46, or hours for each day, not both."));
    }
    if named == 0 && read.len() > 7 {
        return Err(format!("{name} has {} values, but a week has 7 days. {ONE_WEEK}", read.len()));
    }
    if let Some((_, units)) = read.iter().find(|(_, u)| *u > DAY) {
        return Err(format!("{name}: {} is more than the 24 hours of a day. For the total of a week enter only that one value. {ONE_WEEK}", clock(*units)));
    }
    let days: Vec<usize> = read.iter().filter_map(|(d, _)| *d).collect();
    for (i, day) in days.iter().enumerate() {
        if days[..i].contains(day) {
            return Err(format!("{name} has two values for {}. Add up the shifts of one day. {ONE_WEEK}", DAYS[*day]));
        }
    }
    Ok(Hours::List { hours: read.iter().map(|(_, u)| *u).collect(), days })
}

/// One duration, such as a limit: "40", "7:30", "7.5h", "40 per week" if `weekly`.
pub fn single(name: &str, text: &str, weekly: bool, notes: &mut Vec<String>) -> Result<i64, String> {
    let read = items(name, text)?;
    match &read.items[..] {
        [item] if item.days.is_empty() && (weekly || !read.weekly) => {
            if matches!(&item.value, Value::Hours(s, _) if s.matches(',').count() > 1) {
                return Err(format!("{name}: enter one value, such as 8 or 7:30."));
            }
            duration(name, &item.value, None, notes)
        }
        _ => Err(format!("{name}: enter one value, such as 8 or 7:30.")),
    }
}

/// A duration with an optional sign.
pub fn signed(name: &str, text: &str, notes: &mut Vec<String>) -> Result<i64, String> {
    let text = text.trim();
    let minus = text.strip_prefix(['-', '\u{2212}', '\u{2013}']);
    let units = single(name, minus.or(text.strip_prefix('+')).unwrap_or(text), false, notes)?;
    Ok(if minus.is_some() { -units } else { units })
}

/// Digits with a decimal point or comma and thousands separators, as millionths.
fn number(name: &str, text: &str, example: &str, notes: &mut Vec<String>) -> Result<i64, String> {
    let shown = shorten(text);
    let unclear = || format!("{name}: \"{shown}\" is not clear. Write a number such as {example}.");
    if text.chars().count() > 40 || !text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',')) {
        return Err(unclear());
    }
    let plain = match (text.matches(',').count(), text.split_once(',')) {
        (0, _) => text.to_string(),
        (1, Some((int, frac))) if !text.contains('.') && frac.len() == 3 => {
            return Err(format!("{name}: the comma in \"{shown}\" can separate thousands or decimals. Write {int}{frac} or {int}.{frac}."));
        }
        (1, _) if !text.contains('.') => {
            let plain = text.replace(',', ".");
            notes.push(format!("{name}: {shown} was read as {plain}, with a decimal comma."));
            plain
        }
        _ => {
            let int = text.split('.').next().unwrap_or("");
            let grouped = int.split(',').enumerate().all(|(i, g)| if i == 0 { (1..=3).contains(&g.len()) } else { g.len() == 3 });
            if !grouped || text.split('.').skip(1).any(|f| f.contains(',')) {
                return Err(unclear());
            }
            text.replace(',', "")
        }
    };
    if fraction(&plain).len() > 6 {
        return Err(format!("{name}: \"{shown}\" has more than 6 decimals."));
    }
    decimal(&plain, MILLION).ok_or_else(unclear)
}

pub const MAX_RATE: i64 = 10_000;

/// "$25", "25.50", "25 per hour": the currency sign, and the rate in millionths.
pub fn rate(name: &str, text: &str, notes: &mut Vec<String>) -> Result<(String, i64), String> {
    let text = text.trim();
    let shown = shorten(text);
    let start = text.find(|c: char| c.is_ascii_digit() || c == '.').unwrap_or(text.len());
    let (before, rest) = text.split_at(start);
    let (value, after) = rest.split_at(rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(rest.len()));
    if before.contains(['-', '\u{2212}']) {
        return Err(format!("{name}: \"{shown}\" is negative. Enter pay per hour, such as 25."));
    }
    let sign = |s: &str| ["$", "€", "£", "¥", "₹"].contains(&s);
    let (before, mut after) = (before.trim(), after.trim().to_lowercase());
    let mut currency = before.to_string();
    if let Some(c) = after.chars().next().filter(|c| before.is_empty() && sign(&c.to_string())) {
        currency = c.to_string();
        after = after.strip_prefix(c).unwrap_or_default().trim().to_string();
    }
    if !(currency.is_empty() || sign(&currency)) || !["", "/h", "/hr", "/hour", "per hour", "an hour", "hourly", "/ hour", "/ h"].contains(&after.as_str()) {
        return Err(format!("{name}: \"{shown}\" is not understood. Enter pay per hour as a number, such as 25 or $25.50. A weekly salary must first be divided by the hours it is for."));
    }
    let rate = number(name, value, "25 or 25.50", notes)?;
    if rate == 0 || rate > MAX_RATE * MILLION {
        return Err(format!("{name} must be above 0 and at most {MAX_RATE} per hour. Leave it empty for hours only."));
    }
    Ok((currency, rate))
}

/// "1.5", "1.5x" or "150%", in millionths.
pub fn multiplier(name: &str, text: &str, notes: &mut Vec<String>) -> Result<i64, String> {
    let text = text.trim();
    let (value, percent) = match text.strip_suffix('%') {
        Some(value) => (value.trim(), true),
        None => (text.trim_matches(['x', 'X', '×']).trim(), false),
    };
    let mut n = number(name, value, "1.5", notes)?;
    if percent {
        n /= 100;
    }
    if !(MILLION..=10 * MILLION).contains(&n) {
        return Err(format!("{name}: \"{}\" is outside 1 to 10. Write the full rate for these hours: 1.5 or 150% for time and a half, 2 or 200% for double time.", shorten(text)));
    }
    Ok(n)
}

/// Whole minutes: "30", "30 min", "0:30".
pub fn minutes(name: &str, text: &str, max: i64) -> Result<i64, String> {
    let text = text.trim();
    let value = match whole(text) {
        Some(m) => Some(m.saturating_mul(MINUTE)),
        None if text.contains(['.', ',']) => None,
        None => single(name, text, false, &mut Vec::new()).ok(),
    };
    value.filter(|v| *v <= max * MINUTE && v % MINUTE == 0).ok_or_else(|| format!("{name}: \"{}\" is not possible. Enter whole minutes from 0 to {max}, such as 30.", shorten(text)))
}
