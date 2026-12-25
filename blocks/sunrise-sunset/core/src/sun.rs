//! Where the Sun is in the sky, after Jean Meeus, Astronomical Algorithms (2nd ed.),
//! chapters 12, 13, 22 and 25: the equations behind the NOAA Solar Calculator, with
//! apparent sidereal time instead of the equation of time. Good to about 0.01 degrees.

const J2000: f64 = 2_451_545.0;
/// JD of 1970-01-01 00:00.
const UNIX_EPOCH: f64 = 2_440_587.5;

/// c[0] + c[1]·x + c[2]·x² ...
fn poly(x: f64, c: &[f64]) -> f64 {
    c.iter().rev().fold(0.0, |sum, c| sum * x + c)
}

/// How far the Earth's rotation is behind a uniform clock, in seconds. Rounded from the table
/// in moon-phase (Skyfield 1.55). 100 seconds move the Sun by only 0.001 degrees.
#[rustfmt::skip]
const DELTA_T: [(f64, f64); 9] = [
    (1600.0, 109.0), (1700.0, 14.0), (1900.0, -2.0), (2000.0, 64.0), (2100.0, 96.0), (2200.0, 222.0),
    (2300.0, 444.0), (2400.0, 756.0), (2600.0, 1624.0),
];

fn delta_t(jd: f64) -> f64 {
    let year = 2000.0 + (jd - J2000) / 365.25;
    let i = DELTA_T.partition_point(|(y, _)| *y <= year).clamp(1, DELTA_T.len() - 1);
    let ((y0, a), (y1, b)) = (DELTA_T[i - 1], DELTA_T[i]);
    a + (b - a) * (year - y0) / (y1 - y0)
}

/// Declination, and the hour angle at longitude 0 (0 to 360, west positive), in degrees.
fn position(unix: f64) -> (f64, f64) {
    let jd = UNIX_EPOCH + unix / 86_400.0;
    let t = (jd + delta_t(jd) / 86_400.0 - J2000) / 36_525.0;
    let mean = poly(t, &[280.466_46, 36_000.769_83, 0.000_303_2]);
    let m = poly(t, &[357.529_11, 35_999.050_29, -0.000_153_7]).to_radians();
    let centre = poly(t, &[1.914_602, -0.004_817, -0.000_014]) * m.sin()
        + poly(t, &[0.019_993, -0.000_101]) * (2.0 * m).sin()
        + 0.000_289 * (3.0 * m).sin();
    // Nutation, from the longitude of the Moon's ascending node; then aberration.
    let node = (125.04 - 1934.136 * t).to_radians();
    let nutation = -0.004_78 * node.sin();
    let longitude = (mean + centre - 0.005_69 + nutation).to_radians();
    let tilt = poly(t, &[23.439_291_1, -0.013_004_2, -0.000_000_16, 0.000_000_504]) + 0.002_56 * node.cos();
    let tilt = tilt.to_radians();
    let right_ascension = (tilt.cos() * longitude.sin()).atan2(longitude.cos()).to_degrees();
    let declination = (tilt.sin() * longitude.sin()).asin().to_degrees();

    let days = jd - J2000;
    let c = days / 36_525.0;
    let sidereal = 280.460_618_37 + 360.985_647_366_29 * days + c * c * (0.000_387_933 - c / 38_710_000.0)
        + nutation * tilt.cos();
    (declination, (sidereal - right_ascension).rem_euclid(360.0))
}

/// Degrees, north and east positive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub lat: f64,
    pub lon: f64,
}

impl Place {
    /// Hour angle, -180 to 180: 0 when the Sun is on the meridian.
    fn hour_angle(self, unix: f64) -> f64 {
        (position(unix).1 + self.lon + 180.0).rem_euclid(360.0) - 180.0
    }

    /// The solar noon nearest to a moment.
    pub fn noon_near(self, unix: f64) -> f64 {
        let first = unix - self.hour_angle(unix) * 240.0;
        (0..3).fold(first, |t, _| t - self.hour_angle(t) * 240.0)
    }

    /// Height of the Sun's center above the horizon, without refraction.
    pub fn altitude(self, unix: f64) -> f64 {
        let (dec, h) = position(unix);
        let (lat, dec, h) = (self.lat.to_radians(), dec.to_radians(), (h + self.lon).to_radians());
        (lat.sin() * dec.sin() + lat.cos() * dec.cos() * h.cos()).clamp(-1.0, 1.0).asin().to_degrees()
    }

    /// Direction of the Sun from true north, clockwise.
    pub fn azimuth(self, unix: f64) -> f64 {
        let (dec, h) = position(unix);
        let (lat, dec, h) = (self.lat.to_radians(), dec.to_radians(), (h + self.lon).to_radians());
        (-dec.cos() * h.sin()).atan2(dec.sin() * lat.cos() - dec.cos() * lat.sin() * h.cos()).to_degrees().rem_euclid(360.0)
    }
}

/// How much the air lifts the Sun, in degrees: the formula of the NOAA Solar Calculator.
pub fn refraction(altitude: f64) -> f64 {
    let tan = altitude.to_radians().tan();
    let seconds = if altitude > 85.0 {
        0.0
    } else if altitude > 5.0 {
        58.1 / tan - 0.07 / tan.powi(3) + 0.000_086 / tan.powi(5)
    } else if altitude > -0.575 {
        poly(altitude, &[1735.0, -518.2, 103.4, -12.79, 0.711])
    } else {
        -20.774 / tan
    };
    seconds / 3600.0
}

/// The 24 hours around a solar noon.
pub struct Day {
    place: Place,
    pub noon: f64,
    pub start: f64,
    pub end: f64,
    /// Altitudes every `STEP` seconds from `start` to `end`.
    samples: Vec<f64>,
    /// The highest sample.
    top: usize,
}

const STEP: f64 = 600.0;
const STEPS: usize = 144;

/// When the Sun passes one altitude on its way up and on its way down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crossing {
    pub up: Option<f64>,
    pub down: Option<f64>,
    /// Whether the Sun gets above the altitude at all.
    pub above: bool,
}

impl Day {
    pub fn new(place: Place, near: f64) -> Day {
        let noon = place.noon_near(near);
        let start = noon - 43_200.0;
        let samples: Vec<f64> = (0..=STEPS).map(|i| place.altitude(start + i as f64 * STEP)).collect();
        // From noon outward, so that equal heights, as at the pole, give noon.
        let top = (0..=STEPS).fold(STEPS / 2, |best, i| if samples[i] > samples[best] { i } else { best });
        Day { place, noon, start, end: noon + 43_200.0, samples, top }
    }

    fn at(&self, i: usize) -> f64 {
        self.start + i as f64 * STEP
    }

    /// Highest and lowest altitude of the day.
    pub fn range(&self) -> (f64, f64) {
        let (_, top) = self.highest();
        (top, self.samples.iter().copied().fold(top, f64::min))
    }

    /// The highest point is between two samples: narrow it down in thirds.
    fn highest(&self) -> (f64, f64) {
        let (mut a, mut b) = (self.at(self.top.saturating_sub(1)), self.at((self.top + 1).min(STEPS)));
        for _ in 0..30 {
            let third = (b - a) / 3.0;
            if self.place.altitude(a + third) < self.place.altitude(b - third) {
                a += third;
            } else {
                b -= third;
            }
        }
        let t = (a + b) / 2.0;
        (t, self.place.altitude(t))
    }

    pub fn crossing(&self, altitude: f64) -> Crossing {
        let (top_time, top) = self.highest();
        if top <= altitude {
            return Crossing { up: None, down: None, above: false };
        }
        let find = |below: Option<usize>| {
            below.map(|i| {
                let (mut low, mut high) = (self.at(i), top_time);
                // Next to the sample below, unless the highest point is closer.
                let next = if low < high { self.at(i + 1).min(high) } else { self.at(i - 1).max(high) };
                if self.place.altitude(next) > altitude {
                    high = next;
                }
                for _ in 0..30 {
                    let middle = (low + high) / 2.0;
                    if self.place.altitude(middle) > altitude { high = middle } else { low = middle }
                }
                (low + high) / 2.0
            })
        };
        let below = |i: &usize| self.samples[*i] <= altitude;
        Crossing {
            up: find((0..=self.top).rev().filter(|i| self.at(*i) < top_time).find(below)),
            down: find((self.top..=STEPS).filter(|i| self.at(*i) > top_time).find(below)),
            above: true,
        }
    }

    /// Degrees per minute.
    pub fn speed(&self, unix: f64) -> f64 {
        (self.place.altitude(unix + 30.0) - self.place.altitude(unix - 30.0)).abs()
    }
}
