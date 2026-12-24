//! The cross-section: a second moment of area, or a shape with its sizes.
use crate::parse::{clean, key, length_unit, number, shorten, sig, Units, INCH, MAX_CHARS};
use std::f64::consts::PI;

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    /// Second moment of area about the bending axis in m⁴.
    pub inertia: f64,
    /// Overall depth in m; the bending axis is at half of it.
    pub depth: Option<f64>,
    /// Calculated from a shape.
    pub shape: bool,
    pub given: String,
}

const EXPECTED: &str = "Write the second moment of area, such as 8196 cm4, or a shape: rectangle 50 x 200 mm (width x depth), round 40 mm, tube 60 x 3 mm (outside diameter x wall) or box 100 x 200 x 5 mm (width x depth x wall)";

pub fn section(text: &str, units: Units, notes: &mut Vec<String>) -> Result<Section, String> {
    const NAME: &str = "section";
    let text = clean(text, NAME, MAX_CHARS)?;
    let start = text.find(|c: char| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | ',')).unwrap_or(text.len());
    let (word, rest) = text.split_at(start);
    let word = key(word.trim().trim_end_matches([':', '=']));
    let word = word.trim_end_matches(['=', 'ø', '⌀']);
    match word {
        "" | "i" | "ix" | "iy" | "ixx" | "iyy" | "rectangle" | "rectangular" | "rect" | "solidrectangle" | "flat" | "square" | "solidsquare" | "round" | "solidround" | "circle"
        | "circular" | "solidcircle" | "rod" | "roundbar" | "tube" | "pipe" | "roundtube" | "chs" | "box" | "rhs" | "shs" | "rectangulartube" | "squaretube" | "hollowrectangle" => {}
        "w" | "ub" | "uc" | "ipe" | "ipn" | "hea" | "heb" | "hem" | "he" | "hss" | "s" | "c" | "mc" | "upn" | "upe" | "pfc" | "wt" | "wide-flange" | "hp" => {
            return Err(format!("section: standard profiles such as \"{}\" are not built in. Look up the second moment of area (I) in the profile table and enter it, for example 8196 cm4 or 285 in4, with the profile's depth in depth.", shorten(&text)));
        }
        _ => return Err(format!("section \"{}\" cannot be read. {EXPECTED}.", shorten(&text))),
    }
    if rest.is_empty() {
        return Err(format!("section \"{}\" has no size. {EXPECTED}.", shorten(&text)));
    }
    let plain = matches!(word, "" | "i" | "ix" | "iy" | "ixx" | "iyy");
    if plain {
        let (n, unit, written) = number(rest, NAME, notes)?;
        let k = key(unit).replace("**", "");
        // "50 x 200 mm" without a word is a rectangle.
        if !(word.is_empty() && has_times(&k)) {
            return inertia(n, unit, &k, written, text.clone());
        }
    }
    let sizes = sizes(rest, notes)?;
    let shape = |inertia: f64, depth: f64, name: String| Section { inertia, depth: Some(depth), shape: true, given: name };
    let show = |v: f64| if units == Units::Metric { format!("{} mm", sig(v * 1e3)) } else { format!("{} in", sig(v / INCH)) };
    let count = |n: usize, what: &str| {
        if sizes.len() == n { Ok(()) } else { Err(format!("section \"{}\" has {} sizes, but this shape needs {what}.", shorten(&text), sizes.len())) }
    };
    let flat = |w: f64, d: f64, notes: &mut Vec<String>| {
        if w > d {
            notes.push(format!("section: the first size is the width, so this section lies flat, {} deep. If it stands upright, swap the sizes.", show(d)));
        }
    };
    let out = match word {
        "square" | "solidsquare" => {
            count(1, "one, the side; for a hollow one, write box 50 x 50 x 3 mm")?;
            let a = sizes[0];
            shape(a.powi(4) / 12.0, a, format!("solid square, side {}", show(a)))
        }
        "round" | "solidround" | "circle" | "circular" | "solidcircle" | "rod" | "roundbar" => {
            count(1, "one, the diameter; for a hollow one, write tube 60 x 3 mm")?;
            let d = sizes[0];
            shape(PI * d.powi(4) / 64.0, d, format!("solid round bar, diameter {}", show(d)))
        }
        "tube" | "pipe" | "roundtube" | "chs" => {
            count(2, "two, the outside diameter and the wall thickness; for a rectangular tube, write box 100 x 200 x 5 mm")?;
            let (d, t) = (sizes[0], sizes[1]);
            if t > d / 2.0 {
                return Err(format!("section: a wall of {} is not possible in a tube of {}. The second size is the wall thickness, not the inside diameter.", show(t), show(d)));
            }
            shape(PI * (d.powi(4) - (d - 2.0 * t).powi(4)) / 64.0, d, format!("round tube, outside diameter {}, wall {}", show(d), show(t)))
        }
        "box" | "rhs" | "shs" | "rectangulartube" | "squaretube" | "hollowrectangle" => {
            count(3, "three: width, depth and wall thickness, as in box 100 x 200 x 5 mm")?;
            let (w, d, t) = (sizes[0], sizes[1], sizes[2]);
            if t > w.min(d) / 2.0 {
                return Err(format!("section: a wall of {} is not possible in a box of {} x {}. Write width x depth x wall thickness.", show(t), show(w), show(d)));
            }
            flat(w, d, notes);
            shape((w * d.powi(3) - (w - 2.0 * t) * (d - 2.0 * t).powi(3)) / 12.0, d, format!("box, width {}, depth {}, wall {}, sharp corners", show(w), show(d), show(t)))
        }
        _ => {
            count(2, "two, width and depth; for a hollow one, write box 100 x 200 x 5 mm")?;
            let (w, d) = (sizes[0], sizes[1]);
            flat(w, d, notes);
            let nominal = |v: f64| [2.0, 3.0, 4.0, 6.0, 8.0, 10.0, 12.0].iter().any(|n| (v / INCH - n).abs() < 1e-9);
            if nominal(w) && nominal(d) && rest.contains(['i', '"', '”']) {
                notes.push(format!("section: {} x {} was used as the real size. Lumber sold under such a name is smaller: a dry 2x10 is 1.5 x 9.25 in, a 2x4 is 1.5 x 3.5 in.", show(w), show(d)));
            }
            shape(w * d.powi(3) / 12.0, d, format!("solid rectangle, width {}, depth {}", show(w), show(d)))
        }
    };
    Ok(out)
}

fn has_times(s: &str) -> bool {
    s.contains(['x', '×', '*']) || s.contains("by")
}

fn inertia(n: f64, unit: &str, k: &str, written: &str, given: String) -> Result<Section, String> {
    let size = match k.strip_suffix('4').and_then(length_unit) {
        Some(u) => u.1.powi(4),
        None if k.is_empty() => {
            return Err(format!("section: {written} has no unit. Write for example {written} cm4, {written} mm4 or {written} in4. The same number in mm4 is 10000 times smaller than in cm4."));
        }
        None => {
            let base = k.trim_end_matches(['2', '3']);
            let kind = match (length_unit(base), k.chars().last()) {
                (Some(_), Some('3')) => " is a section modulus, not the second moment of area",
                (Some(_), Some('2')) => " is an area, not the second moment of area",
                (Some(_), _) => " is one length; say which shape it is",
                _ => " is not a known unit of the second moment of area",
            };
            return Err(format!("section: \"{}\"{kind}. {EXPECTED}.", shorten(unit)));
        }
    };
    let value = n * size;
    if !(1e-20..=1e6).contains(&value) {
        return Err("section: the second moment of area must be more than 0 and at most 1000000 m4.".into());
    }
    Ok(Section { inertia: value, depth: None, shape: false, given })
}

/// Sizes in m, separated by x or by.
fn sizes(text: &str, notes: &mut Vec<String>) -> Result<Vec<f64>, String> {
    let text = text.to_lowercase().replace("by", "x");
    let mut read = Vec::new();
    for part in text.split(['x', '×', '*']) {
        let (n, unit, _) = number(part, "section", notes)?;
        let unit = match key(unit).as_str() {
            "" => None,
            k => Some(length_unit(k).ok_or_else(|| format!("section: \"{}\" is not a known unit of length. {EXPECTED}.", shorten(unit)))?),
        };
        read.push((n, unit));
        if read.len() > 3 {
            break;
        }
    }
    let mut units = read.iter().filter_map(|r| r.1);
    let Some(first) = units.next() else {
        return Err(format!("section \"{}\" has no unit. Add one, for example mm or in.", shorten(&text)));
    };
    if units.any(|u| u != first) && read.iter().any(|r| r.1.is_none()) {
        return Err(format!("section \"{}\" has different units, and one size without a unit. Give every size its unit.", shorten(&text)));
    }
    let sizes: Vec<f64> = read.iter().map(|(n, u)| n * u.unwrap_or(first).1).collect();
    if sizes.iter().any(|v| !(1e-5..=100.0).contains(v)) {
        return Err("section: every size must be between 0.01 mm and 100 m.".into());
    }
    Ok(sizes)
}
