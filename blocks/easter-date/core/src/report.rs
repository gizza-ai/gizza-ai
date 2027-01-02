//! The result as text.

use crate::{parse::Years, Church, Date, Dates, Day, Outcome, YearResult};

/// Years named in a sentence.
const MAX_NAMED: usize = 10;

/// "a, b and c", at most MAX_NAMED of them.
fn named<T: ToString>(list: &[T]) -> String {
    let list: Vec<String> = list.iter().map(T::to_string).collect();
    match &list[..] {
        [one] => one.clone(),
        l if l.len() > MAX_NAMED => format!("{} and {} more", l[..MAX_NAMED].join(", "), l.len() - MAX_NAMED),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
        [] => String::new(),
    }
}

fn get(dates: &Option<Dates>, day: &Day) -> Option<Date> {
    dates.as_ref().and_then(|d| d.get(day.key)).copied()
}

/// "5 weeks later"
fn later(weeks: i64) -> String {
    match weeks {
        0 => "same day".into(),
        1 => "1 week".into(),
        n => format!("{n} weeks"),
    }
}

/// The day that the answer is about: the chosen one, or Easter.
fn main_day(days: &[Day], all: bool) -> Day {
    days.iter().copied().find(|d| !all || d.days_from_easter == 0).unwrap_or(crate::DAYS[4])
}

fn answer_lines(church: Church, days: &[Day], all: bool, years: &[YearResult]) -> Vec<String> {
    let day = main_day(days, all);
    let easter = day.days_from_easter == 0;
    let name = if easter { "Easter" } else { day.name };
    let mut lines = Vec::new();
    if let [y] = years {
        let full = |d: Date| format!("{} {} {}", day.weekday, d.long(), d.year);
        if let Some(d) = get(&y.western, &day) {
            lines.push(format!("Western {name} {}: {}.", y.year, full(d)));
        }
        if let (Some(d), Some(j)) = (get(&y.orthodox, &day), get(&y.orthodox_in_julian_calendar, &day)) {
            let label = if day.kept_by == Church::Western {
                format!("{name} {} counted from Orthodox Easter", y.year)
            } else {
                format!("Orthodox {name} {}", y.year)
            };
            lines.push(format!("{label}: {} ({} in the Julian calendar).", full(d), j.long()));
        }
        if church == Church::Both {
            lines.push(match y.orthodox_weeks_later {
                0 => "Western and Orthodox Easter are on the same day.".into(),
                n => format!("Orthodox Easter is {} later than Western Easter.", later(n)),
            });
        }
        return lines;
    }
    let side = match church {
        Church::Both => "Western and Orthodox ",
        Church::Western => "Western ",
        Church::Orthodox => "Orthodox ",
    };
    let side = if day.kept_by == Church::Western && church == Church::Orthodox { "" } else { side };
    let run = years.windows(2).all(|w| w[1].year == w[0].year + 1);
    lines.push(match years {
        [first, .., last] if run => format!("{side}{name}, {} to {} ({} years).", first.year, last.year, years.len()),
        _ => format!("{side}{name} in {} years.", years.len()),
    });
    if church == Church::Both {
        let same: Vec<i64> = years.iter().filter(|y| y.orthodox_weeks_later == 0).map(|y| y.year).collect();
        lines.push(match same.len() {
            0 => "Western and Orthodox Easter are never on the same day in these years.".into(),
            n => format!("Western and Orthodox Easter are on the same day in {n} of them: {}.", named(&same)),
        });
    }
    lines
}

pub fn answer(church: Church, days: &[Day], all: bool, years: &[YearResult]) -> String {
    let mut text = answer_lines(church, days, all, years).join(" ");
    if years.len() > 1 {
        text.push_str(" The dates are in years.");
    }
    text
}

pub fn notes(church: Church, days: &[Day], all: bool, years: &Years) -> Vec<String> {
    let mut notes = Vec::new();
    let has = |key: &str| days.iter().any(|d| d.key == key);
    if church.orthodox() {
        let lent = "Orthodox Lent begins on Clean Monday, 48 days before Easter.";
        let counted = "is a day of the Western church, which Orthodox churches generally do not keep. The Orthodox date is only counted from Orthodox Easter.";
        if all {
            notes.push(format!("Ash Wednesday and Corpus Christi are days of the Western church, which Orthodox churches generally do not keep. Their Orthodox dates are only counted from Orthodox Easter. {lent}"));
        } else if has("ash_wednesday") {
            notes.push(format!("Ash Wednesday {counted} {lent}"));
        } else if has("corpus_christi") {
            notes.push(format!("Corpus Christi {counted}"));
        }
    }
    if church.western() {
        let moved = match (has("ascension"), has("corpus_christi")) {
            (true, true) => "Ascension and Corpus Christi are",
            (true, false) => "Ascension is",
            (false, true) => "Corpus Christi is",
            _ => "",
        };
        if !moved.is_empty() {
            notes.push(format!("{moved} given on the traditional Thursday. In some countries, the Catholic church celebrates on the Sunday after it."));
        }
        if years.list.iter().any(|&y| y <= 1752) {
            notes.push("Not every Western country used the Gregorian calendar at once. Britain and its colonies kept the Julian calendar and its Easter until 1752: for them, use the Orthodox reckoning with its Julian date.".into());
        }
    }
    if church.orthodox() && years.list.iter().any(|&y| y <= 1922) {
        notes.push("Russia used the Julian calendar until 1918 and Greece until 1923, so older records there show the Julian date.".into());
    }
    if !years.reversed.is_empty() {
        notes.push(format!("The later year came first in {}. The list begins with the earlier year.", named(&years.reversed)));
    }
    if !years.repeated.is_empty() {
        notes.push(format!("Entered more than once, but listed once: {}.", named(&years.repeated)));
    }
    notes
}

/// Columns with two spaces between them.
fn table(rows: &[Vec<String>]) -> String {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let widths: Vec<usize> =
        (0..columns).map(|c| rows.iter().filter_map(|r| r.get(c)).map(|s| s.chars().count()).max().unwrap_or(0).min(80)).collect();
    let lines: Vec<String> = rows
        .iter()
        .map(|r| r.iter().zip(&widths).map(|(s, &w)| format!("{s:<w$}")).collect::<Vec<_>>().join("  ").trim_end().to_string())
        .collect();
    lines.join("\n")
}

fn star(day: &Day, orthodox: bool) -> &'static str {
    if orthodox && day.kept_by == Church::Western { "*" } else { "" }
}

impl Outcome {
    /// The whole result for a person.
    pub fn report(&self) -> String {
        let mut blocks = vec![answer_lines(self.church, &self.days, self.all, &self.years).join("\n")];
        match &self.years[..] {
            [y] => {
                if self.all {
                    blocks.extend(self.one_year(y));
                }
            }
            _ => {
                blocks.push(self.overview());
                if self.all {
                    blocks.extend(self.all_days());
                }
            }
        }
        if !self.notes.is_empty() {
            // The first note explains the star in the tables.
            let star = if self.all && self.church.orthodox() { "* " } else { "" };
            blocks.push(format!("Notes\n{star}{}", self.notes.join("\n")));
        }
        blocks.join("\n\n")
    }

    fn one_year(&self, y: &YearResult) -> Vec<String> {
        let mut blocks = Vec::new();
        for (title, dates, orthodox) in [("Western", &y.western, false), ("Orthodox", &y.orthodox, true)] {
            if dates.is_none() {
                continue;
            }
            let mut rows = vec![vec![format!("{title} {}", y.year), "Gregorian".into()]];
            if orthodox {
                rows[0].push("Julian".into());
            }
            for day in &self.days {
                let Some(d) = get(dates, day) else { continue };
                let mut row = vec![format!("{}{}", day.name, star(day, orthodox)), format!("{} {}", &day.weekday[..3], d.short())];
                if let Some(j) = get(&y.orthodox_in_julian_calendar, day).filter(|_| orthodox) {
                    row.push(j.short());
                }
                rows.push(row);
            }
            blocks.push(table(&rows));
        }
        blocks
    }

    /// One line per year for Easter, or for the chosen day.
    fn overview(&self) -> String {
        let day = main_day(&self.days, self.all);
        let mut head = vec!["Year".to_string()];
        if self.church.western() {
            head.push("Western".into());
        }
        if self.church.orthodox() {
            head.extend(["Orthodox".into(), "(Julian)".into()]);
        }
        if self.church == Church::Both {
            head.push("Later by".into());
        }
        let mut rows = vec![head];
        for y in &self.years {
            let mut row = vec![y.year.to_string()];
            for date in [get(&y.western, &day), get(&y.orthodox, &day)].into_iter().flatten() {
                row.push(format!("{} {}", &day.weekday[..3], date.short()));
            }
            row.extend(get(&y.orthodox_in_julian_calendar, &day).map(Date::short));
            if self.church == Church::Both {
                row.push(later(y.orthodox_weeks_later));
            }
            rows.push(row);
        }
        table(&rows)
    }

    /// A table per church: a line per year, a column per day.
    fn all_days(&self) -> Vec<String> {
        let mut blocks = Vec::new();
        for (title, orthodox) in [("Western church, all days", false), ("Orthodox church, all days (Gregorian dates)", true)] {
            if !(if orthodox { self.church.orthodox() } else { self.church.western() }) {
                continue;
            }
            let days: Vec<&Day> = self.days.iter().filter(|d| orthodox || d.kept_by != Church::Orthodox).collect();
            let mut rows = vec![std::iter::once("Year".to_string()).chain(days.iter().map(|d| format!("{}{}", d.column, star(d, orthodox)))).collect()];
            for y in &self.years {
                let dates = if orthodox { &y.orthodox } else { &y.western };
                let mut row = vec![y.year.to_string()];
                row.extend(days.iter().filter_map(|d| get(dates, d)).map(Date::short));
                rows.push(row);
            }
            blocks.push(format!("{title}\n{}", table(&rows)));
        }
        blocks
    }
}
