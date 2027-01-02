//! From a capacitance to the codes that print it.
use crate::dec::{show, Dec};
use crate::tables::{E24, EIA};
use crate::{Codes, Near};

/// The codes that mean exactly this value. A missing code cannot express it.
pub fn codes(pf: Dec) -> Codes {
    let two = two_digits(pf);
    Codes {
        three_digit: three_digit(pf),
        decimal_r: decimal_r(pf),
        letter: letter(pf),
        eia_198: two.and_then(|(v, power)| {
            let l = EIA.iter().find(|(_, x)| *x == v)?.0;
            let digit = match power + 1 { -1 => 9, d @ 0..=8 => d, _ => return None };
            Some(format!("{l}{digit}"))
        }),
        plain: (pf.order() == 1 && pf.e >= 0).then(|| pf.plain()),
    }
}

/// Two digits × 10^power, if the value has no more.
pub fn two_digits(pf: Dec) -> Option<(u8, i32)> {
    let power = pf.order() - 1;
    let v = match pf.digits() { 1 => pf.m * 10, 2 => pf.m, _ => return None };
    Some((u8::try_from(v).ok()?, power))
}

fn three_digit(pf: Dec) -> Option<String> {
    let (v, power) = two_digits(pf)?;
    let digit = match power { 0..=7 => power, -1 => 9, -2 => 8, _ => return None };
    Some(format!("{v}{digit}"))
}

fn point(value: Dec, mark: &str, zero: bool) -> String {
    let plain = value.plain();
    let (whole, fraction) = plain.split_once('.').unwrap_or((&plain, ""));
    let fraction = if fraction.is_empty() && zero { "0" } else { fraction };
    format!("{}{mark}{fraction}", if whole == "0" { "" } else { whole })
}

fn decimal_r(pf: Dec) -> Option<String> {
    if pf.order() > 2 || pf.e < -3 || (pf.order() >= 1 && pf.e >= 0) {
        return None;
    }
    let code = point(pf, "R", true);
    // R5 could be the two-character code, so two digits: R50
    Some(if code.len() == 2 { format!("{code}0") } else { code })
}

fn letter(pf: Dec) -> Vec<String> {
    let mut out = Vec::new();
    for (power, mark) in [(0, "p"), (3, "n"), (6, "µ"), (9, "m")] {
        let value = pf.shift(-power);
        if value.e < -3 {
            continue;
        }
        // 4n7 and 100n, and for short forms also n47 and µ1
        if (0..3).contains(&value.order()) {
            out.insert(0, point(value, mark, value.order() == 0));
        } else if value.order() == -1 && value.digits() <= 2 && power < 9 {
            out.push(point(value, mark, false));
        }
    }
    out
}

/// The E24 values below and above, if this is not one itself.
pub fn nearest(pf: Dec) -> Vec<Near> {
    let power = pf.order() - 1;
    if two_digits(pf).is_some_and(|(v, _)| E24.contains(&v)) {
        return vec![];
    }
    let all = E24.iter().map(|v| Dec::new(u128::from(*v), power)).chain([Dec::new(100, power)]);
    let (mut below, mut above) = (None, None);
    for v in all {
        if v.less(pf) {
            below = Some(v);
        } else if above.is_none() {
            above = Some(v);
        }
    }
    [below, above].into_iter().flatten().map(|v| Near { capacitance: show(v), pf: v.f64(), code: three_digit(v) }).collect()
}
