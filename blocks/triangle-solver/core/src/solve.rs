//! The calculation. Index 0, 1, 2 is a, b, c; angle i is opposite side i, in degrees.
use crate::show::Style;

pub const SIDES: [&str; 3] = ["a", "b", "c"];
pub const ANGLES: [&str; 3] = ["A", "B", "C"];
/// Two lengths that differ less than this (relative) differ only by rounding.
const TINY: f64 = 1e-14;
/// Sides that close by less than this are on one line.
const FLAT: f64 = 1e-12;
pub const MIN_ANGLE: f64 = 0.0001;

#[derive(Clone, Debug)]
pub struct Triangle {
    pub sides: [f64; 3],
    pub angles: [f64; 3],
    pub area: f64,
}

/// Which parts were known.
#[derive(Clone, Copy, Debug)]
pub enum Case {
    Sss,
    /// Sides i and j and the angle k between them.
    Sas { i: usize, j: usize, k: usize },
    /// Sides i and j and the angle opposite i.
    Ssa { i: usize, j: usize, k: usize },
    /// Side s; the angle that was not given is k.
    OneSide { s: usize, k: usize },
}

impl Case {
    pub fn name(self) -> &'static str {
        match self {
            Case::Sss => "SSS",
            Case::Sas { .. } => "SAS",
            Case::Ssa { .. } => "SSA",
            Case::OneSide { s, k } if s == k => "ASA",
            Case::OneSide { .. } => "AAS",
        }
    }
}

#[derive(Debug)]
pub struct Solved {
    pub case: Case,
    pub triangles: Vec<Triangle>,
    pub notes: Vec<String>,
}

/// Sine and cosine of degrees from 0 to 180, exact for 90, and with the same digits for
/// angles that mirror each other.
pub fn sin_cos(degrees: f64) -> (f64, f64) {
    if degrees > 90.0 {
        let (s, c) = sin_cos(180.0 - degrees);
        return (s, -c);
    }
    if degrees > 45.0 {
        let (s, c) = (90.0 - degrees).to_radians().sin_cos();
        return (c, s);
    }
    degrees.to_radians().sin_cos()
}

fn angle(y: f64, x: f64) -> f64 {
    y.atan2(x).to_degrees()
}

/// Exactly three parts, at least one of them a side.
pub fn solve(sides: [Option<f64>; 3], angles: [Option<f64>; 3], style: Style) -> Result<Solved, String> {
    let known_sides: Vec<usize> = (0..3).filter(|i| sides[*i].is_some()).collect();
    let known_angles: Vec<usize> = (0..3).filter(|i| angles[*i].is_some()).collect();
    let side = |i: usize| sides[i].unwrap_or(f64::NAN);
    let given = |i: usize| angles[i].unwrap_or(f64::NAN);
    match (known_sides.as_slice(), known_angles.as_slice()) {
        ([_, _, _], []) => three_sides([side(0), side(1), side(2)]),
        ([i, j], [k]) if i != k && j != k => Ok(two_sides_between(*i, *j, *k, side(*i), side(*j), given(*k))),
        ([i, j], [k]) => {
            let (x, y) = if i == k { (*i, *j) } else { (*j, *i) };
            two_sides_opposite(x, y, side(x), side(y), given(x), style)
        }
        ([s], [i, j]) => one_side(*s, side(*s), *i, *j, given(*i), given(*j), style),
        _ => Err("Enter exactly three parts, and at least one of them a side, such as a=5, b=7, C=60°.".into()),
    }
}

/// Kahan, "Miscalculating Area and Angles of a Needle-like Triangle": stays right for
/// very flat triangles, where the law of cosines loses its digits.
fn three_sides(s: [f64; 3]) -> Result<Solved, String> {
    let mut order = [0, 1, 2];
    order.sort_by(|i, j| s[*j].total_cmp(&s[*i]));
    let [l, m, n] = order;
    let (x, y, z) = (s[l], s[m], s[n]);
    let gap = z - (x - y);
    // 0.1 + 0.2 is a rounding error above 0.3
    let rounding = 4.0 * f64::EPSILON * x;
    if gap > rounding && gap <= FLAT * x {
        return Err("These sides only just close: the triangle is so flat that its angles cannot be calculated. Check the sides, or give an angle.".into());
    }
    if gap <= rounding {
        return Err(format!(
            "These sides do not close: {} + {} = {} + {} = {} is not more than {} = {}. The two shorter sides together must be longer than the longest.",
            SIDES[m.min(n)], SIDES[m.max(n)], full(s[m.min(n)]), full(s[m.max(n)]), full(y + z), SIDES[l], full(x)
        ));
    }
    let area = 0.25 * ((x + (y + z)) * gap * (z + (x - y)) * (x + (y - z))).sqrt();
    // Angle opposite the third argument, with p >= q.
    let opposite = |p: f64, q: f64, r: f64| {
        let (p, q) = if p >= q { (p, q) } else { (q, p) };
        let mu = if q >= r { r - (p - q) } else { q - (p - r) };
        2.0 * ((((p - q) + r) * mu) / ((p + (q + r)) * ((p - r) + q))).sqrt().atan().to_degrees()
    };
    let angles = [opposite(s[1], s[2], s[0]), opposite(s[0], s[2], s[1]), opposite(s[0], s[1], s[2])];
    let notes = if gap < 1e-6 * x { vec!["The sides only just close, so a small rounding of a side changes the angles and the area a lot, and the last decimals shown may be wrong.".into()] } else { vec![] };
    Ok(Solved { case: Case::Sss, triangles: vec![Triangle { sides: s, angles, area }], notes })
}

fn two_sides_between(i: usize, j: usize, k: usize, p: f64, q: f64, between: f64) -> Solved {
    let (sin, cos) = sin_cos(between);
    let half = sin_cos(between / 2.0).0;
    let r = ((p - q) * (p - q) + 4.0 * p * q * half * half).sqrt();
    // q − p cos, without losing the digits when p and q are nearly equal
    let rest = |p: f64, q: f64| if cos > 0.5 { (q - p) + 2.0 * p * half * half } else { q - p * cos };
    let (mut sides, mut angles) = ([0.0; 3], [0.0; 3]);
    (sides[i], sides[j], sides[k]) = (p, q, r);
    (angles[i], angles[j], angles[k]) = (angle(p * sin, rest(p, q)), angle(q * sin, rest(q, p)), between);
    let area = 0.5 * p * q * sin;
    Solved { case: Case::Sas { i, j, k }, triangles: vec![Triangle { sides, angles, area }], notes: vec![] }
}

/// Side x and its opposite angle, and another side y: none, one or two triangles.
fn two_sides_opposite(i: usize, j: usize, x: f64, y: f64, given: f64, style: Style) -> Result<Solved, String> {
    let k = 3 - i - j;
    let (sin, cos) = sin_cos(given);
    let h = y * sin;
    let (si, sj, ai, aj) = (SIDES[i], SIDES[j], ANGLES[i], ANGLES[j]);
    let shown = wide_angle(given, style);
    if given >= 90.0 && x <= y * (1.0 + TINY) {
        return Err(format!(
            "No triangle: {ai} = {shown} is 90° or more, so {si} must be the longest side, but {si} = {} is not longer than {sj} = {}.",
            full(x), full(y)
        ));
    }
    let off = (x - h) / h;
    if given < 90.0 && off < -TINY {
        let near = if off > -1e-3 { format!(" The difference is small: if the numbers are rounded, it may be a right triangle with {aj} = 90°. Enter that angle and leave out {si}.") } else { String::new() };
        return Err(format!(
            "No triangle: {si} = {} is too short. With {ai} = {shown} and {sj} = {} it must be at least {sj} × sin {ai} = {}.{near}",
            full(x), full(y), full(h)
        ));
    }
    let touching = given < 90.0 && off <= TINY;
    let s = if touching { 0.0 } else { ((x - h) * (x + h)).sqrt() };
    // The third side is y cos ± s. Their product is y² − x², which avoids a difference
    // of nearly equal numbers.
    let product = (y - x) * (y + x);
    let long = if cos >= 0.0 { y * cos + s } else { -product / (s - y * cos) };
    let two = given < 90.0 && !touching && x < y * (1.0 - TINY);
    let mut found = vec![(long, s)];
    if two {
        found.push((product / long, -s));
    }
    let triangles = found
        .into_iter()
        .map(|(z, s)| {
            let (mut sides, mut angles) = ([0.0; 3], [0.0; 3]);
            (sides[i], sides[j], sides[k]) = (x, y, z);
            (angles[i], angles[j], angles[k]) = (given, if touching { 90.0 } else { angle(h, s) }, angle(z * sin, h * sin - s * cos));
            let area = 0.5 * y * z * sin;
            Triangle { sides, angles, area }
        })
        .collect();
    let notes = if two && off < 1e-3 {
        vec![format!("{si} is almost equal to the height {sj} × sin {ai} = {}. If the numbers are rounded, the real triangle may be the right triangle with {aj} = 90°, which lies between these two.", full(h))]
    } else {
        vec![]
    };
    Ok(Solved { case: Case::Ssa { i, j, k }, triangles, notes })
}

fn one_side(s: usize, length: f64, i: usize, j: usize, p: f64, q: f64, style: Style) -> Result<Solved, String> {
    let k = 3 - i - j;
    let rest = 180.0 - p - q;
    if rest < MIN_ANGLE * (1.0 - 1e-6) {
        let sum = format!("{} + {} = {} + {} = {}", ANGLES[i], ANGLES[j], wide_angle(p, style), wide_angle(q, style), wide_angle(p + q, style));
        return Err(format!("{sum} leaves nothing for {}: two angles of a triangle together must be less than {}, by at least {MIN_ANGLE}°.", ANGLES[k], if style.radians { "π (180°)" } else { "180°" }));
    }
    let mut angles = [0.0; 3];
    (angles[i], angles[j], angles[k]) = (p, q, rest);
    let base = sin_cos(angles[s]).0;
    let sides: [f64; 3] = std::array::from_fn(|n| if n == s { length } else { length * sin_cos(angles[n]).0 / base });
    let (m, n) = ((s + 1) % 3, (s + 2) % 3);
    let area = 0.5 * sides[s] * sides[m] * sin_cos(angles[n]).0;
    Ok(Solved { case: Case::OneSide { s, k }, triangles: vec![Triangle { sides, angles, area }], notes: vec![] })
}

/// For messages: as many digits as make sense, whatever was chosen.
pub fn full(v: f64) -> String {
    crate::show::number(v, 10)
}

pub fn wide_angle(v: f64, style: Style) -> String {
    if style.radians { format!("{} rad", full(v.to_radians())) } else { format!("{}°", full(v)) }
}

impl Triangle {
    pub fn perimeter(&self) -> f64 {
        self.sides.iter().sum()
    }

    /// Height on each side.
    pub fn heights(&self) -> [f64; 3] {
        self.sides.map(|s| 2.0 * self.area / s)
    }

    /// From each corner to the middle of the opposite side.
    pub fn medians(&self) -> [f64; 3] {
        std::array::from_fn(|i| {
            let (p, q) = (self.sides[(i + 1) % 3], self.sides[(i + 2) % 3]);
            let cos = sin_cos(self.angles[i] / 2.0).1;
            0.5 * ((p - q) * (p - q) + 4.0 * p * q * cos * cos).sqrt()
        })
    }

    pub fn inradius(&self) -> f64 {
        2.0 * self.area / self.perimeter()
    }

    pub fn circumradius(&self) -> f64 {
        let [a, b, c] = self.sides;
        a / self.area * b * c / 4.0
    }

    /// Nearly: different, but not in the digits that are shown.
    pub fn kind(&self, style: Style) -> String {
        let [a, b, c] = self.sides;
        let same = |p: f64, q: f64| (p - q).abs() <= 1e-9 * p.max(q);
        let alike = |p: f64, q: f64| style.number(p) == style.number(q);
        let pairs = [(a, b), (b, c), (a, c)];
        let sides = match (pairs.iter().filter(|(p, q)| same(*p, *q)).count(), pairs.iter().filter(|(p, q)| alike(*p, *q)).count()) {
            (3, _) => "equilateral",
            (1 | 2, _) => "isosceles",
            (_, 0) => "scalene",
            (_, 3) => "nearly equilateral",
            _ => "nearly isosceles",
        };
        let largest = self.angles.iter().fold(0.0f64, |m, v| m.max(*v));
        let corner = if (largest - 90.0).abs() <= 1e-7 {
            "right"
        } else if style.degrees(largest) == "90" {
            "nearly right"
        } else if largest > 90.0 {
            "obtuse"
        } else {
            "acute"
        };
        format!("{sides}, {corner}")
    }
}
