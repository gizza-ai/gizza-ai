//! American Wire Gauge: size, resistance and voltage drop. No I/O.
//!
//! Everything is calculated from the formula in ASTM B258 and from the resistivity at
//! 20 °C, never from a table with rounded values. There is no ampacity on purpose.
mod parse;
mod report;
#[cfg(test)]
mod tests;

pub use parse::{is_find, MAX_CHARS};
pub use report::{BASIS, NO_AMPACITY, NO_SAFETY_RATING};

use parse::{System, Wire};
use serde::Serialize;

/// The values as people write them. Empty means not given.
#[derive(Clone, Copy, Default)]
pub struct Input<'a> {
    pub wire: &'a str,
    pub metal: &'a str,
    pub temperature: &'a str,
    pub system: &'a str,
    pub length: &'a str,
    pub current: &'a str,
    pub voltage: &'a str,
    pub max_drop: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metal {
    Copper,
    Aluminium,
}

impl Metal {
    pub fn name(self) -> &'static str {
        match self {
            Metal::Copper => "copper",
            Metal::Aluminium => "aluminium",
        }
    }

    /// Resistivity in Ω·m at 20 °C: annealed copper of 100% IACS, aluminium of 61% IACS.
    /// Then the temperature coefficient per °C, also at 20 °C.
    fn constants(self) -> (f64, f64) {
        match self {
            Metal::Copper => (1.7241e-8, 0.00393),
            Metal::Aluminium => (2.8264e-8, 0.00403),
        }
    }
}

/// Nominal cross-sections in mm² of IEC 60228, up to the largest wire of this tool.
pub const METRIC: [f64; 24] = [
    0.5, 0.75, 1.0, 1.5, 2.5, 4.0, 6.0, 10.0, 16.0, 25.0, 35.0, 50.0, 70.0, 95.0, 120.0, 150.0, 185.0, 240.0, 300.0, 400.0, 500.0, 630.0, 800.0,
    1000.0,
];
/// Below this area the smallest metric size is not near any more.
const METRIC_FROM: f64 = 0.4;
/// Usual sizes above AWG 4/0 (NEC chapter 9, table 8).
pub const KCMIL: [f64; 15] = [250.0, 300.0, 350.0, 400.0, 500.0, 600.0, 700.0, 750.0, 800.0, 900.0, 1000.0, 1250.0, 1500.0, 1750.0, 2000.0];

const MM_PER_INCH: f64 = 25.4;
const M_PER_FOOT: f64 = 0.3048;

/// ASTM B258: 0.005 in × 92^((36 - n) / 39), with n = -1, -2, -3 for 2/0, 3/0, 4/0.
pub fn gauge_diameter_mm(n: i32) -> f64 {
    0.005 * MM_PER_INCH * 92f64.powf(f64::from(36 - n) / 39.0)
}

/// The same formula backwards. Seldom a whole number.
pub fn gauge_of_diameter(mm: f64) -> f64 {
    36.0 - 39.0 * (mm / (0.005 * MM_PER_INCH)).ln() / 92f64.ln()
}

fn area_of_diameter(mm: f64) -> f64 {
    std::f64::consts::FRAC_PI_4 * mm * mm
}

fn diameter_of_area(mm2: f64) -> f64 {
    (mm2 / std::f64::consts::FRAC_PI_4).sqrt()
}

/// A circular mil is the area of a circle 0.001 in wide.
fn area_of_kcmil(kcmil: f64) -> f64 {
    area_of_diameter(0.001 * MM_PER_INCH) * 1000.0 * kcmil
}

/// A size that can be bought: a gauge, or a kcmil size above 4/0.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Standard {
    Awg(i32),
    Kcmil(f64),
}

impl Standard {
    /// From thin to thick.
    fn all() -> impl DoubleEndedIterator<Item = Standard> {
        (-3..=40).rev().map(Standard::Awg).chain(KCMIL.into_iter().map(Standard::Kcmil))
    }

    fn area(self) -> f64 {
        match self {
            Standard::Awg(n) => area_of_diameter(gauge_diameter_mm(n)),
            Standard::Kcmil(k) => area_of_kcmil(k),
        }
    }

    fn name(self) -> String {
        match self {
            Standard::Awg(n) if n <= 0 => format!("AWG {}/0", 1 - n),
            Standard::Awg(n) => format!("AWG {n}"),
            Standard::Kcmil(k) => format!("{k} kcmil"),
        }
    }
}

/// Five significant digits: as many as the resistivity has.
fn round(value: f64) -> f64 {
    gizza_ai_number_text::plain(value, 5).parse().unwrap_or(value)
}

/// Percentages of the supply: four digits.
fn round_percent(value: f64) -> f64 {
    gizza_ai_number_text::plain(value, 4).parse().unwrap_or(value)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Near {
    pub size: String,
    pub diameter_mm: f64,
    pub area_mm2: f64,
    /// Positive if this size is larger than the wire.
    pub area_difference_percent: f64,
}

impl Near {
    fn new(s: Standard, area: f64) -> Near {
        Near {
            size: s.name(),
            diameter_mm: round(diameter_of_area(s.area())),
            area_mm2: round(s.area()),
            area_difference_percent: difference(s.area(), area),
        }
    }
}

/// How much larger than `area` in percent, without the noise of equal sizes.
fn difference(other: f64, area: f64) -> f64 {
    let percent = (other / area - 1.0) * 100.0;
    if percent.abs() < 1e-6 { 0.0 } else { gizza_ai_number_text::plain(percent, 3).parse().unwrap_or(percent) }
}

/// For a wire given by its diameter or area.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Gauges {
    /// Where the wire is on the AWG scale. None above 4/0, where kcmil takes over.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculated_gauge: Option<f64>,
    pub nearest: Near,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_thicker: Option<Near>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_thinner: Option<Near>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SizeDrop {
    pub size: String,
    pub drop_percent: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Run {
    pub system: &'static str,
    pub one_way_length_m: f64,
    pub length_used: String,
    pub resistance_ohm: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_a: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voltage_drop_v: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_lost_w: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supply_voltage_v: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voltage_drop_percent: Option<f64>,
    /// None if the drop is as large as the supply voltage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voltage_at_load_v: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_drop_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub within_allowed_drop: Option<bool>,
    /// None if even 2000 kcmil is too thin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smallest_size: Option<SizeDrop>,
    /// Odd gauges from 5 up are seldom in the shops.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_even_gauge: Option<SizeDrop>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longest_one_way_length_m: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculation: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Output {
    /// The answer in one sentence.
    pub result: String,
    pub size: String,
    pub metal: &'static str,
    pub temperature_c: f64,
    pub diameter_mm: f64,
    pub diameter_in: f64,
    pub area_mm2: f64,
    pub area_kcmil: f64,
    pub circular_mils: f64,
    pub ohm_per_km: f64,
    pub ohm_per_1000_ft: f64,
    /// None below 0.4 mm².
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nearest_metric_mm2: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nearest_metric_difference_percent: Option<f64>,
    /// Only if the nearest one is smaller than the wire.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_larger_metric_mm2: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gauges: Option<Gauges>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<Run>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    pub basis: &'static str,
    pub warning: &'static str,
}

/// What the run asks for, in metres, amperes, volts and percent.
struct Load {
    system: System,
    length: Option<f64>,
    current: Option<f64>,
    voltage: Option<f64>,
    limit: f64,
}

impl Load {
    /// The drop in volts for a wire with this resistance per km.
    fn drop(&self, ohm_per_km: f64) -> Option<f64> {
        Some(self.system.factor() * self.current? * ohm_per_km * self.length? / 1000.0)
    }

    fn percent(&self, ohm_per_km: f64) -> Option<f64> {
        Some(self.drop(ohm_per_km)? / self.voltage? * 100.0)
    }

    /// Tolerates floating-point noise: exactly 3% is within 3%.
    fn fits(&self, percent: f64) -> bool {
        percent <= self.limit * (1.0 + 1e-9)
    }
}

pub fn calculate(input: &Input) -> Result<Output, String> {
    let mut notes = Vec::new();
    let wire = parse::wire(input.wire, &mut notes)?;
    let metal = parse::metal(input.metal)?;
    let temperature = parse::temperature(input.temperature, &mut notes)?;
    let system = parse::system(input.system)?;
    let load = Load {
        system,
        length: parse::length(input.length, &mut notes)?,
        current: parse::current(input.current, &mut notes)?,
        voltage: parse::voltage(input.voltage, system, &mut notes)?,
        limit: parse::max_drop(input.max_drop, &mut notes)?,
    };
    let (resistivity, coefficient) = metal.constants();
    let resistivity = resistivity * (1.0 + coefficient * (temperature - 20.0));
    // Ω·m / mm² is 1e6 Ω/m.
    let ohm_per_km = |area: f64| resistivity * 1e9 / area;

    let smallest = match load.percent(1.0) {
        Some(_) => Standard::all().find(|s| load.percent(ohm_per_km(s.area())).is_some_and(|p| load.fits(p))),
        None => None,
    };
    let (size, area, standard) = match wire {
        Wire::Gauge(n) => (Standard::Awg(n).name(), Standard::Awg(n).area(), true),
        Wire::Area { mm2, shown } => match KCMIL.into_iter().find(|k| (area_of_kcmil(*k) / mm2 - 1.0).abs() < 1e-6) {
            Some(k) => (Standard::Kcmil(k).name(), mm2, true),
            None => (shown, mm2, false),
        },
        Wire::Find => {
            let missing: Vec<&str> =
                [("length", load.length), ("current", load.current), ("voltage", load.voltage)].iter().filter(|(_, v)| v.is_none()).map(|(n, _)| *n).collect();
            if !missing.is_empty() {
                return Err(format!(
                    "wire is empty or \"find\", so the smallest wire is looked for. That also needs: {}. Or enter a wire, for example 12 (AWG 12), 4/0, 2.05 mm or 2.5 mm².",
                    missing.join(", ")
                ));
            }
            let s = smallest.ok_or_else(|| {
                let thickest = load.percent(ohm_per_km(area_of_kcmil(2000.0))).unwrap_or_default();
                format!(
                    "No wire up to 2000 kcmil keeps the voltage drop within {}%: even that one loses {}%. Check the units of length, current and voltage, or use a shorter run, a higher voltage or a larger max_drop.",
                    report::digits(load.limit, 5),
                    report::digits(thickest, 4)
                )
            })?;
            (s.name(), s.area(), true)
        }
    };
    let found = is_find(input.wire);

    let diameter = diameter_of_area(area);
    let kcmil = area / area_of_kcmil(1.0);
    let ohm = ohm_per_km(area);
    let nearest_metric = (area >= METRIC_FROM).then(|| *METRIC.iter().min_by(|a, b| (*a - area).abs().total_cmp(&(*b - area).abs())).unwrap_or(&0.5));
    let gauges = (!standard).then(|| gauges(area));
    if load.length.is_none() && (load.current.is_some() || load.voltage.is_some()) {
        notes.push("There is no voltage drop, because length is empty. Add the one-way length with its unit, for example 30 m or 100 ft.".into());
    }
    let run = load.length.map(|length| run(&load, length, ohm, smallest, &ohm_per_km, &mut notes));

    let mut output = Output {
        result: String::new(),
        size,
        metal: metal.name(),
        temperature_c: round(temperature),
        diameter_mm: round(diameter),
        diameter_in: round(diameter / MM_PER_INCH),
        area_mm2: round(area),
        area_kcmil: round(kcmil),
        circular_mils: round(kcmil * 1000.0),
        ohm_per_km: round(ohm),
        ohm_per_1000_ft: round(ohm * M_PER_FOOT),
        nearest_metric_mm2: nearest_metric,
        nearest_metric_difference_percent: nearest_metric.map(|m| difference(m, area)),
        next_larger_metric_mm2: nearest_metric.filter(|m| difference(*m, area) < 0.0).and_then(|_| METRIC.into_iter().find(|m| *m > area)),
        gauges,
        run,
        notes,
        basis: BASIS,
        warning: NO_AMPACITY,
    };
    if output.run.as_ref().is_some_and(|r| r.voltage_drop_v.is_some()) {
        output.warning = NO_SAFETY_RATING;
    }
    output.result = report::sentence(&output, found);
    Ok(output)
}

fn gauges(area: f64) -> Gauges {
    let calculated = gauge_of_diameter(diameter_of_area(area));
    let nearest = if calculated >= -3.0 {
        // The input is at most half a gauge thinner than 40.
        Standard::Awg((calculated.round() as i32).clamp(-3, 40))
    } else {
        Standard::all().min_by(|a, b| (a.area() - area).abs().total_cmp(&(b.area() - area).abs())).unwrap_or(Standard::Awg(-3))
    };
    let same = |s: &Standard| (s.area() / area - 1.0).abs() < 1e-6;
    let exact = same(&nearest);
    Gauges {
        calculated_gauge: (calculated >= -3.0 - 1e-6).then(|| (calculated * 100.0).round() / 100.0 + 0.0),
        nearest: Near::new(nearest, area),
        next_thicker: Standard::all().find(|s| !exact && s.area() > area).map(|s| Near::new(s, area)),
        next_thinner: Standard::all().rev().find(|s| !exact && s.area() < area).map(|s| Near::new(s, area)),
    }
}

fn run(load: &Load, length: f64, ohm: f64, smallest: Option<Standard>, ohm_per_km: &dyn Fn(f64) -> f64, notes: &mut Vec<String>) -> Run {
    let drop = load.drop(ohm);
    let percent = load.percent(ohm);
    if drop.is_none() {
        notes.push("There is no voltage drop, because current is empty. Add it, for example 15 A.".into());
    } else if percent.is_none() {
        notes.push("The drop is only given in volts, because voltage is empty. Add the supply voltage, for example 12 V, for the percentage and the smallest size.".into());
    }
    if percent.is_some_and(|p| p >= 100.0) {
        notes.push("The calculated drop is as large as the supply voltage or larger, so this current cannot flow through this wire.".into());
    }
    if percent.is_some() && smallest.is_none() {
        notes.push("No wire up to 2000 kcmil keeps the drop within the allowed value. Check the units, or use a shorter run or a higher voltage.".into());
    }
    let result = |s: Standard| Some(SizeDrop { size: s.name(), drop_percent: round_percent(load.percent(ohm_per_km(s.area()))?) });
    let even = match smallest {
        Some(Standard::Awg(n)) if n >= 5 && n % 2 == 1 => Some(Standard::Awg(n - 1)),
        _ => None,
    };
    let conductors = load.system.conductors();
    Run {
        system: load.system.name(),
        one_way_length_m: round(length),
        length_used: load.system.length_used().into(),
        resistance_ohm: round(ohm * length / 1000.0 * load.system.trips()),
        current_a: load.current.map(round),
        voltage_drop_v: drop.map(round),
        power_lost_w: load.current.map(|i| round(conductors * i * i * ohm * length / 1000.0)),
        supply_voltage_v: load.voltage.map(round),
        voltage_drop_percent: percent.map(round_percent),
        voltage_at_load_v: drop.zip(load.voltage).map(|(d, v)| v - d).filter(|v| *v > 0.0).map(round),
        allowed_drop_percent: percent.map(|_| round(load.limit)),
        within_allowed_drop: percent.map(|p| load.fits(p)),
        smallest_size: smallest.and_then(result),
        next_even_gauge: even.and_then(result),
        longest_one_way_length_m: percent.map(|p| round_down(length * load.limit / p)),
        calculation: drop.map(|d| {
            format!(
                "{} × {} × {} Ω/km × {} km = {}",
                load.system.factor_text(),
                report::unit(load.current.unwrap_or_default(), "A"),
                report::digits(ohm, 5),
                report::digits(length / 1000.0, 5),
                report::unit(d, "V")
            )
        }),
    }
}

/// To four digits, so that the length still fits. The small factor keeps 50 from becoming 49.99.
pub(crate) fn round_down(value: f64) -> f64 {
    let step = 10f64.powf(value.log10().floor() - 3.0);
    round((value * (1.0 + 1e-9) / step).floor() * step)
}
