//! Rotation matrices in 2D and 3D from an angle, an axis and an angle, or Euler angles.
//! Right-handed, for column vectors, counterclockwise for positive angles.
mod angle;
mod format;
mod parse;
mod surd;
#[cfg(test)]
mod tests;

pub use angle::{MAX_DEGREES, MAX_RADIANS};
pub use format::report;
pub use parse::{MAX_CHARS, MAX_NUMBER_CHARS};

use angle::{Angle, Unit};
use format::{round, significant, vector};
use num_traits::{Signed, Zero};
use parse::{clean, short, Number};
use surd::{Surd, Q};

/// Proper Euler angles and Tait-Bryan angles.
pub const SEQUENCES: [&str; 12] = ["ZYX", "XYZ", "XZY", "YXZ", "YZX", "ZXY", "ZXZ", "ZYZ", "XYX", "XZX", "YXY", "YZY"];
pub const FRAMES: [&str; 2] = ["intrinsic", "extrinsic"];
pub const UNITS: [&str; 2] = ["degrees", "radians"];
pub const CONVENTIONS: [&str; 2] = ["active", "passive"];
pub const MIN_DECIMALS: u32 = 2;
pub const MAX_DECIMALS: u32 = 12;
pub const DEFAULT_DECIMALS: u32 = 10;
/// Largest size of a coordinate of the point.
pub const MAX_COORDINATE: f64 = 1e12;
/// Calculation errors are smaller than this.
const NOISE: f64 = 1e-14;

/// All fields as text; empty means not given.
#[derive(Default, Clone, Copy)]
pub struct Input<'a> {
    pub angle: &'a str,
    pub axis: &'a str,
    pub sequence: &'a str,
    pub frame: &'a str,
    pub point: &'a str,
    pub unit: &'a str,
    pub convention: &'a str,
    pub decimals: Option<f64>,
}

#[derive(Debug)]
pub struct Rotation {
    pub read_as: String,
    /// The same Euler rotation in the other frame.
    pub same_as: Option<String>,
    pub formula: String,
    pub convention: String,
    pub passive: bool,
    pub euler: bool,
    pub matrix: Vec<Vec<f64>>,
    pub matrix_exact: Option<Vec<Vec<String>>>,
    pub inverse: Vec<Vec<f64>>,
    /// x, y, z, w; w is the real part.
    pub quaternion: [f64; 4],
    /// None if nothing turns.
    pub axis: Option<[f64; 3]>,
    pub angle_degrees: f64,
    pub angle_radians: f64,
    pub point: Option<Vec<f64>>,
    pub rotated_point: Option<Vec<f64>>,
    pub notes: Vec<String>,
}

type M<T> = [[T; 3]; 3];

fn choice<'a>(name: &str, text: &str, options: &[&'a str]) -> Result<&'a str, String> {
    let t = text.trim().to_lowercase();
    if t.is_empty() {
        return Ok(options[0]);
    }
    let found = options.iter().find(|o| **o == t || (name == "unit" && o.get(..3) == Some(t.as_str())));
    found.copied().ok_or_else(|| format!("\"{name}\" must be {}, not \"{}\".", options.join(" or "), short(text)))
}

/// Axis numbers 0 to 2 of a sequence such as "ZYX".
fn sequence(text: &str, frame_given: bool) -> Result<[usize; 3], String> {
    let letters: Vec<char> = text.chars().filter(|c| !matches!(c, '-' | ' ')).collect();
    let axes: Vec<usize> = letters.iter().filter_map(|c| "XYZ".find(c.to_ascii_uppercase())).collect();
    let valid = letters.len() == 3 && axes.len() == 3 && axes[0] != axes[1] && axes[1] != axes[2];
    if !valid {
        return Err(format!("\"sequence\" must be one of {}, not \"{}\". Neighbouring letters must differ.", SEQUENCES.join(", "), short(text)));
    }
    if !frame_given && letters.iter().any(char::is_ascii_lowercase) {
        return Err(format!("\"sequence\": \"{}\" in lower case means extrinsic (fixed axes) in SciPy, but not in other programs. Set \"frame\" to extrinsic or intrinsic.", short(text)));
    }
    Ok([axes[0], axes[1], axes[2]])
}

/// The unit vector, its exact form, and how to name it.
struct Axis {
    unit: [f64; 3],
    exact: Option<[Surd; 3]>,
    name: String,
}

fn axis(text: &str, notes: &mut Vec<String>) -> Result<Axis, String> {
    let lower = parse::unbracket(text).to_lowercase();
    let letter = lower.strip_suffix("axis").unwrap_or(&lower).trim_end_matches(['-', ' ']);
    let (sign, letter) = match letter.strip_prefix('-') {
        Some(l) => (-1, l.trim()),
        None => (1, letter.strip_prefix('+').unwrap_or(letter).trim()),
    };
    if let Some(i) = ["x", "y", "z"].iter().position(|l| *l == letter) {
        let part = |j: usize| if i == j { sign } else { 0 };
        let unit = [0, 1, 2].map(|j| part(j) as f64);
        let exact = [0, 1, 2].map(|j| Surd::rational(Q::from_integer(part(j))));
        return Ok(Axis { unit, exact: Some(exact), name: format!("the {}{letter}-axis", if sign < 0 { "-" } else { "" }) });
    }
    if lower.chars().any(|c| matches!(c, 'x' | 'y' | 'z')) {
        return Err(format!("\"axis\": \"{}\" is not an axis. Enter x, y, z, or three numbers such as (1, 1, 0). To turn about several axes one after the other, leave the axis empty, enter three angles and choose a sequence.", short(text)));
    }
    let v = coordinates("axis", text, 3, notes)?;
    let values: Vec<f64> = v.iter().map(Number::value).collect();
    let length = values.iter().map(|x| x * x).sum::<f64>().sqrt();
    if length == 0.0 {
        return Err("\"axis\": (0, 0, 0) has no direction, so it cannot be an axis. Enter x, y, z or a vector that is not zero.".into());
    }
    let unit = [0, 1, 2].map(|i| values[i] / length);
    let name = format!("the axis ({})", v.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(", "));
    if (length - 1.0).abs() > 1e-9 {
        notes.push(format!("The axis has the length {}, not 1, so it was scaled to the unit vector {}.", significant(length, 10), vector(&unit.map(|x| round(x, 10)))));
    }
    Ok(Axis { unit, exact: exact_axis(&v), name })
}

/// Components u = v/√(v·v), if the numbers stay small.
fn exact_axis(v: &[Number]) -> Option<[Surd; 3]> {
    const MAX_PART: i128 = 1000;
    const MAX_SQUARE: i128 = 1_000_000_000;
    if v.iter().any(|n| (n.pi != 0 && !n.factor.is_zero()) || n.factor.numer().abs() > MAX_PART || *n.factor.denom() > MAX_PART || n.root > MAX_PART) {
        return None;
    }
    let square: Q = v.iter().map(|n| n.factor * n.factor * n.root).sum();
    let (n, d) = (*square.numer(), *square.denom());
    if n * d > MAX_SQUARE {
        return None;
    }
    // 1/√(n/d) = √(nd)/n
    let scale = Surd::root(Q::new(1, n), n * d);
    let u: Vec<Surd> = v.iter().map(|c| Surd::root(c.factor, c.root).mul(&scale)).collect();
    u.try_into().ok()
}

fn coordinates(name: &str, text: &str, count: usize, notes: &mut Vec<String>) -> Result<Vec<Number>, String> {
    let list = parse::split(text);
    let example = if count == 2 { "(1, 0)" } else { "(1, 0, 0)" };
    if list.items.len() != count {
        let mut message = format!("\"{name}\" needs {count} numbers, such as {example}, but \"{}\" has {}.", short(text), list.items.len());
        if name == "point" && count == 2 && list.items.len() == 3 {
            message += " For a 3D rotation, also enter an axis, such as z.";
        } else if name == "point" && count == 3 && list.items.len() == 2 {
            message += " For a point in the xy-plane, add 0 as the z value. For a 2D rotation, leave the axis empty.";
        } else if text.contains(',') && !text.contains(';') {
            message += " If the numbers have decimal commas, separate them with semicolons, such as (1,5; 2,5";
            message += if count == 2 { ")." } else { "; 0)." };
        }
        return Err(message);
    }
    let numbers = list.items.iter().map(|t| parse::number(name, t, notes)).collect::<Result<Vec<_>, _>>()?;
    let read = || format!("({})", numbers.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(", "));
    let one_number = count == 2 && list.tight && list.items[1].len() == 3 && list.items[1].bytes().all(|b| b.is_ascii_digit());
    let mixed_number = count == 2 && !text.contains([',', ';']) && list.items[1].contains('/') && !list.items[0].contains('/');
    if list.mixed || one_number || mixed_number {
        notes.push(format!("\"{}\" was read as the {name} {}. A comma or space always separates values here.", short(text), read()));
    }
    Ok(numbers)
}

fn multiply<T: Clone>(a: &M<T>, b: &M<T>, add: fn(&T, &T) -> T, mul: fn(&T, &T) -> T) -> M<T> {
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| add(&add(&mul(&a[i][0], &b[0][j]), &mul(&a[i][1], &b[1][j])), &mul(&a[i][2], &b[2][j]))))
}

fn transpose<T: Clone>(m: &M<T>) -> M<T> {
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| m[j][i].clone()))
}

/// Rodrigues' formula: cos·I + (1 - cos)·u uᵀ + sin·[u]ₓ.
fn rodrigues(u: &[f64; 3], (s, c): (f64, f64)) -> M<f64> {
    let cross = [[0.0, -u[2], u[1]], [u[2], 0.0, -u[0]], [-u[1], u[0], 0.0]];
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| if i == j { c } else { 0.0 } + (1.0 - c) * u[i] * u[j] + s * cross[i][j]))
}

fn rodrigues_exact(u: &[Surd; 3], k: i128) -> M<Surd> {
    let (s, c) = Surd::sin_cos_15(k);
    let zero = Surd::default;
    let rest = Surd::rational(Q::from_integer(1)).add(&c.neg());
    let cross = [[zero(), u[2].neg(), u[1].clone()], [u[2].clone(), zero(), u[0].neg()], [u[1].neg(), u[0].clone(), zero()]];
    [0, 1, 2].map(|i| {
        [0, 1, 2].map(|j| {
            let diagonal = if i == j { c.clone() } else { zero() };
            diagonal.add(&rest.mul(&u[i].mul(&u[j]))).add(&s.mul(&cross[i][j]))
        })
    })
}

/// Hamilton product; x, y, z, w.
fn quaternion_product(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let ([ax, ay, az, aw], [bx, by, bz, bw]) = (a, b);
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

struct Turn {
    matrix: M<f64>,
    exact: Option<M<Surd>>,
    quaternion: [f64; 4],
}

fn turn(u: &[f64; 3], exact: Option<&[Surd; 3]>, a: &Angle) -> Turn {
    let (s, c) = a.half_sin_cos();
    Turn {
        matrix: rodrigues(u, a.sin_cos()),
        exact: exact.zip(a.fifteens()).map(|(u, k)| rodrigues_exact(u, k)),
        quaternion: [u[0] * s, u[1] * s, u[2] * s, c],
    }
}

fn direction(a: &Angle) -> &'static str {
    if a.radians < 0.0 { " (clockwise)" } else if a.radians > 0.0 { " (counterclockwise)" } else { "" }
}

pub fn calculate(input: &Input) -> Result<Rotation, String> {
    let mut notes = vec![];
    let decimals = input.decimals.unwrap_or(f64::from(DEFAULT_DECIMALS));
    if decimals.fract() != 0.0 || !(f64::from(MIN_DECIMALS)..=f64::from(MAX_DECIMALS)).contains(&decimals) {
        return Err(format!("\"decimals\" must be a whole number from {MIN_DECIMALS} to {MAX_DECIMALS}."));
    }
    let decimals = decimals as usize;
    let unit = if choice("unit", input.unit, &UNITS)? == "radians" { Unit::Radians } else { Unit::Degrees };
    let intrinsic = choice("frame", input.frame, &FRAMES)? == "intrinsic";
    let passive = choice("convention", input.convention, &CONVENTIONS)? == "passive";
    let (angle_text, axis_text) = (clean("angle", input.angle)?, clean("axis", input.axis)?);
    let (point_text, sequence_text) = (clean("point", input.point)?, clean("sequence", input.sequence)?);
    if angle_text.is_empty() {
        return Err("Enter \"angle\": one angle such as 90, or three Euler angles such as \"10, 20, 30\".".into());
    }
    let angles = angle::angles(&angle_text, unit, &mut notes)?;

    let two_d = angles.len() == 1 && axis_text.is_empty();
    let (rotation, read_as, same_as, formula);
    if let [a, b, c] = angles.as_slice() {
        if !axis_text.is_empty() {
            return Err("\"angle\" has three angles, but \"axis\" is given too. For an axis, enter one angle. For Euler angles, leave the axis empty and choose a sequence.".into());
        }
        if sequence_text.is_empty() {
            return Err(format!("Three angles are Euler angles, and the result depends on the order of the axes. Set \"sequence\" to one of {}. For yaw, pitch, roll use ZYX.", SEQUENCES.join(", ")));
        }
        let axes = sequence(&sequence_text, !input.frame.trim().is_empty())?;
        let turns: Vec<Turn> = axes
            .iter()
            .zip([a, b, c])
            .map(|(i, a)| {
                let u = [0, 1, 2].map(|j| f64::from(u8::from(*i == j)));
                turn(&u, Some(&u.map(|x| Surd::rational(Q::from_integer(x as i128)))), a)
            })
            .collect();
        // Intrinsic: the first turn is the leftmost factor. Extrinsic: the rightmost.
        let order: [usize; 3] = if intrinsic { [0, 1, 2] } else { [2, 1, 0] };
        let [p, q, r] = order.map(|i| &turns[i]);
        let product = |a: &M<f64>, b: &M<f64>| multiply(a, b, |x, y| x + y, |x, y| x * y);
        let exact = p.exact.as_ref().zip(q.exact.as_ref()).zip(r.exact.as_ref()).map(|((p, q), r)| {
            let product = |a: &M<Surd>, b: &M<Surd>| multiply(a, b, Surd::add, Surd::mul);
            product(&product(p, q), r)
        });
        rotation = Turn {
            matrix: product(&product(&p.matrix, &q.matrix), &r.matrix),
            exact,
            quaternion: quaternion_product(quaternion_product(p.quaternion, q.quaternion), r.quaternion),
        };
        let name = |i: usize| ["x", "y", "z"][axes[i]];
        let upper = |o: [usize; 3]| o.map(|i| name(i).to_uppercase()).concat();
        let label = |i: usize| &angles[i].label;
        let (frame, other, word) = if intrinsic { ("intrinsic", "extrinsic", "new") } else { ("extrinsic", "intrinsic", "fixed") };
        read_as = format!("{frame} Euler angles {}: {} about {}, then {} about the {word} {}, then {} about the {word} {}", upper([0, 1, 2]), label(0), name(0), label(1), name(1), label(2), name(2));
        same_as = Some(format!("{other} {} with the angles {}, {}, {}", upper([2, 1, 0]), label(2), label(1), label(0)));
        formula = order.map(|i| format!("R{}({})", name(i), label(i))).join(" · ");
    } else {
        let a = &angles[0];
        if two_d {
            let z = [0, 0, 1].map(|x| Surd::rational(Q::from_integer(x)));
            rotation = turn(&[0.0, 0.0, 1.0], Some(&z), a);
            read_as = format!("2D rotation by {}{}, because no axis was given", a.label, direction(a));
            formula = "[cos θ, -sin θ; sin θ, cos θ]".to_string();
        } else {
            let u = axis(&axis_text, &mut notes)?;
            rotation = turn(&u.unit, u.exact.as_ref(), a);
            read_as = format!("3D rotation by {} about {}{}", a.label, u.name, match direction(a) {
                "" => String::new(),
                d => format!("{}, seen with the axis pointing at you)", d.trim_end_matches(')')),
            });
            formula = "cos θ · I + (1 - cos θ) · u uᵀ + sin θ · [u]ₓ, where u is the unit axis (Rodrigues)".to_string();
        }
        same_as = None;
    }

    let mut active = rotation.matrix;
    let mut exact = rotation.exact;
    let mut q = rotation.quaternion;
    if passive {
        active = transpose(&active);
        exact = exact.map(|e| transpose(&e));
        q = [-q[0], -q[1], -q[2], q[3]];
    }
    let m = active;
    let size = if two_d { 2 } else { 3 };
    let table = |m: &M<f64>| -> Vec<Vec<f64>> { m[..size].iter().map(|r| r[..size].iter().map(|x| round(*x, decimals)).collect()).collect() };
    let matrix = table(&m);
    let matrix_exact: Option<Vec<Vec<String>>> = exact.and_then(|e| e[..size].iter().map(|r| r[..size].iter().map(Surd::text).collect()).collect());
    if m.iter().flatten().any(|x| x.abs() > NOISE && round(*x, decimals) == 0.0) {
        notes.push(format!("At least one entry is not zero, but so small that it is shown as 0 with {decimals} decimals."));
    }

    // q and -q are the same rotation. Like SciPy's canonical form: w positive, or else the first other part.
    let [x, y, z, w] = q;
    if [w, x, y, z].into_iter().find(|v| v.abs() > NOISE).is_some_and(|v| v < 0.0) {
        q = q.map(|v| -v);
    }
    let quaternion = q.map(|x| round(x, decimals));
    let length = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt();
    let turned = length > NOISE;
    let radians = if turned { 2.0 * length.atan2(q[3]) } else { 0.0 };
    let main_axis = turned.then(|| [0, 1, 2].map(|i| round(q[i] / length, decimals)));

    let (mut point, mut rotated_point) = (None, None);
    if !point_text.is_empty() {
        let p = coordinates("point", &point_text, size, &mut notes)?;
        let p: Vec<f64> = p.iter().map(Number::value).collect();
        if p.iter().any(|x| x.abs() > MAX_COORDINATE) {
            return Err(format!("\"point\": coordinates can be at most {MAX_COORDINATE} in size."));
        }
        let norm = p.iter().map(|x| x * x).sum::<f64>().sqrt();
        // The power of ten of the point sets how many decimals are real.
        let exponent = if norm > 0.0 { norm.log10().floor() as i32 } else { 0 };
        let places = if exponent < 0 { decimals + exponent.unsigned_abs() as usize } else { decimals.min(14usize.saturating_sub(exponent as usize)) };
        rotated_point = Some(m[..size].iter().map(|r| round(r.iter().zip(&p).map(|(a, b)| a * b).sum(), places)).collect());
        point = Some(p);
    }

    Ok(Rotation {
        read_as,
        same_as,
        formula: if passive { format!("R = transpose of {formula}") } else { format!("R = {formula}") },
        convention: if passive {
            "passive (the axes turn and the point stays, so R is the transpose of the active matrix); right-handed axes, column vectors, new coordinates = R · p".into()
        } else {
            "active (the point turns and the axes stay); right-handed axes, column vectors, p' = R · p, positive angles are counterclockwise".into()
        },
        passive,
        euler: angles.len() == 3,
        inverse: table(&transpose(&m)),
        matrix,
        matrix_exact,
        quaternion,
        axis: main_axis,
        angle_degrees: round(radians.to_degrees(), decimals.min(10)),
        angle_radians: round(radians, decimals),
        point,
        rotated_point,
        notes,
    })
}
