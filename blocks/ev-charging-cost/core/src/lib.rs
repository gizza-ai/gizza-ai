//! What it costs to charge an electric car, how long it takes and how much range it adds.
mod parse;
#[cfg(test)]
mod tests;

pub use parse::MAX_CHARS;
use parse::{plain, Currency};
use serde::Serialize;

/// kWh.
pub const BATTERY_RANGE: (f64, f64) = (0.1, 1000.0);
/// kW.
pub const POWER_RANGE: (f64, f64) = (0.1, 1000.0);
/// Percent of the electricity paid for that reaches the battery.
pub const CHARGING_EFFICIENCY_RANGE: (f64, f64) = (50.0, 100.0);
/// For `price` and `session_fee`.
pub const MAX_MONEY: f64 = 1_000_000.0;
/// Per kWh, without a currency: from here it is more likely cents or yen.
pub const HIGH_PRICE: f64 = 5.0;
/// Used, and named in the result, when a field is empty. 20% to 80% is the usual session;
/// 90% is a common figure for AC charging.
pub const DEFAULT_START: f64 = 20.0;
pub const DEFAULT_TARGET: f64 = 80.0;
pub const DEFAULT_CHARGING_EFFICIENCY: f64 = 90.0;
/// kW. The strongest AC chargers; above it is DC fast charging.
const MAX_AC_POWER: f64 = 22.0;

/// NIST SP 811, appendix B.8: exact.
const KM_PER_MI: f64 = 1.609344;
/// US EPA: the energy in a US gallon of gasoline, used for MPGe.
const KWH_PER_US_GAL: f64 = 33.7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConsumptionUnit {
    KwhPer100Km,
    KwhPer100Mi,
    WhPerKm,
    WhPerMi,
    KmPerKwh,
    MiPerKwh,
    Mpge,
    FullRangeKm,
    FullRangeMi,
}

/// The names are the values of consumption_unit. The first one is chosen on the page.
pub const CONSUMPTION_UNITS: [(&str, ConsumptionUnit); 9] = [
    ("mi_per_kwh", ConsumptionUnit::MiPerKwh),
    ("km_per_kwh", ConsumptionUnit::KmPerKwh),
    ("kwh_per_100mi", ConsumptionUnit::KwhPer100Mi),
    ("kwh_per_100km", ConsumptionUnit::KwhPer100Km),
    ("wh_per_mi", ConsumptionUnit::WhPerMi),
    ("wh_per_km", ConsumptionUnit::WhPerKm),
    ("mpge", ConsumptionUnit::Mpge),
    ("full_range_mi", ConsumptionUnit::FullRangeMi),
    ("full_range_km", ConsumptionUnit::FullRangeKm),
];

impl ConsumptionUnit {
    fn short(self) -> &'static str {
        match self {
            Self::KwhPer100Km => "kWh/100 km",
            Self::KwhPer100Mi => "kWh/100 mi",
            Self::WhPerKm => "Wh/km",
            Self::WhPerMi => "Wh/mi",
            Self::KmPerKwh => "km/kWh",
            Self::MiPerKwh => "mi/kWh",
            Self::Mpge => "MPGe",
            Self::FullRangeKm => "km on a full battery",
            Self::FullRangeMi => "miles on a full battery",
        }
    }

    /// Smallest and largest value.
    pub fn range(self) -> (f64, f64) {
        match self {
            Self::KwhPer100Km | Self::KwhPer100Mi | Self::KmPerKwh | Self::MiPerKwh => (0.1, 1000.0),
            Self::WhPerKm | Self::WhPerMi => (2.0, 5000.0),
            Self::Mpge => (1.0, 1000.0),
            Self::FullRangeKm | Self::FullRangeMi => (5.0, 5000.0),
        }
    }

    fn miles(self) -> bool {
        matches!(self, Self::KwhPer100Mi | Self::WhPerMi | Self::MiPerKwh | Self::Mpge | Self::FullRangeMi)
    }
}

/// All fields as text; an empty one is not filled in.
#[derive(Default)]
pub struct Input<'a> {
    pub battery: &'a str,
    pub start: &'a str,
    pub target: &'a str,
    pub price: &'a str,
    pub charger_power: &'a str,
    pub car_max_power: &'a str,
    pub consumption: &'a str,
    pub consumption_unit: &'a str,
    pub consumption_includes_losses: bool,
    pub charging_efficiency: &'a str,
    pub session_fee: &'a str,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Cost {
    /// Electricity and session fee.
    pub total: f64,
    /// Sign or code as written; None if there was none.
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_fee: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_100km: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_100mi: Option<f64>,
    /// From 0% to 100%, with the fee.
    pub empty_to_full: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Range {
    pub added_km: f64,
    pub added_mi: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub km_per_hour_of_charging: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mi_per_hour_of_charging: Option<f64>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Time {
    pub text: String,
    pub hours: f64,
    /// The lower of the charger and the car.
    pub power_kw: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Estimate {
    pub summary: String,
    pub start_percent: f64,
    pub target_percent: f64,
    pub charging_efficiency_percent: f64,
    pub energy_from_charger_kwh: f64,
    pub energy_into_battery_kwh: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<Cost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<Range>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<Time>,
    pub notes: Vec<String>,
    #[serde(skip)]
    lines: Vec<String>,
}

/// To 9 significant digits, for quantities in the JSON result.
fn nine(v: f64) -> f64 {
    format!("{v:.8e}").parse().unwrap_or(v)
}

/// The factor lifts results such as 1.005, which floating point stores just below. It is a
/// few rounding errors wide, so that it stays far below a cent at the largest cost.
fn round(v: f64, decimals: usize) -> f64 {
    let step = 10_f64.powi(decimals as i32);
    (v * step * (1.0 + 2e-15)).round() / step
}

fn grouped(v: f64, decimals: usize) -> String {
    commas(&format!("{:.decimals$}", round(v, decimals)))
}

/// With commas between thousands.
fn commas(digits: &str) -> String {
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let mut text = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(c);
    }
    if fraction.is_empty() { text } else { format!("{text}.{fraction}") }
}

fn trimmed(s: String) -> String {
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// Enough decimals for 3 significant digits.
fn decimals_for(v: f64) -> usize {
    if v <= 0.0 || v >= 1.0 { 2 } else { (2 - v.log10().floor() as i32).clamp(2, 15) as usize }
}

/// A calculated quantity: 2 decimals, or 3 significant digits below 1.
fn quantity(v: f64) -> String {
    trimmed(grouped(v, decimals_for(v)))
}

/// A number as it was entered, up to 6 decimals.
fn entered(v: f64) -> String {
    trimmed(commas(&format!("{v:.6}")))
}

struct Shown(Option<Currency>);

impl Shown {
    fn decimals(&self) -> usize {
        self.0.as_ref().map_or(2, |c| c.decimals)
    }

    /// More decimals for amounts below one cent.
    fn round(&self, v: f64) -> f64 {
        round(v, self.places(v))
    }

    fn places(&self, v: f64) -> usize {
        let d = self.decimals();
        if v > 0.0 && round(v, d) == 0.0 { decimals_for(v).max(d) } else { d }
    }

    fn sign(&self, digits: String) -> String {
        match &self.0 {
            None => digits,
            Some(c) if c.after => format!("{digits} {}", c.unit),
            Some(c) if c.unit.ends_with(|l: char| l.is_ascii_alphabetic()) && c.unit != "R" => format!("{} {digits}", c.unit),
            Some(c) => format!("{}{digits}", c.unit),
        }
    }

    fn show(&self, v: f64) -> String {
        let digits = grouped(v, self.places(v));
        self.sign(if self.places(v) > self.decimals() { trimmed(digits) } else { digits })
    }

    /// A price as entered: 0.3 as 0.30, but 0.299 in full.
    fn exact(&self, v: f64) -> String {
        let digits = plain(v);
        let typed = digits.split_once('.').map_or(0, |(_, f)| f.len());
        self.sign(grouped(v, if typed == 0 { self.decimals() } else { typed.max(self.decimals()) }))
    }
}

/// Hours as "4 h 33 min".
fn duration(hours: f64) -> String {
    let minutes = round(hours * 60.0, 0) as u64;
    match (minutes / 60, minutes % 60) {
        (0, 0) => "less than 1 min".into(),
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{} h", commas(&h.to_string())),
        (h, m) => format!("{} h {m} min", commas(&h.to_string())),
    }
}

/// A distance: whole numbers from 100.
fn distance(v: f64) -> String {
    if v >= 100.0 { grouped(v, 0) } else if v >= 1.0 { trimmed(grouped(v, 1)) } else { quantity(v) }
}

pub fn calculate(input: &Input) -> Result<Estimate, String> {
    let mut notes = Vec::new();
    let unit = parse::choice("consumption_unit", input.consumption_unit, &CONSUMPTION_UNITS)?;
    let battery = parse::battery(input.battery, &mut notes)?;
    let given_start = parse::level("start", input.start, &mut notes)?;
    let given_target = parse::level("target", input.target, &mut notes)?;
    let given_efficiency = parse::charging_efficiency(input.charging_efficiency, &mut notes)?;
    let price = parse::money("price", input.price, true, &mut notes)?;
    let fee = parse::money("session_fee", input.session_fee, false, &mut notes)?;
    let charger = parse::power("charger_power", input.charger_power, &mut notes)?;
    let car = parse::power("car_max_power", input.car_max_power, &mut notes)?;
    let consumption = parse::consumption(input.consumption, unit, &mut notes)?;

    let start = given_start.unwrap_or(DEFAULT_START);
    let target = given_target.unwrap_or(DEFAULT_TARGET);
    if start >= target {
        let assumed = match (given_start, given_target) {
            (_, None) => format!(" target is empty, so {DEFAULT_TARGET}% was assumed."),
            (None, _) => format!(" start is empty, so {DEFAULT_START}% was assumed."),
            _ => String::new(),
        };
        return Err(format!("start ({}%) must be below target ({}%).{assumed} start is the battery level before charging and target the level after it.", plain(start), plain(target)));
    }
    let efficiency = given_efficiency.unwrap_or(DEFAULT_CHARGING_EFFICIENCY);
    let assumed: Vec<String> = [(given_start, "start", start), (given_target, "target", target), (given_efficiency, "charging_efficiency", efficiency)]
        .into_iter()
        .filter(|(given, _, _)| given.is_none())
        .map(|(_, name, value)| format!("{name} {}%", plain(value)))
        .collect();
    if !assumed.is_empty() {
        notes.push(format!("Not given, so assumed: {}.", assumed.join(", ")));
    }

    let stored = battery * (target - start) / 100.0;
    let bought = stored * 100.0 / efficiency;
    let levels = format!("{}% to {}%", plain(start), plain(target));
    let energy = format!("{} kWh from the charger, {} kWh into the battery", quantity(bought), quantity(stored));

    // The headline values first, then the details.
    let mut lines = Vec::new();
    let mut details = vec![format!("- Battery: {levels} of {} kWh", entered(battery))];
    if efficiency < 100.0 {
        details.push(format!("- Charging losses: {} kWh ({}% of the electricity reaches the battery)", quantity(bought - stored), entered(efficiency)));
    } else {
        details.push("- Charging losses: none counted".into());
    }
    let mut summary = format!("Charging a {} kWh battery from {levels} takes {} kWh from the charger", entered(battery), quantity(bought));

    // Consumption counts either the electricity from the charger or from the battery.
    let mut km = None;
    let mut by_miles = false;
    if let Some((value, unit)) = consumption {
        by_miles = unit.miles();
        let full_range = matches!(unit, ConsumptionUnit::FullRangeKm | ConsumptionUnit::FullRangeMi);
        let at_charger = !full_range && (input.consumption_includes_losses || unit == ConsumptionUnit::Mpge);
        if unit == ConsumptionUnit::Mpge && !input.consumption_includes_losses {
            notes.push("MPGe is an official US figure that includes charging losses, so it was applied to the electricity from the charger.".into());
        }
        if full_range && input.consumption_includes_losses {
            notes.push("consumption_includes_losses was ignored, because a range on a full battery has no losses to count.".into());
        }
        let per_km = parse::per_km(unit, value, battery) * if at_charger { efficiency / 100.0 } else { 1.0 };
        if !(0.05..=2.0).contains(&per_km) {
            notes.push(format!("{} {} is {} kWh/100 km from the battery, which is unusual for a car. Check the number and its unit.", entered(value), unit.short(), quantity(per_km * 100.0)));
        }
        km = Some(stored / per_km);
        let others = [
            (ConsumptionUnit::MiPerKwh, 1.0 / (per_km * KM_PER_MI)),
            (ConsumptionUnit::KwhPer100Mi, per_km * 100.0 * KM_PER_MI),
            (ConsumptionUnit::KwhPer100Km, per_km * 100.0),
        ];
        let same: Vec<String> = others.into_iter().filter(|(u, _)| *u != unit || at_charger).map(|(u, v)| format!("{} {}", quantity(v), u.short())).collect();
        details.push(format!("- Consumption: {} {}{} ({}{})", entered(value), unit.short(), if at_charger { " with charging losses" } else { "" }, if at_charger { "from the battery " } else { "" }, same.join(", ")));
    }
    let both = |km: f64| {
        let (km, mi) = (format!("{} km", distance(km)), format!("{} mi", distance(km / KM_PER_MI)));
        if by_miles { format!("{mi} ({km})") } else { format!("{km} ({mi})") }
    };

    let mut cost = None;
    let has_fee = fee.as_ref().is_some_and(|f| f.value > 0.0);
    match (price, fee) {
        (Some(price), fee) => {
            let fee_value = fee.as_ref().map(|f| f.value);
            let shown = Shown(parse::same_currency(price.currency, fee.and_then(|f| f.currency))?);
            let electricity = bought * price.value;
            let total = electricity + fee_value.unwrap_or(0.0);
            let empty_to_full = battery * 100.0 / efficiency * price.value + fee_value.unwrap_or(0.0);
            lines.push(format!("Cost: {}", shown.show(total)));
            summary += &format!(", costs {}", shown.show(total));
            if let (true, Some(f)) = (has_fee, fee_value) {
                summary += &format!(" with the {} session fee", shown.show(f));
            }
            details.push(format!("- Price: {} per kWh", shown.exact(price.value)));
            if let (true, Some(f)) = (has_fee, fee_value) {
                details.push(format!("- Electricity: {}, session fee: {}", shown.show(electricity), shown.show(f)));
            }
            if let Some(km) = km {
                let (a, b) = (format!("{} per 100 miles", shown.show(total * 100.0 * KM_PER_MI / km)), format!("{} per 100 km", shown.show(total * 100.0 / km)));
                let fee_too = if has_fee { ", with the fee" } else { "" };
                details.push(format!("- Cost of driving: {}{fee_too}", if by_miles { format!("{a}, {b}") } else { format!("{b}, {a}") }));
            }
            details.push(format!("- From empty to full (0% to 100%): {}{}", shown.show(empty_to_full), if has_fee { " with the fee" } else { "" }));
            cost = Some(Cost {
                total: shown.round(total),
                session_fee: fee_value.map(|f| shown.round(f)),
                per_100km: km.map(|km| shown.round(total * 100.0 / km)),
                per_100mi: km.map(|km| shown.round(total * 100.0 * KM_PER_MI / km)),
                empty_to_full: shown.round(empty_to_full),
                currency: shown.0.map(|c| c.unit),
            });
        }
        (None, Some(_)) => return Err("session_fee needs a price as well. Enter the price per kWh, or 0 if the electricity itself is free.".into()),
        (None, None) => {}
    }

    if let Some(km) = km {
        lines.push(format!("Added range: {}", both(km)));
        summary += &format!(", adds {} of range", both(km));
    }

    let mut time = None;
    let power = charger.map(|charger| car.map_or(charger, |car| car.min(charger)));
    if let (Some(charger), Some(power)) = (charger, power) {
        let hours = bought / power;
        lines.push(format!("Charging time: {} at {} kW", duration(hours), entered(power)));
        summary += &format!(" and takes {} at {} kW", duration(hours), entered(power));
        details.push(match car {
            Some(car) if car < charger => format!("- Power: the car's limit of {} kW, below the charger's {} kW", entered(car), entered(charger)),
            Some(_) => format!("- Power: the charger's {} kW, within the car's limit", entered(charger)),
            None => format!("- Power: {} kW, if the car accepts that much", entered(charger)),
        });
        if let Some(km) = km {
            details.push(format!("- Each hour of charging adds {}", both(km / hours)));
        }
        if power > MAX_AC_POWER {
            notes.push(format!("The time assumes {} kW from start to end. Fast charging reaches its peak only for a while and slows down, most of all above about 80%, so it will take longer. Enter the average power for a better estimate.", entered(power)));
        } else if power < 1.0 && battery >= 10.0 {
            notes.push(format!("{} kW is very low for charging a car. Check the number and its unit.", entered(power)));
        }
        time = Some(Time { text: duration(hours), hours: nine(hours), power_kw: nine(power) });
    } else if car.is_some() {
        notes.push("car_max_power was not used, because charger_power is empty.".into());
    }
    lines.push(format!("Electricity: {energy}"));
    let missing: Vec<&str> = [
        (cost.is_none(), "a price to see the cost"),
        (km.is_none(), "the car's consumption or full range to see the added range"),
        (time.is_none(), "the charger power to see the time"),
    ]
    .into_iter()
    .filter_map(|(is_missing, text)| is_missing.then_some(text))
    .collect();
    if !missing.is_empty() {
        lines.push(format!("Enter {}.", missing.join(", ")));
    }
    lines.push(String::new());
    lines.append(&mut details);

    Ok(Estimate {
        summary: summary + ".",
        start_percent: start,
        target_percent: target,
        charging_efficiency_percent: efficiency,
        energy_from_charger_kwh: nine(bought),
        energy_into_battery_kwh: nine(stored),
        cost,
        range: km.map(|km| {
            let per_hour = power.map(|power| km * power / bought);
            Range { added_km: nine(km), added_mi: nine(km / KM_PER_MI), km_per_hour_of_charging: per_hour.map(nine), mi_per_hour_of_charging: per_hour.map(|v| nine(v / KM_PER_MI)) }
        }),
        time,
        notes,
        lines,
    })
}

impl Estimate {
    /// The result as text, for the page.
    pub fn report(&self) -> String {
        let mut text = self.lines.join("\n");
        if !self.notes.is_empty() {
            text += "\n\nNotes:";
            for note in &self.notes {
                text += &format!("\n- {note}");
            }
        }
        text
    }
}
