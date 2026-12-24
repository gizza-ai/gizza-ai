//! calendar-link-generate core: "Add to calendar" links for Google Calendar, Outlook.com,
//! Microsoft 365 and Yahoo from the details of one event. No clock, no I/O.
//!
//! None of these services documents its links. The parameters follow
//! github.com/InteractionDesignFoundation/add-event-to-calendar-docs (last checked there on
//! 2026-08-19), except for some points about Yahoo, found by running the link parser and event
//! form that calendar.yahoo.com served on 2026-12-24 (bundle_epoch_calendar.js 1.0.2120):
//! a time ending in Z is converted to the user's zone (the docs say it is not), and text is
//! URL-decoded twice, with plus signs turned into spaces in between, and then read as HTML.
mod when;
#[cfg(test)]
mod tests;

use jiff::{civil, tz, Timestamp};
use serde::Serialize;
use std::fmt::Write;
use when::{quoted, Written, Zone};
pub use when::{MAX_YEAR, MIN_YEAR};

/// Longest link produced. Google refuses a request above about 16,000 characters.
pub const MAX_LINK: usize = 8000;
/// Above this some email and chat programs cut links off.
pub const LONG_LINK: usize = 2000;
/// 366 days.
pub const MAX_MINUTES: i64 = 366 * DAY_MINUTES;
pub const DEFAULT_MINUTES: i64 = 60;
const DAY_MINUTES: i64 = 1440;

/// Everything as text, as typed.
#[derive(Default, Clone, Copy)]
pub struct Input<'a> {
    pub title: &'a str,
    pub start: &'a str,
    pub end: &'a str,
    pub duration_minutes: &'a str,
    pub all_day: bool,
    pub timezone: &'a str,
    pub location: &'a str,
    pub description: &'a str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Links {
    pub title: String,
    /// The event's date and time in words, to check against.
    pub when: String,
    /// ISO 8601. For an all-day event a date.
    pub start: String,
    /// For an all-day event the last day.
    pub end: String,
    pub all_day: bool,
    pub google: String,
    pub outlook: String,
    pub office365: String,
    pub yahoo: String,
    pub notes: Vec<String>,
}

impl Links {
    pub fn named(&self) -> [(&'static str, &str); 4] {
        [
            ("Google Calendar", &self.google),
            ("Outlook.com", &self.outlook),
            ("Microsoft 365", &self.office365),
            ("Yahoo Calendar", &self.yahoo),
        ]
    }

    /// One line of HTML for an email or web page. The links have no quotes or angle brackets.
    pub fn html(&self) -> String {
        let anchors = self.named().map(|(name, url)| format!("<a href=\"{}\">{name}</a>", url.replace('&', "&amp;")));
        format!("Add to calendar: {}", anchors.join(" | "))
    }
}

/// One end of a timed event. `unix` is None for a floating time.
#[derive(Clone, Copy)]
struct Moment {
    local: civil::DateTime,
    unix: Option<i64>,
    offset: i32,
}

enum Span {
    /// First and last day.
    Days(civil::Date, civil::Date),
    Times(Moment, Moment),
}

fn day_name(d: civil::Date) -> String {
    d.strftime("%A, %-d %B %Y").to_string()
}

fn clock(t: civil::Time) -> String {
    let format = if t.second() == 0 { "%H:%M" } else { "%H:%M:%S" };
    t.strftime(format).to_string()
}

fn offset_text(seconds: i32) -> String {
    let minutes = seconds.abs() / 60;
    format!("{}{:02}:{:02}", if seconds < 0 { '-' } else { '+' }, minutes / 60, minutes % 60)
}

fn local_at(unix: i64, offset: i32) -> civil::DateTime {
    let t = Timestamp::from_second(unix).expect("years are limited to 1969 to 2101");
    tz::Offset::from_seconds(offset).expect("offsets are under a day").to_datetime(t)
}

/// The instant at which a clock `offset` seconds east of UTC shows `local`.
fn unix_at(local: civil::DateTime, offset: i32) -> i64 {
    let days = i64::from(local.date().duration_since(civil::date(1970, 1, 1)).as_secs() / 86_400);
    let t = local.time();
    days * 86_400 + i64::from(t.hour()) * 3600 + i64::from(t.minute()) * 60 + i64::from(t.second()) - i64::from(offset)
}

impl Zone {
    fn name(&self) -> &str {
        match self {
            Zone::Named { name, .. } => name,
            Zone::Fixed(_) => "UTC offset",
            Zone::Floating => "floating",
        }
    }

    fn at(&self, unix: i64) -> Moment {
        let offset = match self {
            Zone::Named { tz, .. } => tz.to_offset(Timestamp::from_second(unix).expect("years are limited")).seconds(),
            Zone::Fixed(offset) => *offset,
            Zone::Floating => 0,
        };
        Moment { local: local_at(unix, offset), unix: Some(unix), offset }
    }
}

/// Where the clocks of `zone` show `local`. `after` is the start of the event, when reading the end.
fn resolve(field: &str, local: civil::DateTime, zone: &Zone, after: Option<i64>, notes: &mut Vec<String>) -> Result<Moment, String> {
    let (name, tz) = match zone {
        Zone::Floating => return Ok(Moment { local, unix: None, offset: 0 }),
        Zone::Fixed(offset) => return Ok(Moment { local, unix: Some(unix_at(local, *offset)), offset: *offset }),
        Zone::Named { name, tz } => (name, tz),
    };
    let at = |offset: tz::Offset| Moment { local, unix: Some(unix_at(local, offset.seconds())), offset: offset.seconds() };
    match tz.to_ambiguous_timestamp(local).offset() {
        tz::AmbiguousOffset::Unambiguous { offset } => Ok(at(offset)),
        tz::AmbiguousOffset::Gap { before, .. } => {
            let moved = zone.at(unix_at(local, before.seconds())).local;
            Err(format!(
                "{field}: {} on {} does not exist in {name}, because the clocks go forward then. The time after the change is {}.",
                clock(local.time()), local.date(), moved.strftime("%Y-%m-%d %H:%M")
            ))
        }
        tz::AmbiguousOffset::Fold { before, after: later } => {
            let (first, second) = (at(before), at(later));
            let use_second = after.is_some_and(|start| first.unix.is_some_and(|u| u <= start));
            let (used, other, which) = if use_second { (second, first, "second") } else { (first, second, "first") };
            notes.push(format!(
                "{field}: {} happens twice on {} in {name}, because the clocks go back. The {which} one was used. For the other, write {}{}.",
                clock(local.time()), local.date(), local.strftime("%Y-%m-%d %H:%M"), offset_text(other.offset)
            ));
            Ok(used)
        }
    }
}

fn duration(text: &str) -> Result<Option<i64>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let whole = text.len() <= 9 && text.bytes().all(|b| b.is_ascii_digit());
    match text.parse::<i64>() {
        Ok(n) if whole && (1..=MAX_MINUTES).contains(&n) => Ok(Some(n)),
        _ => Err(format!("duration_minutes: {} is not a whole number from 1 to {MAX_MINUTES}. For 1 hour 30 minutes write 90.", quoted(text))),
    }
}

fn days_between(a: civil::Date, b: civil::Date) -> i64 {
    b.duration_since(a).as_secs() / 86_400
}

fn all_day_span(input: &Input, start: Written, end: Option<Written>, minutes: Option<i64>, notes: &mut Vec<String>) -> Result<Span, String> {
    let Some(first) = start.date else { return Err(missing_date()) };
    if start.offset.is_some() || end.is_some_and(|e| e.offset.is_some()) {
        return Err("An all-day event has no UTC offset. Write only the date in start and end, such as 2027-03-10.".into());
    }
    if start.time.is_none() && end.is_some_and(|e| e.time.is_some()) && !input.all_day {
        return Err("start has no time, but end has one. Add the time to start, or leave it out of both for an all-day event.".into());
    }
    let midnight = civil::Time::midnight();
    let last = match (end, minutes) {
        (Some(end), _) => {
            let Some(mut last) = end.date else {
                return Err("An all-day event needs a date in end, the last day, such as 2027-03-12. Or leave end out for one day.".into());
            };
            // Ending at midnight at the start of a day does not include that day.
            if end.time == Some(midnight) && last > first {
                let written = last;
                last = last.yesterday().expect("later than another date");
                notes.push(format!("end is 00:00 on {written}, so {last} was used as the last day."));
            }
            last
        }
        (None, Some(n)) if n % DAY_MINUTES != 0 => {
            return Err("An all-day event lasts whole days. Leave duration_minutes out and give the last day in end.".into());
        }
        (None, minutes) => {
            let more = minutes.map_or(0, |n| n / DAY_MINUTES - 1);
            first.checked_add(jiff::Span::new().days(more)).map_err(|e| e.to_string())?
        }
    };
    if last < first {
        return Err(format!("end ({last}) is before start ({first})."));
    }
    let days = days_between(first, last) + 1;
    if days - 1 > MAX_MINUTES / DAY_MINUTES {
        return Err(format!("The last day would be {} days after the start. At most 366 are possible: check the years.", days - 1));
    }
    if [start.time, end.and_then(|e| e.time)].iter().flatten().any(|t| *t != midnight) {
        notes.push("This is an all-day event, so the times in start and end were left out.".into());
    }
    if start.time.is_none() && !input.all_day {
        notes.push("start has no time, so this is an all-day event. Add a time if it is not.".into());
    }
    if days > 1 {
        notes.push(format!("The last day, {last}, is included."));
        notes.push("Yahoo cannot show an all-day event of several days from a link. There it runs from midnight to midnight.".into());
    }
    Ok(Span::Days(first, last))
}

/// 2:30 to 14:30.
fn later_half(t: civil::Time) -> civil::Time {
    civil::time((t.hour() + 12) % 24, t.minute(), t.second(), 0)
}

fn missing_date() -> String {
    "start has no date. Write the date and time, such as 2027-03-10 14:00.".into()
}

fn timed_span(input: &Input, start: Written, end: Option<Written>, minutes: Option<i64>, notes: &mut Vec<String>) -> Result<(Span, Zone), String> {
    let (Some(date), Some(time)) = (start.date, start.time) else { return Err(missing_date()) };
    let zone = match (when::zone(input.timezone)?, start.offset) {
        (Some(Zone::Floating), Some(_)) => {
            return Err("start has a UTC offset, but timezone is floating. Leave out one of them.".into());
        }
        (Some(zone), _) => zone,
        (None, Some(offset)) => Zone::Fixed(offset),
        (None, None) => {
            return Err("timezone is missing. Set the time zone of the event, such as America/New_York or Europe/London. For the same clock time in every zone, set it to floating.".into());
        }
    };
    // A written offset fixes the instant; the zone then only says how to show it.
    let place = |field: &str, local: civil::DateTime, offset: Option<i32>, after: Option<i64>, notes: &mut Vec<String>| match offset {
        None => resolve(field, local, &zone, after, notes),
        Some(_) if matches!(zone, Zone::Floating) => Err(format!("{field} has a UTC offset, but timezone is floating. Leave out one of them.")),
        Some(offset) => {
            let moment = zone.at(unix_at(local, offset));
            if moment.offset != offset {
                let shown = if let Zone::Fixed(o) = zone { format!("UTC{}", offset_text(o)) } else { zone.name().to_string() };
                notes.push(format!(
                    "{field}: {} at UTC{} is {} in {shown}. If you meant {} in {shown}, leave the offset out.",
                    local.strftime("%Y-%m-%d %H:%M"), offset_text(offset), moment.local.strftime("%Y-%m-%d %H:%M"), clock(local.time())
                ));
            }
            Ok(moment)
        }
    };
    let from = place("start", date.to_datetime(time), start.offset, None, notes)?;

    // Seconds between two moments; clock time if floating.
    let seconds = |a: &Moment, b: &Moment| match (a.unix, b.unix) {
        (Some(a), Some(b)) => b - a,
        _ => unix_at(b.local, 0) - unix_at(a.local, 0),
    };
    let to = match (end, minutes) {
        (Some(end), _) => {
            let Some(end_time) = end.time else {
                return Err("end has no time, but start has one. Add the time to end, or leave it out of both for an all-day event.".into());
            };
            // A time alone is on the day of start, as written.
            let end_date = end.date.unwrap_or(date);
            let to = place("end", end_date.to_datetime(end_time), end.offset, from.unix, notes)?;
            let length = seconds(&from, &to);
            if length <= 0 {
                let next = date.tomorrow().map_err(|e| e.to_string())?;
                return Err(if length == 0 {
                    "start and end are the same. Give a later end, or duration_minutes.".into()
                } else if end.date.is_none() {
                    let evening = if end.bare_hour { format!(" For the afternoon or evening write {}.", clock(later_half(end_time))) } else { String::new() };
                    format!("end ({}) is before start ({}). If the event ends the next day, write end as {next} {}.{evening}", clock(end_time), clock(time), clock(end_time))
                } else {
                    format!("end ({}) is before start ({}).", to.local.strftime("%Y-%m-%d %H:%M"), from.local.strftime("%Y-%m-%d %H:%M"))
                });
            }
            if let Some(n) = minutes.filter(|n| n * 60 != length) {
                return Err(format!("end and duration_minutes do not agree: the event lasts {} minutes until end, not {n}. Leave out one of them.", length / 60));
            }
            to
        }
        (None, minutes) => {
            if minutes.is_none() {
                notes.push(format!("No end was given, so the event lasts {DEFAULT_MINUTES} minutes."));
            }
            let length = minutes.unwrap_or(DEFAULT_MINUTES) * 60;
            match from.unix {
                Some(unix) => zone.at(unix + length),
                None => Moment { local: local_at(unix_at(from.local, 0) + length, 0), ..from },
            }
        }
    };
    if seconds(&from, &to) > MAX_MINUTES * 60 {
        return Err("The event would last more than 366 days, the most possible: check the dates.".into());
    }
    for (field, written) in [("start", Some(start)), ("end", end)] {
        if let Some(t) = written.filter(|w| w.bare_hour).and_then(|w| w.time) {
            notes.push(format!("{field}: the time was read as {} in the morning. For the afternoon or evening write {}.", clock(t), clock(later_half(t))));
        }
    }
    if matches!(zone, Zone::Floating) {
        notes.push("Floating time: everyone gets the same clock time in their own time zone.".into());
    }
    if input.timezone.trim().eq_ignore_ascii_case("GMT") && date.month() > 3 && date.month() < 11 {
        notes.push("GMT was read as UTC+0. In summer the clocks in the United Kingdom are an hour ahead of it: for UK time use Europe/London.".into());
    }
    Ok((Span::Times(from, to), zone))
}

fn when_text(span: &Span, zone: Option<&Zone>) -> String {
    match span {
        Span::Days(first, last) if first == last => format!("{}, all day", day_name(*first)),
        Span::Days(first, last) => format!("{} to {}, all day ({} days)", day_name(*first), day_name(*last), days_between(*first, *last) + 1),
        Span::Times(from, to) => {
            let mut text = format!("{}, {} to ", day_name(from.local.date()), clock(from.local.time()));
            if to.local.date() != from.local.date() {
                let _ = write!(text, "{}, ", day_name(to.local.date()));
            }
            text.push_str(&clock(to.local.time()));
            let offsets = if from.offset == to.offset {
                format!("UTC{}", offset_text(from.offset))
            } else {
                format!("UTC{} to UTC{}", offset_text(from.offset), offset_text(to.offset))
            };
            let _ = match zone {
                Some(Zone::Named { name, .. }) => write!(text, " in {name} ({offsets})"),
                Some(Zone::Fixed(0)) => write!(text, " UTC"),
                Some(Zone::Fixed(_)) => write!(text, " ({offsets})"),
                _ => write!(text, " in each person's own time zone"),
            };
            text
        }
    }
}

/// Everything but letters, digits and `-._~` as %XX (RFC 3986), so that spaces, plus signs,
/// quotes and brackets survive every program the link passes through.
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

/// Yahoo decodes twice and turns plus signs into spaces in between, so `+` and `%` need a second
/// layer. Everything else comes out the same after one or two rounds. Then it reads the text as
/// HTML, also twice.
fn encode_yahoo(text: &str) -> String {
    let mut pieces = text.split('&');
    let mut safe = pieces.next().unwrap_or("").to_string();
    for rest in pieces {
        safe.push_str(if is_entity(rest) { "&amp;amp;" } else { "&" });
        safe.push_str(rest);
    }
    encode(&safe.replace('%', "%25").replace('+', "%2B"))
}

/// `<b>`, `</a>`, `<br/>`: an angle bracket that starts a tag, not "a < b".
fn has_tag(text: &str) -> bool {
    text.split('<').skip(1).any(|s| s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/') && s.contains('>'))
}

/// The names that HTML also reads without a semicolon, even at the start of a longer word: in a
/// web address `&region=eu` becomes `®ion=eu`. WHATWG HTML, named character references.
const ENTITIES: &str = "\
AElig AMP Aacute Acirc Agrave Aring Atilde Auml COPY Ccedil ETH Eacute Ecirc Egrave Euml GT Iacute Icirc \
Igrave Iuml LT Ntilde Oacute Ocirc Ograve Oslash Otilde Ouml QUOT REG THORN Uacute Ucirc Ugrave Uuml Yacute \
aacute acirc acute aelig agrave amp aring atilde auml brvbar ccedil cedil cent copy curren deg divide eacute \
ecirc egrave eth euml frac12 frac14 frac34 gt iacute icirc iexcl igrave iquest iuml laquo lt macr micro middot \
nbsp not ntilde oacute ocirc ograve ordf ordm oslash otilde ouml para plusmn pound quot raquo reg sect shy \
sup1 sup2 sup3 szlig thorn times uacute ucirc ugrave uml uuml yacute yen yuml";

/// Whether HTML would replace an ampersand followed by `rest`.
fn is_entity(rest: &str) -> bool {
    let name_end = rest.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(rest.len());
    rest.starts_with('#') || (name_end > 0 && rest[name_end..].starts_with(';')) || ENTITIES.split(' ').any(|name| rest.starts_with(name))
}

/// Outlook reads the description as HTML, where a line break is only a space.
fn outlook_body(text: &str) -> String {
    if has_tag(text) {
        text.replace('\n', "<br>")
    } else if text.contains(['\n', '<']) || text.split('&').skip(1).any(is_entity) {
        text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('\n', "<br>")
    } else {
        text.to_string()
    }
}

fn one_line(text: &str) -> String {
    let clean: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    clean.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn many_lines(text: &str) -> String {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let clean: String = text.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect();
    clean.trim().to_string()
}

pub fn generate(input: &Input) -> Result<Links, String> {
    // Every character takes at least one in the link.
    for (field, text) in [("title", input.title), ("location", input.location), ("description", input.description)] {
        if text.len() > MAX_LINK {
            return Err(format!("{field} is too long: {} bytes. Title, location and description must fit in a link of {MAX_LINK} characters.", text.len()));
        }
    }
    let title = one_line(input.title);
    if title.is_empty() {
        return Err("title is missing. Give the name of the event.".into());
    }
    if input.start.trim().is_empty() {
        return Err("start is missing. Give the date and time, such as 2027-03-10 14:00, or only the date for an all-day event.".into());
    }
    let start = when::read("start", input.start)?;
    let end = if input.end.trim().is_empty() { None } else { Some(when::read("end", input.end)?) };
    if start.date.is_none() {
        return Err(missing_date());
    }
    let minutes = duration(input.duration_minutes)?;
    let mut notes = Vec::new();
    let all_day = input.all_day || start.time.is_none();
    let (span, zone) = if all_day {
        // Not used, but a misspelled zone should not pass as if it were.
        when::zone(input.timezone)?;
        (all_day_span(input, start, end, minutes, &mut notes)?, None)
    } else {
        let (span, zone) = timed_span(input, start, end, minutes, &mut notes)?;
        (span, Some(zone))
    };

    let (google_dates, outlook_dates, yahoo_dates, start, end) = match &span {
        Span::Days(first, last) => {
            // The services take the day after the last one as the end.
            let end = last.tomorrow().map_err(|e| e.to_string())?;
            let compact = |d: civil::Date| d.strftime("%Y%m%d").to_string();
            (
                format!("{}/{}", compact(*first), compact(end)),
                format!("startdt={first}&enddt={end}&allday=true"),
                // DUR=allday only works without an end, so only for one day.
                if first == last { format!("ST={}&DUR=allday", compact(*first)) } else { format!("ST={}&ET={}", compact(*first), compact(end)) },
                first.to_string(),
                last.to_string(),
            )
        }
        Span::Times(from, to) => {
            // A Z marks an instant, which each service shows in the user's own zone. Without it
            // the time is the same on every clock.
            let part = |m: &Moment, format: &str| match m.unix {
                Some(unix) => format!("{}Z", local_at(unix, 0).strftime(format)),
                None => m.local.strftime(format).to_string(),
            };
            let (a, b) = (part(from, "%Y%m%dT%H%M%S"), part(to, "%Y%m%dT%H%M%S"));
            let iso = |m: &Moment| {
                let local = m.local.strftime("%Y-%m-%dT%H:%M:%S");
                if m.unix.is_some() { format!("{local}{}", offset_text(m.offset)) } else { local.to_string() }
            };
            (
                format!("{a}/{b}"),
                format!("startdt={}&enddt={}", part(from, "%Y-%m-%dT%H:%M:%S"), part(to, "%Y-%m-%dT%H:%M:%S")),
                format!("ST={a}&ET={b}"),
                iso(from),
                iso(to),
            )
        }
    };

    let location = one_line(input.location);
    let description = many_lines(input.description);
    let optional = |name: &str, value: String| if value.is_empty() { value } else { format!("&{name}={value}") };
    let outlook = |host: &str| {
        format!(
            "https://{host}/calendar/deeplink/compose?path=/calendar/action/compose&rru=addevent&{outlook_dates}&subject={}{}{}",
            encode(&title), optional("body", encode(&outlook_body(&description))), optional("location", encode(&location))
        )
    };
    let links = Links {
        when: when_text(&span, zone.as_ref()),
        start,
        end,
        all_day,
        google: format!(
            "https://calendar.google.com/calendar/render?action=TEMPLATE&text={}&dates={google_dates}{}{}",
            encode(&title), optional("details", encode(&description)), optional("location", encode(&location))
        ),
        outlook: outlook("outlook.live.com"),
        office365: outlook("outlook.office.com"),
        yahoo: format!(
            "https://calendar.yahoo.com/?v=60&TITLE={}&{yahoo_dates}{}{}",
            encode_yahoo(&title), optional("DESC", encode_yahoo(&description)), optional("in_loc", encode_yahoo(&location))
        ),
        title,
        notes,
    };
    let longest = links.named().iter().map(|(_, url)| url.len()).max().unwrap_or(0);
    if longest > MAX_LINK {
        return Err(format!("The longest link would have {longest} characters, and {MAX_LINK} is the most allowed. Shorten the description, title or location. Spaces and punctuation take 3 characters in a link, accented letters 6, and emoji 12."));
    }
    let mut links = links;
    if longest > LONG_LINK {
        links.notes.push(format!("The longest link has {longest} characters. Some email and chat programs cut links after about {LONG_LINK}. A shorter description avoids that."));
    }
    if has_tag(&description) {
        links.notes.push("The description contains HTML tags. Google and Outlook use them as formatting, Yahoo removes them.".into());
    }
    if has_tag(&links.title) || has_tag(&location) {
        links.notes.push("Yahoo removes text in angle brackets, such as <b>, from the title and location.".into());
    }
    Ok(links)
}
