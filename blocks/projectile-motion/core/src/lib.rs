//! Projectile motion over flat ground without air resistance: the flight for a
//! speed and an angle, or the speed or angle that hits a target.
mod parse;
mod render;
#[cfg(test)]
mod tests;

pub use parse::{Quantity, Units, BODIES, MAX_CHARS, MAX_GRAVITY, MAX_LENGTH, MAX_SPEED, MIN_GRAVITY, MIN_SIZE, STANDARD_G};

pub const MAX_TABLE_POINTS: u32 = 500;
/// From this size on, the result has a note about the shape of the planet.
const LARGE: f64 = 50_000.0;

/// All fields as text; blank is the default.
#[derive(Clone, Debug, Default)]
pub struct Input<'a> {
    pub speed: &'a str,
    pub angle: &'a str,
    pub height: &'a str,
    pub landing_height: &'a str,
    pub distance: &'a str,
    pub gravity: &'a str,
    pub units: &'a str,
    pub table_points: &'a str,
}

/// One flight, in SI units and degrees. It ends at the landing height, or at
/// the target if a speed or angle was calculated.
#[derive(Clone, Debug)]
pub struct Path {
    pub speed: f64,
    pub angle: f64,
    pub vx: f64,
    pub vy: f64,
    pub time: f64,
    pub range: f64,
    pub top: f64,
    pub top_time: f64,
    pub end_vy: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Solved {
    /// Speed and angle were given.
    Nothing,
    Speed,
    Angle,
}

/// Where the projectile is at the distance that was asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    Height { y: f64, time: f64, vy: f64 },
    LandedBefore,
    Vertical,
}

#[derive(Clone, Debug)]
pub struct Solution {
    pub units: Units,
    pub solved: Solved,
    /// Two if a low and a high angle hit the target; the low one is first.
    pub paths: Vec<Path>,
    pub height: Quantity,
    pub landing: Quantity,
    pub distance: Option<Quantity>,
    pub at: Option<At>,
    pub gravity: Quantity,
    pub body: Option<&'static str>,
    pub speed: Option<Quantity>,
    pub angle: Option<Quantity>,
    /// The angle in degrees and the range of the longest shot at this speed.
    pub farthest: Option<(f64, f64)>,
    pub table_points: u32,
    pub notes: Vec<String>,
}

/// Six significant digits, without trailing zeros and without an exponent.
/// Whole numbers keep all their digits.
pub fn sig(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        return if v == 0.0 { "0".into() } else { v.to_string() };
    }
    let decimals = (5 - v.abs().log10().floor() as i32).clamp(0, 20) as usize;
    let s = format!("{v:.decimals$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s };
    if s.trim_start_matches('-').bytes().all(|b| b == b'0' || b == b'.') { "0".into() } else { s.into() }
}

/// Sine and cosine of an angle in degrees, exact where they are simple.
fn sin_cos(degrees: f64) -> (f64, f64) {
    let (s, c) = match degrees.abs() {
        0.0 => (0.0, 1.0),
        30.0 => (0.5, 0.75f64.sqrt()),
        45.0 => (0.5f64.sqrt(), 0.5f64.sqrt()),
        60.0 => (0.75f64.sqrt(), 0.5),
        90.0 => (1.0, 0.0),
        a => a.to_radians().sin_cos(),
    };
    (s.copysign(degrees), c)
}

struct Setting {
    h: f64,
    landing: f64,
    g: f64,
}

impl Path {
    fn new(speed: f64, angle: f64, s: &Setting, time: f64, range: f64, end_vy: Option<f64>) -> Self {
        let (sin, cos) = sin_cos(angle);
        let (vx, vy) = (speed * cos, speed * sin);
        let top_time = vy / s.g;
        let (top, top_time) = if vy <= 0.0 {
            (s.h, 0.0)
        } else if top_time <= time {
            (s.h + vy * vy / (2.0 * s.g), top_time)
        } else {
            (s.landing, time)
        };
        Self { speed, angle, vx, vy, time, range, top, top_time, end_vy: end_vy.unwrap_or(vy - s.g * time) }
    }

    pub fn y(&self, h: f64, g: f64, t: f64) -> f64 {
        h + (self.vy - g * t / 2.0) * t
    }

    /// Still going up when it hits the target.
    pub fn rising(&self) -> bool {
        self.end_vy > 1e-9 * self.speed
    }
}

/// From launch until the projectile comes down to the landing height.
fn fly(speed: f64, angle: f64, s: &Setting, show: &dyn Fn(f64) -> String) -> Result<Path, String> {
    let (sin, cos) = sin_cos(angle);
    let vy = speed * sin;
    let drop = s.h - s.landing;
    if drop == 0.0 && vy <= 0.0 {
        return Err(if speed == 0.0 {
            "With a speed of 0 at landing height, nothing moves. Enter a speed, or a launch height above the landing height.".into()
        } else {
            "The launch is at landing height and not aimed upward, so it is on the ground from the start. Use an angle above 0, or enter the launch height in height.".into()
        });
    }
    let mut square = vy * vy + 2.0 * s.g * drop;
    // The landing height is exactly the highest point, apart from rounding.
    if square.abs() <= 1e-12 * vy * vy {
        square = 0.0;
    }
    if drop < 0.0 && (vy <= 0.0 || square < 0.0) {
        let top = s.h + vy.max(0.0).powi(2) / (2.0 * s.g);
        return Err(format!(
            "The projectile never gets up to the landing height of {}: its highest point is {}. Use a higher speed or a steeper angle, or check the two heights.",
            show(s.landing),
            show(top)
        ));
    }
    let root = square.sqrt();
    let time = if vy >= 0.0 { (vy + root) / s.g } else { 2.0 * drop / (root - vy) };
    Ok(Path::new(speed, angle, s, time, speed * cos * time, Some(-root)))
}

fn hit(speed: f64, angle: f64, s: &Setting, d: f64) -> Path {
    let time = d / (speed * sin_cos(angle).1);
    Path::new(speed, angle, s, time, d, None)
}

fn wants_solving(text: &str) -> bool {
    matches!(text.trim().to_lowercase().as_str(), "solve" | "?" | "find" | "unknown")
}

pub fn solve(input: &Input) -> Result<Solution, String> {
    let mut notes = Vec::new();
    match calculate(input, &mut notes) {
        Ok(solution) => Ok(Solution { notes, ..solution }),
        // How the input was read can be the reason for the error.
        Err(e) if notes.is_empty() => Err(e),
        Err(e) => Err(format!("{e} Note: {}", notes.join(" "))),
    }
}

fn calculate(input: &Input, notes: &mut Vec<String>) -> Result<Solution, String> {
    let units = Units::new(input.units)?;
    let show = |v: f64| format!("{} {}", sig(v / units.meters()), units.length());
    let show_speed = |v: f64| format!("{} {}/s", sig(v / units.meters()), units.length());

    let distance = match input.distance.trim() {
        "" => None,
        text => Some(parse::length(text, "distance", units, notes)?),
    };
    let blank = |s: &str| s.trim().is_empty();
    let find = |s: &str| wants_solving(s) || (blank(s) && distance.is_some());
    let solved = match (find(input.speed), find(input.angle)) {
        (true, true) => return Err("Only one of speed and angle can be calculated. Enter the other one, and the distance to the target.".into()),
        (true, false) => Solved::Speed,
        (false, true) => Solved::Angle,
        (false, false) => Solved::Nothing,
    };
    if solved != Solved::Nothing && distance.is_none() {
        return Err("To calculate the speed or the angle, enter the distance to the target.".into());
    }
    if blank(input.speed) && blank(input.angle) && distance.is_none() {
        return Err("Enter a speed and an angle, for example 20 m/s and 45, or one of them and the distance to a target.".into());
    }
    for (name, text, example) in [("speed", input.speed, "20 m/s"), ("angle", input.angle, "45")] {
        if blank(text) && distance.is_none() {
            return Err(format!("{name} is missing. Enter for example {example}, or enter a distance to have the {name} calculated."));
        }
    }
    if distance.as_ref().is_some_and(|d| d.value <= 0.0) {
        return Err("distance must be more than 0. It is measured from the launch point, in the direction of the throw.".into());
    }
    let speed = if solved == Solved::Speed { None } else { Some(parse::speed(input.speed, units, notes)?) };
    let angle = if solved == Solved::Angle { None } else { Some(parse::angle(input.angle, notes)?) };
    let zero = Quantity { value: 0.0, given: None };
    let height = if blank(input.height) { zero.clone() } else { parse::length(input.height, "height", units, notes)? };
    let landing = if blank(input.landing_height) { zero } else { parse::length(input.landing_height, "landing_height", units, notes)? };
    if height.value < 0.0 && blank(input.landing_height) {
        let size = show(-height.value);
        return Err(format!(
            "height {} can be meant in two ways. If the launch is {size} above the landing point, enter height {size}. If it is {size} below, enter height 0 and landing_height {size}.",
            show(height.value)
        ));
    }
    let (gravity, body) = parse::gravity(input.gravity, units, notes)?;
    let table_points = table_points(input.table_points)?;
    let s = Setting { h: height.value, landing: landing.value, g: gravity.value };
    let up = s.landing - s.h;

    let mut at = None;
    let mut farthest = None;
    let paths = match (&speed, &angle, &distance) {
        (Some(v), Some(a), d) => {
            let path = fly(v.value, a.value, &s, &show)?;
            at = d.as_ref().map(|d| {
                let time = d.value / path.vx;
                if path.vx == 0.0 {
                    At::Vertical
                } else if d.value > path.range * (1.0 + 1e-6) {
                    At::LandedBefore
                } else {
                    let time = time.min(path.time);
                    At::Height { y: path.y(s.h, s.g, time), time, vy: path.vy - s.g * time }
                }
            });
            let root = (v.value * v.value - 2.0 * s.g * up).max(0.0).sqrt();
            if v.value > 0.0 && root > 1e-6 * v.value {
                farthest = Some((v.value.atan2(root).to_degrees(), v.value * root / s.g));
            }
            if up > 0.0 {
                notes.push("The projectile passes the landing height twice. The result is for the second time, on the way down.".into());
            }
            vec![path]
        }
        (None, Some(a), Some(d)) => {
            let (sin, cos) = sin_cos(a.value);
            if cos == 0.0 {
                return Err("A vertical launch never covers any distance. Use an angle between -90 and 90 degrees.".into());
            }
            // How far the straight line of aim passes above the target.
            let above = d.value * sin / cos - up;
            if above <= 1e-12 * d.value {
                return Err(format!(
                    "No speed hits this target at {}°: without gravity the shot would already pass at or below it. The angle must be more than {}°.",
                    sig(a.value),
                    sig(up.atan2(d.value).to_degrees())
                ));
            }
            let v = d.value / cos * (s.g / (2.0 * above)).sqrt();
            if v > MAX_SPEED {
                return Err(format!("This target needs more than {MAX_SPEED} m/s at this angle. Use another angle."));
            }
            vec![hit(v, a.value, &s, d.value)]
        }
        (Some(v), None, Some(d)) => {
            let (v, d) = (v.value, d.value);
            let line = up.hypot(d);
            // up + line, without cancellation for a target far below.
            let sum = if up >= 0.0 { up + line } else { d * d / (line - up) };
            let least = (s.g * sum).sqrt();
            let best = sum.atan2(d).to_degrees();
            let vv = v * v;
            let square = (vv - s.g * sum) * (vv + s.g * d * d / sum);
            if v < least * (1.0 - 1e-5) {
                return Err(format!(
                    "{} is too slow to hit this target at any angle. The lowest speed that reaches it is {}, at {}°.",
                    show_speed(v),
                    show_speed(least),
                    sig(best)
                ));
            }
            if square <= 1e-10 * vv * vv {
                notes.push("This is the lowest speed that reaches the target, so only one angle works.".into());
                vec![hit(least, best, &s, d)]
            } else {
                let root = square.sqrt();
                let high = (vv + root) / (s.g * d);
                let low = (2.0 * vv * up + s.g * d * d) / (d * (vv + root));
                vec![hit(v, low.atan().to_degrees(), &s, d), hit(v, high.atan().to_degrees(), &s, d)]
            }
        }
        _ => return Err("Enter a speed and an angle, or one of them and a distance.".into()),
    };
    if paths.iter().any(|p| p.range > LARGE || p.top - s.h.min(s.landing) > LARGE) {
        notes.push("At this size the curve of the planet and the weaker gravity higher up matter. The real path is different.".into());
    }
    Ok(Solution { units, solved, paths, height, landing, distance, at, gravity, body, speed, angle, farthest, table_points, notes: Vec::new() })
}

fn table_points(text: &str) -> Result<u32, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(0);
    }
    match text.parse::<f64>() {
        Ok(n) if n.fract() == 0.0 && (n == 0.0 || (2.0..=f64::from(MAX_TABLE_POINTS)).contains(&n)) => Ok(n as u32),
        _ => Err(format!("table_points must be 0 for no table, or a whole number from 2 to {MAX_TABLE_POINTS}.")),
    }
}
