//! The Moon's phases and appearance, after Jean Meeus, Astronomical Algorithms (2nd ed.):
//! chapter 49 for the instants of the phases, 47, 25 and 48 for the lit fraction.
//! Everything is seen from the centre of the Earth. Times are Julian Dates.

use super::tables::{LATITUDE, LONGITUDE_DISTANCE};

const AU_KM: f64 = 149_597_870.7;
const J2000: f64 = 2_451_545.0;
/// JD of 1970-01-01 00:00.
const UNIX_EPOCH: f64 = 2_440_587.5;

fn sin(degrees: f64) -> f64 {
    degrees.rem_euclid(360.0).to_radians().sin()
}

fn cos(degrees: f64) -> f64 {
    degrees.rem_euclid(360.0).to_radians().cos()
}

/// c[0] + c[1]·x + c[2]·x² ...
fn poly(x: f64, c: &[f64]) -> f64 {
    c.iter().rev().fold(0.0, |sum, c| sum * x + c)
}

/// Terrestrial Time minus Universal Time in seconds: how far the Earth's rotation is behind
/// a uniform clock. Measured until 2025, a long-term forecast after that. Values from Skyfield
/// 1.55, which joins IERS data with Stephenson, Morrison and Hohenkerk (2016).
#[rustfmt::skip]
const DELTA_T: [(f64, f64); 57] = [
    (1600.0, 109.1), (1620.0, 79.5), (1640.0, 54.4), (1660.0, 35.0), (1680.0, 21.6), (1700.0, 14.1),
    (1720.0, 12.1), (1740.0, 14.7), (1760.0, 19.0), (1780.0, 21.4), (1800.0, 18.4), (1820.0, 16.5),
    (1840.0, 7.6), (1860.0, 9.0), (1880.0, -3.2), (1900.0, -2.0), (1905.0, 4.9), (1910.0, 11.1),
    (1915.0, 17.5), (1920.0, 21.6), (1925.0, 23.8), (1930.0, 24.4), (1935.0, 24.2), (1940.0, 24.4),
    (1945.0, 27.1), (1950.0, 28.9), (1955.0, 30.4), (1960.0, 33.1), (1965.0, 35.1), (1970.0, 39.9),
    (1975.0, 45.5), (1980.0, 50.5), (1985.0, 54.3), (1990.0, 56.9), (1995.0, 60.8), (2000.0, 63.8),
    (2005.0, 64.7), (2010.0, 66.1), (2015.0, 67.6), (2020.0, 69.4), (2025.0, 69.1), (2030.0, 69.1),
    (2040.0, 69.7), (2050.0, 71.4), (2060.0, 74.2), (2070.0, 78.1), (2080.0, 83.0), (2090.0, 88.9),
    (2100.0, 95.9), (2150.0, 146.3), (2200.0, 221.6), (2250.0, 321.1), (2300.0, 443.9), (2350.0, 589.2),
    (2400.0, 756.2), (2500.0, 1151.6), (2600.0, 1623.5),
];

pub fn delta_t(jd: f64) -> f64 {
    let year = 2000.0 + (jd - J2000) / 365.25;
    // The first and last segments also serve the years just outside the table.
    let i = DELTA_T.partition_point(|(y, _)| *y <= year).clamp(1, DELTA_T.len() - 1);
    let ((y0, a), (y1, b)) = (DELTA_T[i - 1], DELTA_T[i]);
    a + (b - a) * (year - y0) / (y1 - y0)
}

/// Unix seconds to a Julian Date in Terrestrial Time.
pub fn jd_tt(unix: i64) -> f64 {
    let jd = UNIX_EPOCH + unix as f64 / 86_400.0;
    jd + delta_t(jd) / 86_400.0
}

/// Quarters of a lunation counted from the New Moon of 2000-01-06; divisible by 4 at New Moon.
/// This one is surely before the moment (by one to two months).
pub fn quarter_before(unix: i64) -> i64 {
    let days = jd_tt(unix) - 2_451_550.1;
    ((days / 29.530_588_861).floor() as i64 - 1) * 4
}

/// The instant of a phase in Unix seconds.
pub fn phase_unix(quarter: i64) -> f64 {
    let tt = phase_jde(quarter);
    (tt - delta_t(tt) / 86_400.0 - UNIX_EPOCH) * 86_400.0
}

/// Chapter 49: the instant of a phase in Terrestrial Time.
pub fn phase_jde(quarter: i64) -> f64 {
    let k = quarter as f64 / 4.0;
    let t = k / 1236.85;
    let mean = 2_451_550.097_66
        + 29.530_588_861 * k
        + t * t * poly(t, &[0.000_154_37, -0.000_000_150, 0.000_000_000_73]);
    let e = poly(t, &[1.0, -0.002_516, -0.000_007_4]);
    // Mean anomalies of the Sun and the Moon, the Moon's argument of latitude, and the
    // longitude of its ascending node.
    let m = 2.5534 + 29.105_356_70 * k + t * t * poly(t, &[-0.000_001_4, -0.000_000_11]);
    let l = 201.5643 + 385.816_935_28 * k + t * t * poly(t, &[0.010_758_2, 0.000_012_38, -0.000_000_058]);
    let f = 160.7108 + 390.670_502_84 * k + t * t * poly(t, &[-0.001_611_8, -0.000_002_27, 0.000_000_011]);
    let node = 124.7746 - 1.563_755_88 * k + t * t * poly(t, &[0.002_067_2, 0.000_002_15]);

    /// Coefficient in 1e-5 days, then the multiples of M, M' and F.
    type Term = (f64, i8, i8, i8);
    #[rustfmt::skip]
    const NEW: [Term; 24] = [
        (-40720.0, 0, 1, 0), (17241.0, 1, 0, 0), (1608.0, 0, 2, 0), (1039.0, 0, 0, 2), (739.0, -1, 1, 0),
        (-514.0, 1, 1, 0), (208.0, 2, 0, 0), (-111.0, 0, 1, -2), (-57.0, 0, 1, 2), (56.0, 1, 2, 0),
        (-42.0, 0, 3, 0), (42.0, 1, 0, 2), (38.0, 1, 0, -2), (-24.0, -1, 2, 0), (-7.0, 2, 1, 0),
        (4.0, 0, 2, -2), (4.0, 3, 0, 0), (3.0, 1, 1, -2), (3.0, 0, 2, 2), (-3.0, 1, 1, 2),
        (3.0, -1, 1, 2), (-2.0, -1, 1, -2), (-2.0, 1, 3, 0), (2.0, 0, 4, 0),
    ];
    #[rustfmt::skip]
    const FULL: [Term; 24] = [
        (-40614.0, 0, 1, 0), (17302.0, 1, 0, 0), (1614.0, 0, 2, 0), (1043.0, 0, 0, 2), (734.0, -1, 1, 0),
        (-515.0, 1, 1, 0), (209.0, 2, 0, 0), (-111.0, 0, 1, -2), (-57.0, 0, 1, 2), (56.0, 1, 2, 0),
        (-42.0, 0, 3, 0), (42.0, 1, 0, 2), (38.0, 1, 0, -2), (-24.0, -1, 2, 0), (-7.0, 2, 1, 0),
        (4.0, 0, 2, -2), (4.0, 3, 0, 0), (3.0, 1, 1, -2), (3.0, 0, 2, 2), (-3.0, 1, 1, 2),
        (3.0, -1, 1, 2), (-2.0, -1, 1, -2), (-2.0, 1, 3, 0), (2.0, 0, 4, 0),
    ];
    #[rustfmt::skip]
    const HALF: [Term; 24] = [
        (-62801.0, 0, 1, 0), (17172.0, 1, 0, 0), (-1183.0, 1, 1, 0), (862.0, 0, 2, 0), (804.0, 0, 0, 2),
        (454.0, -1, 1, 0), (204.0, 2, 0, 0), (-180.0, 0, 1, -2), (-70.0, 0, 1, 2), (-40.0, 0, 3, 0),
        (-34.0, -1, 2, 0), (32.0, 1, 0, 2), (32.0, 1, 0, -2), (-28.0, 2, 1, 0), (27.0, 1, 2, 0),
        (-5.0, -1, 1, -2), (4.0, 0, 2, 2), (-4.0, 1, 1, 2), (4.0, -2, 1, 0), (3.0, 1, 1, -2),
        (3.0, 3, 0, 0), (2.0, 0, 2, -2), (2.0, -1, 1, 2), (-2.0, 1, 3, 0),
    ];
    let phase = quarter.rem_euclid(4);
    let terms = match phase {
        0 => &NEW,
        2 => &FULL,
        _ => &HALF,
    };
    let mut sum = -17.0 * sin(node);
    for &(c, dm, dl, df) in terms {
        // The book leaves the factor E out of the smallest terms, where it changes nothing.
        let factor = if c.abs() < 6.0 { 1.0 } else { e.powi(i32::from(dm.abs())) };
        sum += c * factor * sin(f64::from(dm) * m + f64::from(dl) * l + f64::from(df) * f);
    }
    if phase % 2 == 1 {
        let w = 306.0 - 38.0 * e * cos(m) + 26.0 * cos(l) - 2.0 * cos(l - m) + 2.0 * cos(l + m) + 2.0 * cos(2.0 * f);
        sum += if phase == 1 { w } else { -w };
    }
    // Planetary terms: 1e-6 days, then the angle at k = 0 and its change per lunation.
    #[rustfmt::skip]
    const PLANETS: [(f64, f64, f64); 14] = [
        (325.0, 299.77, 0.107_408), (165.0, 251.88, 0.016_321), (164.0, 251.83, 26.651_886),
        (126.0, 349.42, 36.412_478), (110.0, 84.66, 18.206_239), (62.0, 141.74, 53.303_771),
        (60.0, 207.14, 2.453_732), (56.0, 154.84, 7.306_860), (47.0, 34.52, 27.261_239),
        (42.0, 207.19, 0.121_824), (40.0, 291.34, 1.844_379), (37.0, 161.72, 24.198_154),
        (35.0, 239.56, 25.513_099), (23.0, 331.55, 3.592_518),
    ];
    let planets: f64 = PLANETS
        .iter()
        .enumerate()
        .map(|(i, (c, a, b))| c * sin(a + b * k - if i == 0 { 0.009_173 * t * t } else { 0.0 }))
        .sum();
    mean + sum * 1e-5 + planets * 1e-6
}

/// The Moon at a moment, seen from the centre of the Earth.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    /// Lit part of the disc, 0 to 1.
    pub lit: f64,
    /// The Moon's ecliptic longitude minus the Sun's, 0 to 360 degrees: 0 at New Moon, 180 at
    /// Full Moon.
    pub angle: f64,
    pub distance_km: f64,
}

/// Longitude and latitude in degrees (without nutation) and distance in km: chapter 47.
pub fn moon(jde: f64) -> (f64, f64, f64) {
    let t = (jde - J2000) / 36_525.0;
    let mean = poly(t, &[218.316_447_7, 481_267.881_234_21, -0.001_578_6, 1.0 / 538_841.0, -1.0 / 65_194_000.0]);
    let d = poly(t, &[297.850_192_1, 445_267.111_403_4, -0.001_881_9, 1.0 / 545_868.0, -1.0 / 113_065_000.0]);
    let m = poly(t, &[357.529_109_2, 35_999.050_290_9, -0.000_153_6, 1.0 / 24_490_000.0]);
    let l = poly(t, &[134.963_396_4, 477_198.867_505_5, 0.008_741_4, 1.0 / 69_699.0, -1.0 / 14_712_000.0]);
    let f = poly(t, &[93.272_095_0, 483_202.017_523_3, -0.003_653_9, -1.0 / 3_526_000.0, 1.0 / 863_310_000.0]);
    let a1 = 119.75 + 131.849 * t;
    let a2 = 53.09 + 479_264.290 * t;
    let a3 = 313.45 + 481_266.484 * t;
    let e = poly(t, &[1.0, -0.002_516, -0.000_007_4]);
    let argument = |[nd, nm, nl, nf]: [i8; 4]| {
        let angle = f64::from(nd) * d + f64::from(nm) * m + f64::from(nl) * l + f64::from(nf) * f;
        (angle, e.powi(i32::from(nm.abs())))
    };
    let mut longitude = 3958.0 * sin(a1) + 1962.0 * sin(mean - f) + 318.0 * sin(a2);
    let mut metres = 0.0;
    for (multiples, sine, cosine) in LONGITUDE_DISTANCE {
        let (angle, factor) = argument(multiples);
        longitude += f64::from(sine) * factor * sin(angle);
        metres += f64::from(cosine) * factor * cos(angle);
    }
    let mut latitude = -2235.0 * sin(mean)
        + 382.0 * sin(a3)
        + 175.0 * (sin(a1 - f) + sin(a1 + f))
        + 127.0 * sin(mean - l)
        - 115.0 * sin(mean + l);
    for (multiples, sine) in LATITUDE {
        let (angle, factor) = argument(multiples);
        latitude += f64::from(sine) * factor * sin(angle);
    }
    ((mean + longitude * 1e-6).rem_euclid(360.0), latitude * 1e-6, 385_000.56 + metres / 1000.0)
}

/// The Sun's longitude in degrees, with aberration and without nutation, and its distance in
/// km: chapter 25, low accuracy (0.01 degrees).
fn sun(jde: f64) -> (f64, f64) {
    let t = (jde - J2000) / 36_525.0;
    let mean = poly(t, &[280.466_46, 36_000.769_83, 0.000_303_2]);
    let m = poly(t, &[357.529_11, 35_999.050_29, -0.000_153_7]);
    let e = poly(t, &[0.016_708_634, -0.000_042_037, -0.000_000_126_7]);
    let centre = poly(t, &[1.914_602, -0.004_817, -0.000_014]) * sin(m)
        + poly(t, &[0.019_993, -0.000_101]) * sin(2.0 * m)
        + 0.000_289 * sin(3.0 * m);
    let radius = 1.000_001_018 * (1.0 - e * e) / (1.0 + e * cos(m + centre));
    (mean + centre - 0.005_69, radius * AU_KM)
}

/// Chapter 48.
pub fn look(jde: f64) -> Look {
    let (longitude, latitude, distance_km) = moon(jde);
    let (sun_longitude, sun_km) = sun(jde);
    let angle = (longitude - sun_longitude).rem_euclid(360.0);
    // The angle between the two in the sky, then the angle at the Moon.
    let cos_apart = cos(latitude) * cos(angle);
    let sin_apart = (1.0 - cos_apart * cos_apart).max(0.0).sqrt();
    let at_moon = (sun_km * sin_apart).atan2(distance_km - sun_km * cos_apart);
    Look { lit: (1.0 + at_moon.cos()) / 2.0, angle, distance_km }
}
