//! Fuel or electricity used on a trip, and what it costs.
mod parse;
#[cfg(test)]
mod tests;

pub use parse::MAX_CHARS;
use parse::{plain, Currency};
use serde::Serialize;

/// One way, in the unit that was entered.
pub const MIN_DISTANCE: f64 = 0.001;
pub const MAX_DISTANCE: f64 = 1_000_000.0;
pub const EFFICIENCY_RANGE: (f64, f64) = (0.1, 1000.0);
/// For Wh/km and Wh/mi.
pub const WH_RANGE: (f64, f64) = (1.0, 5000.0);
pub const MAX_PRICE: f64 = 1_000_000.0;
pub const MAX_TRIPS: u32 = 1000;
pub const MAX_PEOPLE: u32 = 100;
pub const MAX_COST: f64 = 1e12;

/// NIST SP 811, appendix B.8: exact, except that 231 cubic inches is 3.785411784 L.
const KM_PER_MI: f64 = 1.609344;
const L_PER_US_GAL: f64 = 3.785411784;
const L_PER_UK_GAL: f64 = 4.54609;
/// US EPA: the energy in a US gallon of gasoline, used for MPGe.
const KWH_PER_US_GAL: f64 = 33.7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DistanceUnit {
    Mi,
    Km,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EfficiencyUnit {
    MpgUs,
    MpgUk,
    LPer100Km,
    KmPerL,
    GalUsPer100Mi,
    KwhPer100Km,
    KwhPer100Mi,
    WhPerKm,
    WhPerMi,
    KmPerKwh,
    MiPerKwh,
    Mpge,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PriceUnit {
    UsGallon,
    UkGallon,
    Litre,
    Kwh,
}

/// The names are the values of the *_unit parameters.
pub const DISTANCE_UNITS: [(&str, DistanceUnit); 2] = [("mi", DistanceUnit::Mi), ("km", DistanceUnit::Km)];
pub const EFFICIENCY_UNITS: [(&str, EfficiencyUnit); 12] = [
    ("mpg_us", EfficiencyUnit::MpgUs),
    ("mpg_uk", EfficiencyUnit::MpgUk),
    ("l_per_100km", EfficiencyUnit::LPer100Km),
    ("km_per_l", EfficiencyUnit::KmPerL),
    ("gal_us_per_100mi", EfficiencyUnit::GalUsPer100Mi),
    ("kwh_per_100km", EfficiencyUnit::KwhPer100Km),
    ("kwh_per_100mi", EfficiencyUnit::KwhPer100Mi),
    ("wh_per_km", EfficiencyUnit::WhPerKm),
    ("wh_per_mi", EfficiencyUnit::WhPerMi),
    ("km_per_kwh", EfficiencyUnit::KmPerKwh),
    ("mi_per_kwh", EfficiencyUnit::MiPerKwh),
    ("mpge", EfficiencyUnit::Mpge),
];
pub const PRICE_UNITS: [(&str, PriceUnit); 4] =
    [("us_gallon", PriceUnit::UsGallon), ("uk_gallon", PriceUnit::UkGallon), ("litre", PriceUnit::Litre), ("kwh", PriceUnit::Kwh)];

impl DistanceUnit {
    fn short(self) -> &'static str {
        match self {
            Self::Mi => "mi",
            Self::Km => "km",
        }
    }
}

impl EfficiencyUnit {
    fn short(self) -> &'static str {
        match self {
            Self::MpgUs => "mpg (US)",
            Self::MpgUk => "mpg (UK)",
            Self::LPer100Km => "L/100 km",
            Self::KmPerL => "km/L",
            Self::GalUsPer100Mi => "US gal/100 mi",
            Self::KwhPer100Km => "kWh/100 km",
            Self::KwhPer100Mi => "kWh/100 mi",
            Self::WhPerKm => "Wh/km",
            Self::WhPerMi => "Wh/mi",
            Self::KmPerKwh => "km/kWh",
            Self::MiPerKwh => "mi/kWh",
            Self::Mpge => "MPGe",
        }
    }

    fn electric(self) -> bool {
        !matches!(self, Self::MpgUs | Self::MpgUk | Self::LPer100Km | Self::KmPerL | Self::GalUsPer100Mi)
    }

    /// Litres or kWh per km for `v` of this unit, and the other way round: units
    /// that count distance per fuel and units that count fuel per distance.
    fn per_km(self, v: f64) -> f64 {
        match self {
            Self::MpgUs => L_PER_US_GAL / (v * KM_PER_MI),
            Self::MpgUk => L_PER_UK_GAL / (v * KM_PER_MI),
            Self::LPer100Km | Self::KwhPer100Km => v / 100.0,
            Self::KmPerL | Self::KmPerKwh => 1.0 / v,
            Self::GalUsPer100Mi => v * L_PER_US_GAL / (100.0 * KM_PER_MI),
            Self::KwhPer100Mi => v / (100.0 * KM_PER_MI),
            Self::WhPerKm => v / 1000.0,
            Self::WhPerMi => v / (1000.0 * KM_PER_MI),
            Self::MiPerKwh => 1.0 / (v * KM_PER_MI),
            Self::Mpge => KWH_PER_US_GAL / (v * KM_PER_MI),
        }
    }
}

impl PriceUnit {
    fn short(self) -> &'static str {
        match self {
            Self::UsGallon => "US gal",
            Self::UkGallon => "UK gal",
            Self::Litre => "L",
            Self::Kwh => "kWh",
        }
    }

    fn long(self) -> &'static str {
        match self {
            Self::UsGallon => "US gallon",
            Self::UkGallon => "UK gallon",
            Self::Litre => "litre",
            Self::Kwh => "kWh",
        }
    }

    /// Litres, or kWh, in one of this unit.
    fn size(self) -> f64 {
        match self {
            Self::UsGallon => L_PER_US_GAL,
            Self::UkGallon => L_PER_UK_GAL,
            Self::Litre | Self::Kwh => 1.0,
        }
    }
}

/// All fields as text; an empty one is not filled in.
#[derive(Default)]
pub struct Input<'a> {
    pub distance: &'a str,
    pub distance_unit: &'a str,
    pub efficiency: &'a str,
    pub efficiency_unit: &'a str,
    pub price: &'a str,
    pub price_unit: &'a str,
    pub round_trip: bool,
    pub trips: &'a str,
    pub people: &'a str,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Fuel {
    pub litres: f64,
    pub us_gallons: f64,
    pub uk_gallons: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct FuelEfficiency {
    pub mpg_us: f64,
    pub mpg_uk: f64,
    pub l_per_100km: f64,
    pub km_per_l: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct ElectricEfficiency {
    pub kwh_per_100km: f64,
    pub kwh_per_100mi: f64,
    pub km_per_kwh: f64,
    pub mi_per_kwh: f64,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Efficiency {
    Fuel(FuelEfficiency),
    Electric(ElectricEfficiency),
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Cost {
    pub total: f64,
    /// Sign or code as written; None if there was none.
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_trip: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_person: Option<f64>,
    pub per_km: f64,
    pub per_mi: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Estimate {
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<Cost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuel: Option<Fuel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub electricity_kwh: Option<f64>,
    pub total_distance_km: f64,
    pub total_distance_mi: f64,
    pub efficiency: Efficiency,
    pub notes: Vec<String>,
    #[serde(skip)]
    lines: Vec<String>,
}

/// To 9 significant digits, for quantities in the JSON result.
fn nine(v: f64) -> f64 {
    format!("{v:.8e}").parse().unwrap_or(v)
}

/// The factor lifts results such as 1.005, which floating point stores just below. It is a
/// few rounding errors wide, so that it stays far below a cent at MAX_COST.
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

struct Money(Option<Currency>);

impl Money {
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

    /// A price as entered: 3.5 as 3.50, but 3.599 in full.
    fn exact(&self, v: f64) -> String {
        let digits = plain(v);
        let typed = digits.split_once('.').map_or(0, |(_, f)| f.len());
        self.sign(grouped(v, if typed == 0 { self.decimals() } else { typed.max(self.decimals()) }))
    }

    /// Converted prices and prices per km: 4 decimals below 10.
    fn rate(&self, v: f64) -> String {
        let decimals = if v == 0.0 || v >= 10.0 { 2 } else { decimals_for(v).max(4) };
        self.sign(grouped(v, decimals))
    }
}

pub fn calculate(input: &Input) -> Result<Estimate, String> {
    let mut notes = Vec::new();
    let distance_unit = parse::choice("distance_unit", input.distance_unit, &DISTANCE_UNITS)?;
    let efficiency_unit = parse::choice("efficiency_unit", input.efficiency_unit, &EFFICIENCY_UNITS)?;
    let price_unit = parse::choice("price_unit", input.price_unit, &PRICE_UNITS)?;
    let (distance, distance_unit) = parse::distance(input.distance, distance_unit, &mut notes)?;
    let (efficiency, efficiency_unit) = parse::efficiency(input.efficiency, efficiency_unit, &mut notes)?;
    let price = parse::price(input.price, price_unit, efficiency_unit, &mut notes)?;
    let trips = parse::count("trips", input.trips, MAX_TRIPS)?;
    let people = parse::count("people", input.people, MAX_PEOPLE)?;

    let electric = efficiency_unit.electric();
    if let Some(p) = &price {
        if electric != (p.unit == PriceUnit::Kwh) {
            return Err(if electric {
                format!("The efficiency in {} is for an electric car, but the price is per {}. Enter the price per kWh and set price_unit to kwh.", efficiency_unit.short(), p.unit.long())
            } else {
                format!("The price is per kWh, but the efficiency in {} is for a car that burns fuel. Enter the price per litre or gallon, or an electric efficiency such as 18 kWh/100 km.", efficiency_unit.short())
            });
        }
        if matches!((efficiency_unit, p.unit), (EfficiencyUnit::MpgUk, PriceUnit::UsGallon) | (EfficiencyUnit::MpgUs | EfficiencyUnit::GalUsPer100Mi, PriceUnit::UkGallon)) {
            notes.push("The efficiency and the price use different gallons, US and UK. This was converted, but check that you meant it.".into());
        }
    }

    let legs = f64::from(trips) * if input.round_trip { 2.0 } else { 1.0 };
    let entered_total = distance * legs;
    let (km, mi) = match distance_unit {
        DistanceUnit::Km => (entered_total, entered_total / KM_PER_MI),
        DistanceUnit::Mi => (entered_total * KM_PER_MI, entered_total),
    };
    let per_km = efficiency_unit.per_km(efficiency);
    let used = km * per_km;

    let usual = if electric { 0.05..=2.0 } else { 0.015..=0.6 };
    if !usual.contains(&per_km) {
        let unit = if electric { "kWh/100 km" } else { "L/100 km" };
        notes.push(format!("{} {} is {} {unit}, which is unusual for a car. Check the number and its unit.", entered(efficiency), efficiency_unit.short(), quantity(per_km * 100.0)));
    }

    // In the unit of the price, or else of the efficiency.
    let shown_unit = match (&price, efficiency_unit) {
        (Some(p), _) => p.unit,
        (None, EfficiencyUnit::MpgUs | EfficiencyUnit::GalUsPer100Mi) => PriceUnit::UsGallon,
        (None, EfficiencyUnit::MpgUk) => PriceUnit::UkGallon,
        _ if electric => PriceUnit::Kwh,
        _ => PriceUnit::Litre,
    };
    let amount = |unit: PriceUnit| format!("{} {}", quantity(used / unit.size()), unit.short());
    let others = |unit: PriceUnit| match unit {
        PriceUnit::Kwh => String::new(),
        _ => {
            let rest: Vec<String> = [PriceUnit::Litre, PriceUnit::UsGallon, PriceUnit::UkGallon].into_iter().filter(|u| *u != unit).map(amount).collect();
            format!(" ({})", rest.join(", "))
        }
    };
    let (what, noun) = if electric { ("Electricity used", "electricity") } else { ("Fuel used", "fuel") };

    let mut lines = Vec::new();
    let mut cost = None;
    let mut costs = String::new();
    if let Some(p) = price {
        let money = Money(p.currency);
        let total = used / p.unit.size() * p.value;
        if total > MAX_COST {
            return Err("The cost is more than 10^12. Check the distance, the efficiency and the price.".into());
        }
        lines.push(format!("{}: {}", if electric { "Charging cost" } else { "Fuel cost" }, money.show(total)));
        let share = total / f64::from(people);
        let one = total / f64::from(trips);
        if people > 1 {
            lines.push(format!("Per person: {} ({people} people)", money.show(share)));
        }
        lines.push(format!("{what}: {}{}", amount(p.unit), others(p.unit)));
        lines.push(String::new());
        if trips > 1 {
            lines.push(format!("- Per {}: {}", if input.round_trip { "round trip" } else { "trip" }, money.show(one)));
        }
        lines.push(format!("- Per mile: {}, per km: {}", money.rate(total / mi), money.rate(total / km)));
        let per_litre = p.value / p.unit.size();
        lines.push(format!("- Price: {} per {}{}", money.exact(p.value), p.unit.long(), match p.unit {
            PriceUnit::Kwh => String::new(),
            PriceUnit::Litre => format!(" ({} per US gallon, {} per UK gallon)", money.rate(per_litre * L_PER_US_GAL), money.rate(per_litre * L_PER_UK_GAL)),
            _ => format!(" ({} per litre)", money.rate(per_litre)),
        }));
        costs = format!(" and costs {}", money.show(total));
        if people > 1 {
            costs += &format!(", {} for each of {people} people", money.show(share));
        }
        cost = Some(Cost {
            total: money.round(total),
            per_trip: (trips > 1).then(|| money.round(one)),
            per_person: (people > 1).then(|| money.round(share)),
            per_km: nine(total / km),
            per_mi: nine(total / mi),
            currency: money.0.map(|c| c.unit),
        });
    } else {
        lines.push(format!("{what}: {}{}", amount(shown_unit), others(shown_unit)));
        lines.push("Enter a price to see the cost.".into());
        lines.push(String::new());
    }

    let unit = distance_unit.short();
    let route = match (input.round_trip, trips) {
        (false, 1) => String::new(),
        (true, 1) => format!(": {} {unit} there and back", entered(distance)),
        (false, n) => format!(": {n} trips of {} {unit}", entered(distance)),
        (true, n) => format!(": {n} round trips, {} {unit} each way", entered(distance)),
    };
    let converted = match distance_unit {
        DistanceUnit::Km => format!("{} mi", quantity(mi)),
        DistanceUnit::Mi => format!("{} km", quantity(km)),
    };
    lines.push(format!("- Distance: {} {unit} ({converted}){route}", entered(entered_total)));

    let per_l = 1.0 / per_km;
    let (values, shown): (Efficiency, Vec<(EfficiencyUnit, f64)>) = if electric {
        let e = ElectricEfficiency { kwh_per_100km: nine(per_km * 100.0), kwh_per_100mi: nine(per_km * 100.0 * KM_PER_MI), km_per_kwh: nine(per_l), mi_per_kwh: nine(per_l / KM_PER_MI) };
        let shown = vec![(EfficiencyUnit::KwhPer100Km, e.kwh_per_100km), (EfficiencyUnit::KwhPer100Mi, e.kwh_per_100mi), (EfficiencyUnit::MiPerKwh, e.mi_per_kwh)];
        (Efficiency::Electric(e), shown)
    } else {
        let e = FuelEfficiency { mpg_us: nine(per_l * L_PER_US_GAL / KM_PER_MI), mpg_uk: nine(per_l * L_PER_UK_GAL / KM_PER_MI), l_per_100km: nine(per_km * 100.0), km_per_l: nine(per_l) };
        let shown = vec![(EfficiencyUnit::MpgUs, e.mpg_us), (EfficiencyUnit::MpgUk, e.mpg_uk), (EfficiencyUnit::LPer100Km, e.l_per_100km), (EfficiencyUnit::KmPerL, e.km_per_l)];
        (Efficiency::Fuel(e), shown)
    };
    let same: Vec<String> = shown.into_iter().filter(|(u, _)| *u != efficiency_unit).map(|(u, v)| format!("{} {}", quantity(v), u.short())).collect();
    lines.push(format!("- Efficiency: {} {} ({})", entered(efficiency), efficiency_unit.short(), same.join(", ")));

    Ok(Estimate {
        summary: format!("{} {unit} at {} {} uses {} of {noun}{costs}.", entered(entered_total), entered(efficiency), efficiency_unit.short(), amount(shown_unit)),
        cost,
        fuel: (!electric).then(|| Fuel { litres: nine(used), us_gallons: nine(used / L_PER_US_GAL), uk_gallons: nine(used / L_PER_UK_GAL) }),
        electricity_kwh: electric.then(|| nine(used)),
        total_distance_km: nine(km),
        total_distance_mi: nine(mi),
        efficiency: values,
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
