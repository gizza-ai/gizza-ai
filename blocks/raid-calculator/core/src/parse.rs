//! Reads the disks: `6x4TB`, `4 TB x 6`, `4, 4, 8 TB` and `2x4TB + 1x8TB`. Refuses everything else.
use gizza_ai_number_text::{read, shorten};

pub const MAX_DISKS: u64 = 1000;
pub const MAX_CHARS: usize = 10_000;
/// 1 MB to 500 TB per disk.
const MIN_BYTES: u128 = 1_000_000;
const MAX_BYTES: u128 = 500_000_000_000_000;
const FORMS: &str = "Write for example \"6x4TB\", \"4 TB x 6\", \"4, 4, 8 TB\" or \"2x4TB, 1x8TB\".";

/// Disks of one size, as written.
#[derive(Clone, Debug, PartialEq)]
pub struct Batch {
    pub count: u64,
    pub bytes: u128,
    /// `4 TB`
    pub size: String,
}

#[derive(Debug, PartialEq)]
pub struct Disks {
    pub batches: Vec<Batch>,
    pub notes: Vec<String>,
}

/// One item of the list; the unit can come from the last item.
struct Item<'a> {
    text: &'a str,
    count: u64,
    number: &'a str,
    unit: &'a str,
    size_first: bool,
}

fn quote(text: &str) -> String {
    format!("\"{}\"", shorten(text, 40))
}

/// (name, bytes)
fn unit(text: &str) -> Option<(&'static str, u128)> {
    Some(match text.to_ascii_lowercase().as_str() {
        "mb" => ("MB", 1_000_000),
        "gb" => ("GB", 1_000_000_000),
        "tb" => ("TB", 1_000_000_000_000),
        "mib" => ("MiB", 1 << 20),
        "gib" => ("GiB", 1 << 30),
        "tib" => ("TiB", 1 << 40),
        _ => return None,
    })
}

/// A plain decimal number of units in bytes, rounded to whole bytes.
fn to_bytes(plain: &str, unit: u128) -> Option<u128> {
    let (whole, fraction) = plain.split_once('.').unwrap_or((plain, ""));
    let fraction = fraction.trim_end_matches('0');
    if whole.len() > 12 || fraction.len() > 15 {
        return None;
    }
    let scale = 10u128.pow(fraction.len() as u32);
    let digits: u128 = format!("{whole}{fraction}").parse().ok()?;
    Some((digits * unit + scale / 2) / scale)
}

fn in_range(bytes: Option<u128>) -> Option<u128> {
    bytes.filter(|b| (MIN_BYTES..=MAX_BYTES).contains(b))
}

/// A number and what follows it: `4 TB` is ("4", "TB").
fn split_size(text: &str) -> (&str, &str) {
    let end = text.find(|c: char| !c.is_ascii_digit() && c != '.' && c != ',').unwrap_or(text.len());
    let (number, rest) = text.split_at(end);
    (number.trim(), rest.trim())
}

/// `6 disks of 4 TB` or `6 drives 4 TB`: the number and the size.
fn in_words(text: &str) -> Option<(&str, &str)> {
    let (count, rest) = text.split_once(char::is_whitespace)?;
    let (word, size) = rest.trim_start().split_once(char::is_whitespace)?;
    let known = ["disk", "disks", "drive", "drives", "hdd", "hdds", "ssd", "ssds"].iter().any(|w| word.eq_ignore_ascii_case(w));
    let size = size.trim_start();
    let size = size.get(..3).filter(|s| s.eq_ignore_ascii_case("of ")).map_or(size, |_| size[3..].trim_start());
    (known && count.bytes().all(|b| b.is_ascii_digit()) && !size.contains(['x', 'X', '×', '*'])).then_some((count, size))
}

/// `2x4TB 2x8TB` and `4TB 4TB and 8TB`: every word is a complete disk.
fn complete_words(text: &str) -> Option<Vec<&str>> {
    let words: Vec<&str> = text.split_whitespace().filter(|w| !w.eq_ignore_ascii_case("and")).collect();
    let complete = |w: &&str| {
        let size = match w.split_once(['x', 'X', '×', '*']) {
            Some((count, size)) if !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()) => size,
            Some(_) => return false,
            None => w,
        };
        let (number, name) = split_size(size);
        !number.is_empty() && !number.contains(',') && unit(name).is_some()
    };
    (words.len() > 1 && words.iter().all(complete)).then_some(words)
}

fn item(text: &str) -> Result<Item<'_>, String> {
    let parts: Vec<&str> = match in_words(text) {
        Some((count, size)) => vec![count, size],
        None => text.split(['x', 'X', '×', '*']).map(str::trim).collect(),
    };
    if parts.iter().any(|p| p.starts_with(['-', '−', '–'])) {
        return Err(format!("disks: {} is negative. {FORMS}", quote(text)));
    }
    let (count, size, size_first) = match parts[..] {
        [size] => (None, size, false),
        [a, b] if split_size(a).1.is_empty() => (Some(a), b, false),
        [a, b] if split_size(b).1.is_empty() => (Some(b), a, true),
        [a, b] if [a, b].iter().any(|p| split_size(p).0.is_empty()) => {
            return Err(format!("disks: {} has text that is not read. {FORMS}", quote(text)))
        }
        [_, _] => return Err(format!("disks: {} has two sizes and no number of disks. {FORMS}", quote(text))),
        _ => return Err(format!("disks: {} could not be read. {FORMS}", quote(text))),
    };
    let (number, unit) = split_size(size);
    if number.is_empty() {
        return Err(format!("disks: {} has no disk size in the expected place. {FORMS}", quote(text)));
    }
    let count = match count {
        None => 1,
        Some(c) if !c.is_empty() && c.bytes().all(|b| b.is_ascii_digit()) => match c.parse::<u64>() {
            Ok(0) => return Err(format!("disks: {} is zero disks. The number must be 1 or more.", quote(text))),
            Ok(n) if n <= MAX_DISKS => n,
            _ => return Err(format!("disks: {} has more than {MAX_DISKS} disks, the most this tool takes.", quote(text))),
        },
        Some(_) => return Err(format!("disks: {} needs a whole number of disks, such as 6x4TB.", quote(text))),
    };
    Ok(Item { text, count, number, unit, size_first })
}

/// A comma with a digit on both sides can be a decimal mark, a thousands separator or a list.
fn tight_comma(text: &str) -> bool {
    text.split(',').zip(text.split(',').skip(1)).any(|(a, b)| a.ends_with(|c: char| c.is_ascii_digit()) && b.starts_with(|c: char| c.is_ascii_digit()))
}

/// `4,4,8 TB` can only be a list: whole numbers of one or two digits that could all be disks.
fn tight_list(text: &str) -> Option<Vec<&str>> {
    let (numbers, _) = split_size(text);
    let sizes: Option<Vec<u32>> =
        numbers.split(',').map(|n| n.parse().ok().filter(|v| n.len() <= 2 && !n.starts_with('0') && *v > 0)).collect();
    let sizes = sizes.filter(|s| s.len() >= 3)?;
    (sizes.iter().max()? <= &(sizes.iter().min()? * 10)).then(|| text.split(',').collect())
}

fn comma_error(text: &str) -> String {
    let (_, last) = text.rsplit_once(',').unwrap_or((text, ""));
    let advice = if split_size(last).0.len() == 3 { "1920 GB without a separator" } else { "3.84 TB with a point" };
    format!(
        "disks: the comma in {} can be part of a number or stand between two disks. For one size write it like {advice}; for a list put a space after each comma, such as \"4, 4, 8 TB\".",
        quote(text)
    )
}

/// Splits at line breaks, semicolons, plus signs and commas. A separator at the end of a line is fine.
fn split_items(text: &str) -> Result<Vec<&str>, String> {
    let mut items = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let line = line.strip_suffix([',', ';']).unwrap_or(line);
        let mut start = 0;
        let mut ends: Vec<(usize, usize)> = Vec::new();
        for (i, c) in line.char_indices() {
            let digit_before = line[..i].ends_with(|c: char| c.is_ascii_digit());
            let digit_after = line[i + c.len_utf8()..].starts_with(|c: char| c.is_ascii_digit());
            if matches!(c, ';' | '+') || (c == ',' && !(digit_before && digit_after)) {
                ends.push((start, i));
                start = i + c.len_utf8();
            }
        }
        ends.push((start, line.len()));
        for (a, b) in ends {
            let part = line[a..b].trim();
            if part.is_empty() {
                return Err(format!("disks: there is a separator without a disk next to it in {}. {FORMS}", quote(line)));
            }
            match complete_words(part) {
                Some(words) => items.extend(words),
                None => items.push(part),
            }
        }
    }
    Ok(items)
}

/// What Windows shows for a disk of a usual size: `3.64 TB` for 4 TB.
fn windows_figure(number: &str, unit: &str) -> Option<&'static str> {
    const SOLD: [(&str, f64); 24] = [
        ("250 GB", 0.25), ("500 GB", 0.5), ("1 TB", 1.0), ("2 TB", 2.0), ("3 TB", 3.0), ("4 TB", 4.0), ("5 TB", 5.0),
        ("6 TB", 6.0), ("8 TB", 8.0), ("10 TB", 10.0), ("12 TB", 12.0), ("14 TB", 14.0), ("16 TB", 16.0),
        ("18 TB", 18.0), ("20 TB", 20.0), ("22 TB", 22.0), ("24 TB", 24.0), ("26 TB", 26.0), ("28 TB", 28.0),
        ("30 TB", 30.0), ("32 TB", 32.0), ("36 TB", 36.0), ("40 TB", 40.0), ("44 TB", 44.0),
    ];
    let binary = match unit {
        "GB" => (1u64 << 30) as f64,
        "TB" => (1u64 << 40) as f64,
        _ => return None,
    };
    let digits = number.bytes().filter(u8::is_ascii_digit).count();
    let places = number.split_once('.').map_or(0, |(_, f)| f.len());
    if digits < 3 || places > 3 {
        return None;
    }
    let value: f64 = number.parse().ok()?;
    let step = 10f64.powi(-(places as i32));
    // Windows cuts digits off, other programs round.
    SOLD.iter().find(|(_, tb)| {
        let shown = tb * 1e12 / binary;
        value < shown + step * 0.5 && value > shown - step
    }).map(|(name, _)| *name)
}

pub fn disks(text: &str) -> Result<Disks, String> {
    let text = text.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if text.is_empty() {
        return Err(format!("disks: enter the disks of the array. {FORMS}"));
    }
    if text.chars().count() > MAX_CHARS {
        return Err(format!("disks: the list is longer than {MAX_CHARS} characters. Write equal disks as \"100x4TB\"."));
    }
    let mut notes = Vec::new();
    let mut parts = split_items(text)?;
    if let ([only], true) = (&parts[..], parts.iter().any(|p| tight_comma(p))) {
        let only = *only;
        parts = tight_list(only).ok_or_else(|| comma_error(only))?;
        notes.push(format!("{} was read as a list of {} disks.", quote(only), parts.len()));
    }
    if let Some(part) = parts.iter().find(|p| tight_comma(p)) {
        return Err(comma_error(part));
    }
    let items = parts.into_iter().map(item).collect::<Result<Vec<_>, _>>()?;

    // Either every size has its unit, or only the last one and it counts for all.
    let bare = items.iter().filter(|i| i.unit.is_empty()).count();
    let last = items.last().map_or("", |i| i.unit);
    let shared = bare > 0 && bare == items.len() - 1 && !last.is_empty() && !items.iter().any(|i| i.size_first);
    if let Some(i) = items.iter().find(|i| i.unit.is_empty() && !shared) {
        return Err(if items.len() == 1 {
            format!("disks: {} has no unit. Add it: \"6x4TB\" is 6 disks of 4 TB. Units are MB, GB, TB, MiB, GiB and TiB.", quote(i.text))
        } else {
            format!("disks: {} has no unit. Give every disk a unit (\"4 TB, 4 TB, 8 TB\"), or only the last one if it is the same for all (\"4, 4, 8 TB\").", quote(i.text))
        });
    }

    let mut batches: Vec<Batch> = Vec::new();
    let mut total = 0;
    for i in &items {
        let written = if shared { last } else { i.unit };
        let Some((name, factor)) = unit(written) else {
            let letter = written.to_ascii_uppercase();
            return Err(if let Some(t) = ["T", "G", "M"].into_iter().find(|t| letter == *t || letter == format!("{t}I")) {
                format!("disks: {} can mean {t}B or {t}iB (some programs write 3.6T for a disk of 4 TB). Write {t}B for the size on the box, or {t}iB.", quote(i.text))
            } else {
                format!("disks: {} is not understood after the size in {}. Units are MB, GB, TB, MiB, GiB and TiB, and no other words are read. {FORMS}", quote(written), quote(i.text))
            });
        };
        let number = read(i.number).map_err(|_| format!("disks: {} is not a disk size. {FORMS}", quote(i.text)))?;
        let other = number.alternative.as_deref().filter(|a| in_range(to_bytes(a, factor)).is_some());
        let bytes = in_range(to_bytes(&number.plain, factor));
        if let (Some(other), Some(_)) = (other, bytes) {
            return Err(format!("disks: {} can be {} {name} or {other} {name}. Write it as one of these.", quote(i.text), tidy(&number.plain)));
        }
        let bytes = bytes.ok_or_else(|| format!("disks: {} is outside the sizes this tool takes, 1 MB to 500 TB per disk.", quote(i.text)))?;
        if written.ends_with('b') && written.starts_with(|c: char| c.is_ascii_uppercase()) {
            push(&mut notes, format!("\"{written}\" was read as {name}, in bytes; disks are not sold in bits."));
        }
        let size = format!("{} {name}", tidy(&number.plain));
        if let Some(sold) = windows_figure(tidy(&number.plain), name) {
            push(&mut notes, format!("{size} was taken as written, in powers of 1000. It is also what Windows shows for a disk sold as {sold}; if you read it there, enter {sold}."));
        }
        total += i.count;
        match batches.iter_mut().find(|b| b.size == size) {
            Some(b) => b.count += i.count,
            None => batches.push(Batch { count: i.count, bytes, size }),
        }
    }
    if total > MAX_DISKS {
        return Err(format!("disks: {total} disks are more than {MAX_DISKS}, the most this tool takes."));
    }
    let sizes = || batches.iter().map(|b| b.bytes);
    if shared && sizes().max() > sizes().min().map(|m| m * 50) {
        return Err(format!("disks: the sizes are very different for one shared unit ({last}). Give every disk its own unit, such as \"500 GB, 1 TB\"."));
    }
    Ok(Disks { batches, notes })
}

fn push(notes: &mut Vec<String>, note: String) {
    if !notes.contains(&note) {
        notes.push(note);
    }
}

/// `4.00` as `4`
fn tidy(plain: &str) -> &str {
    if plain.contains('.') { plain.trim_end_matches('0').trim_end_matches('.') } else { plain }
}
