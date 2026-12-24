//! Calendar dates as day counts, and reading one date from text.

pub const MIN_YEAR: i64 = 1900;
pub const MAX_YEAR: i64 = 2200;
/// Longest accepted date text, in characters.
pub const MAX_CHARS: usize = 40;

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November",
    "December",
];
const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// Days since 1970-01-01 in the Gregorian calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day(pub i64);

impl Day {
    /// None if there is no such date.
    pub fn new(y: i64, m: i64, d: i64) -> Option<Day> {
        let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
        let length = match m {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1..=12 => 31,
            _ => return None,
        };
        if !(1..=length).contains(&d) {
            return None;
        }
        // Years start in March, so that the leap day is the last day of a year.
        let (y, m) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
        let days = y * 365 + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (m * 153 + 2) / 5 + d - 1;
        Some(Day(days - 719_468))
    }

    pub fn plus(self, days: i64) -> Day {
        Day(self.0 + days)
    }

    fn ymd(self) -> (i64, i64, i64) {
        let days = self.0 + 719_468;
        let rest = days.rem_euclid(146_097);
        let year = (rest - rest / 1460 + rest / 36_524 - rest / 146_096) / 365;
        let rest = rest - (365 * year + year / 4 - year / 100);
        let m = (5 * rest + 2) / 153;
        let d = rest - (153 * m + 2) / 5 + 1;
        let y = days.div_euclid(146_097) * 400 + year;
        if m < 10 {
            (y, m + 3, d)
        } else {
            (y + 1, m - 9, d)
        }
    }

    pub fn weekday(self) -> &'static str {
        // 1970-01-01 was a Thursday.
        WEEKDAYS[(self.0 + 3).rem_euclid(7) as usize]
    }

    /// 2027-06-23
    pub fn iso(self) -> String {
        let (y, m, d) = self.ymd();
        format!("{y:04}-{m:02}-{d:02}")
    }

    /// 23 June 2027
    pub fn long(self) -> String {
        let (y, m, d) = self.ymd();
        format!("{d} {} {y}", MONTHS[(m - 1) as usize])
    }
}

/// The value for an error message, shortened if it is long.
pub fn quote(s: &str) -> String {
    let mut short: String = s.chars().take(MAX_CHARS).collect();
    if short.len() < s.len() {
        short.push('…');
    }
    format!("{short:?}")
}

fn digits(s: &str) -> Option<i64> {
    (!s.is_empty() && s.len() <= 4 && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten()
}

/// Reads one date. The note says how it was read, if that is not obvious.
pub fn parse(name: &str, text: &str) -> Result<(Day, Option<String>), String> {
    let text = text.trim();
    let q = quote(text);
    let how = "Write it as YYYY-MM-DD, such as 2026-09-16.";
    if text.is_empty() {
        return Err(format!("{name} is empty. {how}"));
    }
    if text.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("{name}: {q} is longer than {MAX_CHARS} characters. Enter one date. {how}"));
    }
    if text.contains(':') {
        return Err(format!(
            "{name}: {q} has a time of day. Enter only the date, as it was where you live, because a time zone can move it by a day. {how}"
        ));
    }
    let unreadable = || format!("{name}: {q} cannot be read as one date. {how} 16 Sep 2026 also works, with the month in English.");
    let missing = |what: &str| format!("{name}: {q} is not a full date: {what}. {how}");
    let no_such = || format!("{name}: {q} does not exist in the calendar. Check the day and the month. {how}");

    let (day, note) = if text.contains(|c: char| c.is_alphabetic()) {
        // One month name, a day and a year of four digits, in any order.
        if text.starts_with(['-', '/', '.', ',']) || ["--", "//", ".."].iter().any(|s| text.contains(s)) {
            return Err(unreadable());
        }
        let (mut month, mut day, mut year) = (None, None, None);
        for part in text.split([' ', ',', '-', '/', '.']).filter(|p| !p.is_empty()) {
            let lower = part.to_lowercase();
            let number = ["st", "nd", "rd", "th"].iter().find_map(|s| lower.strip_suffix(s)).unwrap_or(&lower);
            let slot = match digits(number) {
                Some(n) if number.len() == 4 && number == lower => (&mut year, n),
                Some(n) if number.len() <= 2 => (&mut day, n),
                Some(_) => return Err(unreadable()),
                // From three letters on, so that "Sept" works too.
                None => {
                    let found = MONTHS.iter().position(|m| lower.len() >= 3 && m.to_lowercase().starts_with(&lower));
                    (&mut month, found.ok_or_else(unreadable)? as i64 + 1)
                }
            };
            if slot.0.replace(slot.1).is_some() {
                // "4 March 26" has two numbers that could be the day.
                return Err(if year.is_none() { missing("the year needs four digits") } else { unreadable() });
            }
        }
        match (year, month, day) {
            (Some(y), Some(m), Some(d)) => (Day::new(y, m, d).ok_or_else(no_such)?, None),
            (None, Some(_), _) => return Err(missing("the year is missing")),
            (_, Some(_), None) => return Err(missing("the day is missing")),
            _ => return Err(unreadable()),
        }
    } else if text.len() == 8 && text.bytes().all(|b| b.is_ascii_digit()) {
        // YYYYMMDD. A date that ends with the year cannot pass: 20 and 19 are not months.
        let n: i64 = text.parse().map_err(|_| unreadable())?;
        let day = Day::new(n / 10_000, n / 100 % 100, n % 100).filter(|_| (MIN_YEAR..=MAX_YEAR).contains(&(n / 10_000)));
        (day.ok_or_else(unreadable)?, None)
    } else {
        let separator = text.chars().find(|c| ['-', '/', '.', ' '].contains(c)).ok_or_else(unreadable)?;
        let parts: Vec<&str> = text.split(separator).collect();
        let [a, b, c] = parts[..] else { return Err(unreadable()) };
        let (Some(x), Some(y), Some(z)) = (digits(a), digits(b), digits(c)) else { return Err(unreadable()) };
        match (a.len(), b.len(), c.len()) {
            (4, 1 | 2, 1 | 2) => (Day::new(x, y, z).ok_or_else(no_such)?, None),
            (1 | 2, 1 | 2, 4) => match (Day::new(z, x, y), Day::new(z, y, x)) {
                (Some(us), Some(eu)) if us != eu => {
                    return Err(format!(
                        "{name}: {q} could be {} ({}) or {} ({}). Enter the one you mean as YYYY-MM-DD.",
                        us.iso(),
                        us.long(),
                        eu.iso(),
                        eu.long()
                    ))
                }
                (Some(d), _) | (_, Some(d)) => (d, Some(format!("{name} {q} was read as {} ({}).", d.iso(), d.long()))),
                _ => return Err(no_such()),
            },
            (1 | 2, 1 | 2, 1 | 2) => return Err(missing("the year needs four digits")),
            _ => return Err(unreadable()),
        }
    };
    if !(MIN_YEAR..=MAX_YEAR).contains(&day.ymd().0) {
        return Err(format!("{name}: {q} is out of range. The year must be from {MIN_YEAR} to {MAX_YEAR}. {how}"));
    }
    Ok((day, note))
}
