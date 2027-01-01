//! The published formulas, without rounding or range checks.

pub fn to_c(f: f64) -> f64 {
    (f - 32.0) / 1.8
}

pub fn to_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

/// US National Weather Service, www.wpc.ncep.noaa.gov/html/heatindex_equation.shtml:
/// the simple formula while it gives less than 80 °F, otherwise the Rothfusz regression
/// (Technical Attachment SR 90-23) with its two adjustments. °F and percent.
pub fn heat_index_f(t: f64, rh: f64) -> f64 {
    let simple = 0.5 * (t + 61.0 + (t - 68.0) * 1.2 + rh * 0.094);
    if simple < 80.0 {
        return simple;
    }
    let hi = -42.379 + 2.04901523 * t + 10.14333127 * rh - 0.22475541 * t * rh - 0.00683783 * t * t - 0.05481717 * rh * rh
        + 0.00122874 * t * t * rh
        + 0.00085282 * t * rh * rh
        - 0.00000199 * t * t * rh * rh;
    if rh < 13.0 && (80.0..=112.0).contains(&t) {
        hi - (13.0 - rh) / 4.0 * ((17.0 - (t - 95.0).abs()) / 17.0).sqrt()
    } else if rh > 85.0 && (80.0..=87.0).contains(&t) {
        hi + (rh - 85.0) / 10.0 * ((87.0 - t) / 5.0)
    } else {
        hi
    }
}

/// US National Weather Service 2001, weather.gov/safety/cold-wind-chill-chart. °F and mph.
pub fn wind_chill_f(t: f64, mph: f64) -> f64 {
    let v = mph.powf(0.16);
    35.74 + 0.6215 * t - 35.75 * v + 0.4275 * t * v
}

/// The same index in metric units, climate.weather.gc.ca/glossary_e.html. °C and km/h.
pub fn wind_chill_c(t: f64, kmh: f64) -> f64 {
    let v = kmh.powf(0.16);
    13.12 + 0.6215 * t - 11.37 * v + 0.3965 * t * v
}

/// Environment and Climate Change Canada for 0 to 5 km/h at 0 °C or colder, same source.
pub fn wind_chill_light_wind_c(t: f64, kmh: f64) -> f64 {
    t + (-1.59 + 0.1345 * t) / 5.0 * kmh
}

const A: f64 = 17.625;
const B: f64 = 243.04;

/// Magnus formula with the constants of Alduchov and Eskridge 1996. °C and percent.
pub fn dew_point_c(t: f64, rh: f64) -> f64 {
    let g = (rh / 100.0).ln() + A * t / (B + t);
    B * g / (A - g)
}

/// The same formula the other way round.
pub fn relative_humidity(t: f64, dew: f64) -> f64 {
    100.0 * (A * dew / (B + dew) - A * t / (B + t)).exp()
}

/// Masterton and Richardson 1979, as in climate.weather.gc.ca/glossary_e.html. Both in °C.
pub fn humidex(t: f64, dew: f64) -> f64 {
    let e = 6.11 * (5417.7530 * (1.0 / 273.15 - 1.0 / (273.15 + dew))).exp();
    t + 0.5555 * (e - 10.0)
}
