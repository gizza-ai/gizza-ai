//! Heat index, humidex, wind chill and dew point with the formulas of the US National
//! Weather Service (NWS) and Environment and Climate Change Canada (ECCC). An index
//! outside its published range is "not defined", never a number.
pub mod formulas;
pub mod parse;

use formulas::{dew_point_c, heat_index_f, humidex, relative_humidity, to_c, to_f, wind_chill_c, wind_chill_f, wind_chill_light_wind_c};
use parse::{one, Scale, Temperature, Wind, TINY};

pub struct Input<'a> {
    pub temperature: &'a str,
    pub humidity: &'a str,
    pub dew_point: &'a str,
    pub wind: &'a str,
}

/// A result, with the numbers as they are shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub f: f64,
    pub c: f64,
    /// As text, in the unit of the input first.
    pub text: String,
    /// The agency's name for this level.
    pub category: Option<&'static str>,
    pub formula: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Index {
    Defined(Reading),
    /// The agencies do not define or report the index here, and why.
    NotDefined(String),
    /// An input is missing, and which.
    NotCalculated(String),
}

impl Index {
    pub fn reading(&self) -> Option<&Reading> {
        match self {
            Index::Defined(r) => Some(r),
            _ => None,
        }
    }
}

pub struct ReadAs {
    pub field: &'static str,
    pub entered: String,
    pub read_as: String,
}

pub struct Output {
    /// One line with the indices by name.
    pub summary: String,
    pub heat_index: Index,
    /// `c` is the humidex. It has no unit, but is meant to be compared with °C.
    pub humidex: Index,
    pub wind_chill: Index,
    pub dew_point: Index,
    /// Given or calculated, in percent.
    pub relative_humidity: Option<f64>,
    pub inputs: Vec<ReadAs>,
    pub notes: Vec<String>,
}

const NEEDS_HUMIDITY: &str = "give the humidity or the dew point";
const MAGNUS: &str = "Magnus formula, 17.625 and 243.04 °C (Alduchov and Eskridge 1996)";

fn shown(value: f64) -> f64 {
    one(value).parse().unwrap_or(f64::NAN)
}

fn reading(f: f64, c: f64, scale: Scale, formula: &'static str) -> Reading {
    let text = match scale {
        Scale::F => format!("{} °F ({} °C)", one(f), one(c)),
        _ => format!("{} °C ({} °F)", one(c), one(f)),
    };
    Reading { f: shown(f), c: shown(c), text, category: None, formula }
}

/// Whole numbers as on ECCC's calculator page: halves go up.
fn whole(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// What is known about the moisture: percent and dew point in °C.
struct Moisture {
    given: bool,
    rh: Option<f64>,
    dew_c: Option<f64>,
    /// Why one of them is missing although moisture was given.
    why: String,
}

fn moisture(t: &Temperature, rh: Option<f64>, dew: Option<Temperature>) -> Moisture {
    let range = "the Magnus formula is for -40 to 50 °C (-40 to 122 °F)";
    let fits = |c: f64| (-40.0 - TINY..=50.0 + TINY).contains(&c);
    let mut m = Moisture { given: rh.is_some() || dew.is_some(), rh, dew_c: dew.map(|d| d.c), why: String::new() };
    if let Some(rh) = rh {
        if !fits(t.c) {
            m.why = format!("{range}, and the air temperature is outside that");
        } else if rh <= 0.0 {
            m.why = "air with 0% humidity has no dew point".into();
        } else {
            m.dew_c = Some(dew_point_c(t.c, rh).min(t.c)).filter(|d| fits(*d));
            if m.dew_c.is_none() {
                m.why = format!("it would be below -40 °C, and {range}");
            }
        }
    } else if let Some(d) = dew {
        if fits(t.c) && fits(d.c) {
            m.rh = Some(relative_humidity(t.c, d.c).min(100.0));
        } else {
            m.why = format!("the relative humidity cannot be calculated from this dew point: {range}");
        }
    }
    m
}

/// The highest value on the NWS chart, in °F.
pub const CHART_TOP_F: f64 = 137.0;

fn heat_index(t: &Temperature, m: &Moisture, notes: &mut Vec<String>) -> Index {
    if t.f <= 40.0 + TINY {
        return Index::NotDefined("it needs an air temperature above 40 °F (4.4 °C); at 40 °F and below the NWS calculator only returns the air temperature".into());
    }
    let Some(rh) = m.rh else {
        return if m.given { Index::NotDefined(m.why.clone()) } else { Index::NotCalculated(NEEDS_HUMIDITY.into()) };
    };
    let f = heat_index_f(t.f, rh);
    if whole(f) > CHART_TOP_F {
        return Index::NotDefined("it would be above 137 °F (58.3 °C), the highest value on the NWS chart, where the formula is not valid. The chart marks this area as Extreme Danger".into());
    }
    let mut r = reading(f, to_c(f), t.scale, "US National Weather Service (Rothfusz regression, SR 90-23, with its adjustments for dry and humid air)");
    // The published categories are for whole degrees.
    r.category = match whole(f) {
        v if v >= 125.0 => Some("Extreme Danger"),
        v if v >= 103.0 => Some("Danger"),
        v if v >= 90.0 => Some("Extreme Caution"),
        v if v >= 80.0 => Some("Caution"),
        _ => None,
    };
    if r.category.is_none() {
        notes.push("This heat index is below 80 °F (26.7 °C), where the NWS chart and its categories start.".into());
    }
    if 0.5 * (t.f + 61.0 + (t.f - 68.0) * 1.2 + rh * 0.094) < 80.0 {
        r.formula = "US National Weather Service (simple formula, for values below 80 °F)";
    }
    if t.f > 110.0 + TINY {
        notes.push("The NWS heat index chart ends at an air temperature of 110 °F (43.3 °C). This heat index is an extrapolation with the same formula.".into());
    }
    Index::Defined(r)
}

/// The highest value in the ECCC humidex table.
pub const TABLE_TOP: f64 = 58.0;

fn humidex_index(t: &Temperature, m: &Moisture) -> Index {
    if t.c < 20.0 - TINY {
        return Index::NotDefined("Environment Canada gives it only at 20 °C (68 °F) or above".into());
    }
    if !m.given {
        return Index::NotCalculated(NEEDS_HUMIDITY.into());
    }
    // Without a dew point the air is too hot for the formula or close to 0% humidity.
    let Some(dew) = m.dew_c else {
        return Index::NotDefined(format!("there is no dew point to calculate it with: {}", m.why));
    };
    let h = humidex(t.c, dew);
    if h < t.c + 1.0 - TINY {
        return Index::NotDefined("Environment Canada gives it only if it is at least 1 above the air temperature in °C, and this air is too dry".into());
    }
    let rounded = whole(h);
    if rounded > TABLE_TOP {
        return Index::NotDefined("it would be above 58, the highest value in the table of Environment Canada. The table calls 46 and over Dangerous; possible heat stroke".into());
    }
    let category = match rounded {
        v if v >= 46.0 => "Dangerous; possible heat stroke",
        v if v >= 40.0 => "Great discomfort; avoid exertion",
        v if v >= 30.0 => "Some discomfort",
        _ => "Little discomfort",
    };
    Index::Defined(Reading {
        f: shown(to_f(h)),
        c: shown(h),
        text: if t.scale == Scale::F { format!("{} ({} on the °F scale)", one(h), one(to_f(h))) } else { one(h) },
        category: Some(category),
        formula: "Environment Canada (Masterton and Richardson 1979)",
    })
}

fn wind_chill(t: &Temperature, wind: Option<&Wind>, notes: &mut Vec<String>) -> Index {
    if t.c > 10.0 + TINY {
        return Index::NotDefined("it needs an air temperature of 50 °F (10 °C) or below".into());
    }
    if t.c < -50.0 - TINY {
        return Index::NotDefined("the published range ends at -50 °C (-58 °F)".into());
    }
    let Some(w) = wind else {
        return Index::NotCalculated("give the wind speed".into());
    };
    if w.kmh <= 0.0 {
        return Index::NotDefined("there is no wind".into());
    }
    if w.mph >= 110.0 - TINY {
        return Index::NotDefined("it needs a wind below 110 mph (177 km/h)".into());
    }
    let metric = t.scale != Scale::F;
    let (f, c, formula) = if metric && t.c <= TINY && w.kmh < 5.0 - TINY {
        let c = wind_chill_light_wind_c(t.c, w.kmh);
        (to_f(c), c, "Environment Canada, formula for wind below 5 km/h")
    } else if w.mph <= 3.0 + TINY {
        let more = if t.c <= TINY { ". For lighter wind Environment Canada has a formula in °C: give the temperature in °C to use it" } else { "" };
        return Index::NotDefined(format!("it needs a wind above 3 mph (4.8 km/h){more}"));
    } else if metric {
        let c = wind_chill_c(t.c, w.kmh);
        (to_f(c), c, "metric formula of Environment Canada and the NWS, 2001")
    } else {
        let f = wind_chill_f(t.f, w.mph);
        (f, to_c(f), "US National Weather Service formula in °F and mph, 2001")
    };
    let mut r = reading(f, c, t.scale, formula);
    r.category = match whole(c) {
        v if v <= -55.0 => Some("Extreme risk"),
        v if v <= -48.0 => Some("Severe risk"),
        v if v <= -40.0 => Some("Very high risk"),
        v if v <= -28.0 => Some("High risk"),
        v if v <= -10.0 => Some("Moderate risk"),
        v if v <= 0.0 => Some("Low risk"),
        _ => None,
    };
    if t.c > TINY {
        notes.push("Environment Canada gives wind chill only at 0 °C (32 °F) or below. The NWS uses it up to 50 °F (10 °C).".into());
    }
    Index::Defined(r)
}

/// Humidity and dew point may both be given if they differ by no more than this many points
/// of humidity. Rounding the dew point to whole °C can already make a difference of 4.
pub const MAX_DIFFERENCE: f64 = 4.0;

pub fn calculate(input: &Input) -> Result<Output, String> {
    let hidden = |c: char| c.is_whitespace() || matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}');
    let [temperature, humidity, dew_point, wind] = [input.temperature, input.humidity, input.dew_point, input.wind].map(|s| s.trim_matches(hidden));
    if temperature.is_empty() {
        return Err("temperature is empty. Write the air temperature with its unit, for example 32 °C or 90 °F.".into());
    }
    let mut inputs = Vec::new();
    let mut note_input = |field, entered: &str, read_as| inputs.push(ReadAs { field, entered: entered.to_string(), read_as });

    let t = parse::temperature("temperature", temperature)?;
    note_input("temperature", temperature, t.text());
    let rh = if humidity.is_empty() { None } else { Some(parse::humidity(humidity)?) };
    if let Some(rh) = rh {
        note_input("humidity", humidity, format!("{}%", gizza_ai_number_text::plain(rh, 12)));
    }
    let dew = if dew_point.is_empty() { None } else { Some(parse::temperature("dew_point", dew_point)?) };
    if let Some(d) = &dew {
        note_input("dew_point", dew_point, d.text());
        if d.c > t.c + TINY {
            return Err(format!("dew_point: {} is above the air temperature of {}. That is not possible: check whether the two are swapped or have the wrong unit.", d.text(), t.text()));
        }
    }
    let mut notes = Vec::new();
    let dew = match (rh, dew) {
        (Some(rh), Some(d)) => {
            let Some(other) = moisture(&t, None, Some(d)).rh else {
                return Err("humidity and dew_point are both filled in, and outside -40 to 50 °C (-40 to 122 °F) they cannot be compared. Leave one of them empty.".into());
            };
            if (other - rh).abs() > MAX_DIFFERENCE {
                return Err(format!("humidity and dew_point contradict each other: a dew point of {} at {} means {}% humidity, not {}%. Leave one of them empty.", d.text(), t.text(), one(other), gizza_ai_number_text::plain(rh, 12)));
            }
            notes.push("Humidity and dew point agree within rounding. The results are calculated from the humidity.".to_string());
            None
        }
        (_, dew) => dew,
    };
    let w = if wind.is_empty() { None } else { Some(parse::wind(wind)?) };
    if let Some(w) = &w {
        note_input("wind", wind, w.text.clone());
    }

    let m = moisture(&t, rh, dew);
    let heat_index = heat_index(&t, &m, &mut notes);
    let humidex = humidex_index(&t, &m);
    let wind_chill = wind_chill(&t, w.as_ref(), &mut notes);
    let dew_point = match (m.dew_c, m.given) {
        (Some(c), _) if dew.is_some() => Index::Defined(reading(to_f(c), c, t.scale, "as given")),
        (Some(c), _) => Index::Defined(reading(to_f(c), c, t.scale, MAGNUS)),
        (None, true) => Index::NotDefined(m.why.clone()),
        (None, false) => Index::NotCalculated("give the humidity".into()),
    };

    let mut parts = Vec::new();
    if let Some(r) = wind_chill.reading() {
        parts.push(format!("Wind chill {}", r.text));
    } else if let Some(r) = heat_index.reading() {
        parts.push(format!("Heat index {}", r.text));
    }
    if let Some(r) = humidex.reading() {
        parts.push(format!("{} {}", if parts.is_empty() { "Humidex" } else { "humidex" }, r.text));
    }
    let missing = [&wind_chill, &heat_index].into_iter().find_map(|i| match i {
        Index::NotCalculated(what) => Some(what),
        _ => None,
    });
    let summary = match missing {
        _ if !parts.is_empty() => parts.join(", "),
        Some(what) => format!("No feels-like index from these values alone. At {}, also {what}", t.text()),
        None => "No feels-like index is defined for these values".into(),
    };
    Ok(Output { summary, heat_index, humidex, wind_chill, dew_point, relative_humidity: rh.or(m.rh.map(shown_humidity)), inputs, notes })
}

/// One decimal, but never 0 for air that is not completely dry.
fn shown_humidity(rh: f64) -> f64 {
    let rounded = shown(rh);
    if rounded == 0.0 { gizza_ai_number_text::plain(rh, 2).parse().unwrap_or(rh) } else { rounded }
}

impl Output {
    /// The result as text, for the page.
    pub fn report(&self) -> String {
        let mut lines = vec![self.summary.clone(), String::new()];
        for (name, index, level) in [
            ("Heat index", &self.heat_index, "NWS category"),
            ("Humidex", &self.humidex, "degree of comfort"),
            ("Wind chill", &self.wind_chill, "Environment Canada"),
            ("Dew point", &self.dew_point, ""),
        ] {
            lines.push(match index {
                Index::Defined(r) => match r.category {
                    Some(c) => format!("{name}: {}, {level}: {c}", r.text),
                    None => format!("{name}: {}", r.text),
                },
                Index::NotDefined(why) => format!("{name}: not defined. Reason: {why}."),
                Index::NotCalculated(why) => format!("{name}: not calculated. To get it, {why}."),
            });
        }
        if let Some(rh) = self.relative_humidity {
            lines.push(format!("Relative humidity: {}%", gizza_ai_number_text::plain(rh, 12)));
        }
        if !self.notes.is_empty() {
            lines.extend([String::new(), "Notes:".into()]);
            lines.extend(self.notes.iter().map(|n| format!("- {n}")));
        }
        let formulas: Vec<String> = [("Heat index", &self.heat_index), ("Humidex", &self.humidex), ("Wind chill", &self.wind_chill), ("Dew point", &self.dew_point)]
            .into_iter()
            .filter_map(|(name, i)| i.reading().map(|r| format!("{name}: {}", r.formula)))
            .collect();
        if !formulas.is_empty() {
            lines.extend([String::new(), "Formulas:".into()]);
            lines.extend(formulas);
        }
        lines.extend([String::new(), "How the input was read:".into()]);
        lines.extend(self.inputs.iter().map(|i| format!("{}: {}  →  {}", i.field, i.entered, i.read_as)));
        lines.join("\n")
    }
}

#[cfg(test)]
mod tests;
