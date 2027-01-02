//! The calculation in words, with the numbers in it.
use crate::show::Style;
use crate::solve::{sin_cos, Case, Triangle, ANGLES, SIDES};

/// For one of the triangles; `two` if there is another one.
pub fn steps(case: Case, t: &Triangle, two: bool, style: Style) -> Vec<String> {
    match case {
        Case::Sss => vec![cosine_angle(0, t, style), cosine_angle(1, t, style), third(2, t, style), heron(t, style)],
        Case::Sas { i, j, k } => vec![cosine_side(i, j, k, t, style), cosine_angle(i, t, style), third(j, t, style), area(k, t, style)],
        Case::Ssa { i, j, k } => vec![sine_angle(i, j, t, two, style), third(k, t, style), sine_side(k, i, t, style), area(i, t, style)],
        Case::OneSide { s, k } => {
            let (m, n) = others(s);
            vec![third(k, t, style), sine_side(m, s, t, style), sine_side(n, s, t, style), area(n, t, style)]
        }
    }
}

fn others(k: usize) -> (usize, usize) {
    (usize::from(k == 0), if k == 2 { 1 } else { 2 })
}

fn cosine_angle(i: usize, t: &Triangle, style: Style) -> String {
    let (j, k) = others(i);
    let (a, b, c, at) = (SIDES[i], SIDES[j], SIDES[k], ANGLES[i]);
    let [x, y, z] = [i, j, k].map(|n| style.number(t.sides[n]));
    format!(
        "Law of cosines: cos {at} = ({b}² + {c}² − {a}²) ÷ (2{b}{c}) = ({y}² + {z}² − {x}²) ÷ (2 × {y} × {z}) = {}, so {at} = {}",
        style.number(sin_cos(t.angles[i]).1), style.angle(t.angles[i])
    )
}

fn cosine_side(i: usize, j: usize, k: usize, t: &Triangle, style: Style) -> String {
    let (a, b, c, at) = (SIDES[i], SIDES[j], SIDES[k], ANGLES[k]);
    let [x, y, z] = [i, j, k].map(|n| style.number(t.sides[n]));
    format!("Law of cosines: {c} = √({a}² + {b}² − 2{a}{b} cos {at}) = √({x}² + {y}² − 2 × {x} × {y} × cos {}) = {z}", style.angle(t.angles[k]))
}

fn third(k: usize, t: &Triangle, style: Style) -> String {
    let (i, j) = others(k);
    let (turn, at) = (style.half_turn(), |n: usize| style.angle(t.angles[n]));
    format!("{} = {turn} − {} − {} = {turn} − {} − {} = {}", ANGLES[k], ANGLES[i], ANGLES[j], at(i), at(j), at(k))
}

/// Side n from side s and the two angles opposite them.
fn sine_side(n: usize, s: usize, t: &Triangle, style: Style) -> String {
    format!(
        "Law of sines: {0} = {1} × sin {2} ÷ sin {3} = {4} × sin {5} ÷ sin {6} = {7}",
        SIDES[n], SIDES[s], ANGLES[n], ANGLES[s], style.number(t.sides[s]), style.angle(t.angles[n]), style.angle(t.angles[s]), style.number(t.sides[n])
    )
}

/// Angle j from sides i and j and angle i, and why there is another one or not.
fn sine_angle(i: usize, j: usize, t: &Triangle, two: bool, style: Style) -> String {
    let (a, b, at, bt) = (SIDES[i], SIDES[j], ANGLES[i], ANGLES[j]);
    let [x, y] = [i, j].map(|n| style.number(t.sides[n]));
    let (given, found) = (style.angle(t.angles[i]), t.angles[j]);
    let (acute, other) = (style.angle(found.min(180.0 - found)), style.angle(found.max(180.0 - found)));
    let start = format!("Law of sines: sin {bt} = {b} × sin {at} ÷ {a} = {y} × sin {given} ÷ {x} = {}", style.number(sin_cos(found).0));
    if two {
        let height = style.number(t.sides[j] * sin_cos(t.angles[i]).0);
        format!("{start}. {a} is longer than the height {b} × sin {at} = {height} and shorter than {b}, so {bt} can be {acute} or {} − {acute} = {other}; here it is {}", style.half_turn(), style.angle(found))
    } else if found == 90.0 {
        format!("{start}, so {bt} = {acute}, the only angle that fits")
    } else {
        format!("{start}, so {bt} = {acute}. The other angle with this sine, {other}, does not fit, because {a} is not shorter than {b}")
    }
}

/// From the angle k and the two sides next to it.
fn area(k: usize, t: &Triangle, style: Style) -> String {
    let (i, j) = others(k);
    format!("Area = ½ × {} × {} × sin {} = ½ × {} × {} × sin {} = {}", SIDES[i], SIDES[j], ANGLES[k], style.number(t.sides[i]), style.number(t.sides[j]), style.angle(t.angles[k]), style.area(t.area))
}

fn heron(t: &Triangle, style: Style) -> String {
    let half = t.perimeter() / 2.0;
    let [s, a, b, c] = [half, half - t.sides[0], half - t.sides[1], half - t.sides[2]].map(|v| style.number(v));
    format!("Heron's formula with s = (a + b + c) ÷ 2 = {s}: area = √(s(s − a)(s − b)(s − c)) = √({s} × {a} × {b} × {c}) = {}", style.area(t.area))
}
