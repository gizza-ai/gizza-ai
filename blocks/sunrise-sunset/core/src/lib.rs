//! sunrise-sunset core: sunrise, sunset, twilight and day length for a place and a date,
//! shared by the chat skill block and the web page. No clock: the caller passes the current
//! time for "today".

mod angle;
mod parse;
mod sun;
mod zone;

use angle::Axis;
use jiff::civil::{Date, Weekday};
use jiff::ToSpan;
use parse::Day;
use serde::Serialize;
use sun::Place;
use zone::Zone;

pub const MIN_YEAR: i16 = 1600;
pub const MAX_YEAR: i16 = 2600;
/// Most days in the table.
pub const MAX_DAYS: i64 = 366;
/// Longest accepted latitude, longitude, date or time zone, in characters.
pub const MAX_CHARS: usize = 100;

/// The Sun's center when its upper edge is on the horizon: 34' of refraction and 16' of radius.
const HORIZON: f64 = -0.833;
const CIVIL: f64 = -6.0;
const NAUTICAL: f64 = -12.0;
const ASTRONOMICAL: f64 = -18.0;

/// Blank text means the default.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input<'a> {
    pub latitude: &'a str,
    pub longitude: &'a str,
    pub date: &'a str,
    pub time_zone: &'a str,
    pub days: Option<f64>,
}

/// To the minute, on the clock of the time zone.
#[derive(Debug, Clone, PartialEq)]
struct Moment {
    unix: i64,
    date: Date,
    clock: String,
    offset: String,
    /// As 2026-06-21T04:43+01:00
    iso: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Twilight {
    /// Start in the morning.
    pub dawn: Option<String>,
    /// End in the evening.
    pub dusk: Option<String>,
    pub status: &'static str,
    #[serde(skip)]
    shown: String,
}

/// One day of the table.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub date: String,
    pub sunrise: Option<String>,
    pub sunset: Option<String>,
    pub day_length: String,
    pub sun_status: &'static str,
    #[serde(skip)]
    shown: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sun {
    pub date: String,
    pub weekday: &'static str,
    pub latitude: f64,
    pub longitude: f64,
    pub time_zone: String,
    pub sun_status: &'static str,
    pub sunrise: Option<String>,
    pub sunset: Option<String>,
    pub day_length: String,
    pub day_length_minutes: i64,
    pub solar_noon: String,
    pub solar_noon_altitude_degrees: f64,
    pub sunrise_azimuth_degrees: Option<f64>,
    pub sunset_azimuth_degrees: Option<f64>,
    pub civil_twilight: Twilight,
    pub nautical_twilight: Twilight,
    pub astronomical_twilight: Twilight,
    /// Only for more than one day.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub table: Vec<Row>,
    pub notes: Vec<String>,
    #[serde(skip)]
    head: String,
}

fn round(x: f64, decimals: i32) -> f64 {
    let scale = 10f64.powi(decimals);
    (x * scale).round() / scale + 0.0
}

fn weekday(day: Weekday) -> &'static str {
    match day {
        Weekday::Monday => "Monday",
        Weekday::Tuesday => "Tuesday",
        Weekday::Wednesday => "Wednesday",
        Weekday::Thursday => "Thursday",
        Weekday::Friday => "Friday",
        Weekday::Saturday => "Saturday",
        Weekday::Sunday => "Sunday",
    }
}

/// "Sun 2026-06-21"
fn short_date(date: Date) -> String {
    let day: String = weekday(date.weekday()).chars().take(3).collect();
    format!("{day} {date}")
}

fn moment(unix: f64, zone: &Zone) -> Moment {
    let offset = i64::from(zone.at(unix as i64).1);
    // To the nearest minute of the local clock.
    let unix = ((unix + offset as f64) / 60.0).round() as i64 * 60 - offset;
    let (local, offset) = zone.at(unix);
    let clock = format!("{:02}:{:02}", local.hour(), local.minute());
    let offset = zone::offset_text(offset);
    Moment { unix, date: local.date(), iso: format!("{}T{clock}{offset}", local.date()), clock, offset }
}

fn compass(azimuth: f64) -> &'static str {
    const POINTS: [&str; 16] =
        ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];
    POINTS[(azimuth / 22.5).round() as usize % 16]
}

/// The sunlit part of one day.
struct Light {
    noon: Moment,
    rise: Option<Moment>,
    set: Option<Moment>,
    status: &'static str,
    minutes: i64,
}

fn light(day: &sun::Day, zone: &Zone) -> Light {
    let c = day.crossing(HORIZON);
    let (rise, set) = (c.up.map(|t| moment(t, zone)), c.down.map(|t| moment(t, zone)));
    let status = match (&rise, &set) {
        _ if !c.above => "down_all_day",
        (Some(_), Some(_)) => "rises_and_sets",
        (Some(_), None) => "rises_only",
        (None, Some(_)) => "sets_only",
        (None, None) => "up_all_day",
    };
    let minutes = if c.above {
        // From the times as shown, so that they agree.
        let from = rise.as_ref().map_or(day.start, |m| m.unix as f64);
        let to = set.as_ref().map_or(day.end, |m| m.unix as f64);
        ((to - from) / 60.0).round() as i64
    } else {
        0
    };
    Light { noon: moment(day.noon, zone), rise, set, status, minutes }
}

fn hh_mm(minutes: i64) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// The time, and the date if it is another one.
fn on(m: &Moment, date: Date) -> String {
    if m.date == date { m.clock.clone() } else { format!("{} ({})", m.clock, short_date(m.date)) }
}

fn twilight(day: &sun::Day, zone: &Zone, date: Date, degrees: f64) -> Twilight {
    let c = day.crossing(degrees);
    let (dawn, dusk) = (c.up.map(|t| moment(t, zone)), c.down.map(|t| moment(t, zone)));
    let status = match (&dawn, &dusk) {
        _ if !c.above => "none",
        (Some(_), Some(_)) => "normal",
        (Some(_), None) => "dawn_only",
        (None, Some(_)) => "dusk_only",
        (None, None) => "all_night",
    };
    let below = -degrees;
    let shown = match (&dawn, &dusk) {
        (Some(a), Some(b)) => format!("starts {}, ends {}", on(a, date), on(b, date)),
        (Some(a), None) => format!("starts {}, does not end that night", on(a, date)),
        (None, Some(b)) => format!("goes on from the night before, ends {}", on(b, date)),
        (None, None) if c.above => format!("all night (the Sun never gets {below}° below the horizon)"),
        (None, None) => format!("none (the Sun stays more than {below}° below the horizon)"),
    };
    Twilight { dawn: dawn.map(|m| m.iso), dusk: dusk.map(|m| m.iso), status, shown }
}

/// 51.5074 as "51.5074° N"
fn side(degrees: f64, positive: &str, negative: &str) -> String {
    let letter = if degrees < 0.0 { negative } else { positive };
    format!("{}° {letter}", degrees.abs())
}

pub fn calculate(input: &Input, now_unix: Option<i64>) -> Result<Sun, String> {
    let mut notes = Vec::new();
    let place = Place {
        lat: angle::read(Axis::Lat, input.latitude, &mut notes)?,
        lon: angle::read(Axis::Lon, input.longitude, &mut notes)?,
    };
    let days = match input.days {
        None => 1,
        Some(n) if n.fract() == 0.0 && (1.0..=MAX_DAYS as f64).contains(&n) => n as i64,
        Some(_) => return Err(format!("days must be a whole number from 1 to {MAX_DAYS}: how many days to list from the date.")),
    };
    let entered = parse::day(input.date, &mut notes)?;
    let has_zone = !input.time_zone.trim().is_empty();
    let zone = if has_zone {
        Zone::parse(input.time_zone, &mut notes)?
    } else {
        notes.push("No time zone was entered, so all times are in UTC, not in the local time of the place.".into());
        Zone::fixed(0)
    };
    let date = match entered {
        Day::Date(date) => date,
        Day::Today(days) => {
            let now = now_unix.ok_or("The current date is not available here. Enter a date such as 2026-06-21.")?;
            let today = zone.at(now).0.date();
            notes.push(format!("Today is {today} in {}, by the clock of the device that ran this.", zone.name));
            today.checked_add(days.days()).map_err(|_| "The date is out of range.")?
        }
    };
    if !(MIN_YEAR..=MAX_YEAR).contains(&date.year()) {
        return Err(format!("The year must be from {MIN_YEAR} to {MAX_YEAR}, not {}.", date.year()));
    }
    let last = date.checked_add((days as i64 - 1).days()).map_err(|_| "The date is out of range.")?;
    if last.year() > MAX_YEAR {
        return Err(format!("The table would run to {last}, but the last year is {MAX_YEAR}. Enter fewer days or an earlier date."));
    }
    let skipped = |date: Date| format!("{date} did not exist in {}: the clocks there skipped it.", zone.name);

    let near = zone.noon(date).ok_or_else(|| format!("{} Enter the date before or after.", skipped(date)))?;
    let day = sun::Day::new(place, near as f64);
    let light = self::light(&day, &zone);
    let [civil, nautical, astronomical] = [CIVIL, NAUTICAL, ASTRONOMICAL].map(|a| twilight(&day, &zone, date, a));

    // Clocks are at most about 3 hours from the Sun, in the west of China.
    let far = zone.at(near).1 as f64 / 3600.0 - place.lon / 15.0;
    let far = (far + 12.0).rem_euclid(24.0) - 12.0;
    if has_zone && far.abs() > 3.5 {
        notes.push(format!(
            "The clocks in {} are about {:.0} hours away from the solar time at longitude {}, so these are probably not the local times of this place. Check the time zone, and that west is negative.",
            zone.name,
            far.abs(),
            round(place.lon, 6)
        ));
    }
    let offsets_differ = [&light.rise, &light.set].into_iter().flatten().any(|m| m.offset != light.noon.offset);
    if offsets_differ {
        notes.push(format!("The clocks in {} change on this day, so the two times are at different UTC offsets.", zone.name));
    }
    let shallow = [day.crossing(HORIZON).up, day.crossing(HORIZON).down]
        .into_iter()
        .flatten()
        .map(|t| 0.1 / day.speed(t).max(1e-6))
        .fold(0.0, f64::max);
    let (top, bottom) = day.range();
    if place.lat.abs() > 89.0 {
        notes.push("This close to a pole the Sun circles at nearly the same height all day, so sunrise and sunset can be a day or more off, and clock times mean little.".into());
    } else if shallow > 3.0 {
        notes.push(format!(
            "The Sun crosses the horizon at a very flat angle on this day, so the real sunrise or sunset can easily be {:.0} minutes or more off, depending on the weather.",
            shallow
        ));
    } else if (top - HORIZON).abs() < 0.1 || (bottom - HORIZON).abs() < 0.1 {
        notes.push("The Sun only just reaches the horizon, or only just misses it, on this day. The weather decides whether it can be seen to rise or set.".into());
    }
    if date.year() < 1753 {
        notes.push("This date is read in the Gregorian calendar. Some countries, such as Britain until 1752, still used the Julian calendar.".into());
    }
    if date.year() >= 2100 {
        notes.push("This assumes that today's time zone rules still apply, and that clocks still follow the Earth's rotation.".into());
    }

    let mut table = Vec::new();
    if days > 1 {
        for n in 0..days {
            let date = date.checked_add(n.days()).map_err(|_| "The date is out of range.")?;
            let Some(near) = zone.noon(date) else {
                notes.push(skipped(date));
                continue;
            };
            table.push(row(date, self::light(&sun::Day::new(place, near as f64), &zone)));
        }
    }

    let azimuth = |t: Option<f64>| t.map(|t| round(place.azimuth(t), 0) % 360.0);
    let crossing = day.crossing(HORIZON);
    let noon_altitude = place.altitude(day.noon);
    let mut sun = Sun {
        date: date.to_string(),
        weekday: weekday(date.weekday()),
        latitude: round(place.lat, 6),
        longitude: round(place.lon, 6),
        time_zone: zone.name.clone(),
        sun_status: light.status,
        day_length: hh_mm(light.minutes),
        day_length_minutes: light.minutes,
        solar_noon: light.noon.iso.clone(),
        solar_noon_altitude_degrees: round(noon_altitude + sun::refraction(noon_altitude), 1),
        sunrise_azimuth_degrees: azimuth(crossing.up),
        sunset_azimuth_degrees: azimuth(crossing.down),
        civil_twilight: civil,
        nautical_twilight: nautical,
        astronomical_twilight: astronomical,
        table,
        notes,
        head: String::new(),
        sunrise: None,
        sunset: None,
    };
    sun.head = head(&sun, &light, date);
    sun.sunrise = light.rise.map(|m| m.iso);
    sun.sunset = light.set.map(|m| m.iso);
    Ok(sun)
}

fn row(date: Date, light: Light) -> Row {
    // "+" marks a time on the next date, "-" one on the date before.
    let cell = |m: &Option<Moment>| match m {
        Some(m) if m.date > date => format!("{}+", m.clock),
        Some(m) if m.date < date => format!("{}-", m.clock),
        Some(m) => m.clock.clone(),
        None => "none".into(),
    };
    let day_length = hh_mm(light.minutes);
    let shown = match light.status {
        "up_all_day" => format!("{}  {:<17}24:00", short_date(date), "up all day"),
        "down_all_day" => format!("{}  {:<17}00:00", short_date(date), "down all day"),
        _ => format!("{}  {:<7}  {:<6}  {day_length}", short_date(date), cell(&light.rise), cell(&light.set)),
    };
    Row {
        date: date.to_string(),
        sunrise: light.rise.map(|m| m.iso),
        sunset: light.set.map(|m| m.iso),
        day_length,
        sun_status: light.status,
        shown,
    }
}

/// The part of the text about the Sun itself.
fn head(sun: &Sun, light: &Light, date: Date) -> String {
    let event = |name: &str, m: &Moment, azimuth: Option<f64>| {
        let azimuth = azimuth.unwrap_or(0.0);
        format!("{name}: {}, in the {} ({azimuth}°)", on(m, date), compass(azimuth))
    };
    let mut lines = Vec::new();
    match light.status {
        "up_all_day" => lines.push("The Sun is up all day (midnight sun): no sunrise or sunset.".to_string()),
        "down_all_day" => lines.push("The Sun stays below the horizon all day (polar night): no sunrise or sunset.".to_string()),
        _ => {
            lines.push(light.rise.as_ref().map_or("Sunrise: none, the Sun is already up since the day before".into(), |m| {
                event("Sunrise", m, sun.sunrise_azimuth_degrees)
            }));
            lines.push(light.set.as_ref().map_or("Sunset: none, the Sun stays up past midnight into the next day".into(), |m| {
                event("Sunset", m, sun.sunset_azimuth_degrees)
            }));
        }
    }
    lines.push(format!("Day length: {} h {:02} min", light.minutes / 60, light.minutes % 60));
    let altitude = sun.solar_noon_altitude_degrees;
    let height = format!("{:.1}° {} the horizon", altitude.abs(), if altitude < 0.0 { "below" } else { "above" });
    lines.push(format!("Solar noon: {}, the Sun is {height}", on(&light.noon, date)));
    lines.push(String::new());
    lines.push(format!("Date: {} {}", sun.weekday, sun.date));
    lines.push(format!("Place: {}, {}", side(sun.latitude, "N", "S"), side(sun.longitude, "E", "W")));
    let offset = if light.noon.offset == "+00:00" { "UTC".to_string() } else { format!("UTC{}", light.noon.offset) };
    lines.push(if sun.time_zone == offset {
        format!("Times are in {offset}")
    } else {
        format!("Times are in {} ({offset})", sun.time_zone)
    });
    lines.join("\n")
}

impl Sun {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let mut lines = vec![self.head.clone(), String::new()];
        lines.push(format!("Civil twilight:        {}", self.civil_twilight.shown));
        lines.push(format!("Nautical twilight:     {}", self.nautical_twilight.shown));
        lines.push(format!("Astronomical twilight: {}", self.astronomical_twilight.shown));
        if !self.table.is_empty() {
            lines.push(String::new());
            lines.push("Date            Sunrise  Sunset  Day length".into());
            lines.extend(self.table.iter().map(|r| r.shown.clone()));
            if self.table.iter().any(|r| r.shown.contains(['+'])) {
                lines.push("+ is a time after midnight, on the next date.".into());
            }
            if self.table.iter().any(|r| r.shown.contains("- ")) {
                lines.push("- is a time before midnight, on the date before.".into());
            }
        }
        if !self.notes.is_empty() {
            lines.push(String::new());
            lines.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        }
        lines.join("\n")
    }
}

#[cfg(test)]
mod tests;
