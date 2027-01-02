//! Numbers as text: only digits that are sure, and without the noise of the computer.
use gizza_ai_number_text::plain;

/// Digits of a result that is known exactly enough.
pub const DIGITS: usize = 12;

fn write(v: f64, digits: usize) -> String {
    if v == 0.0 {
        return "0".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "infinity".into() } else { "-infinity".into() };
    }
    if (1e-5..1e15).contains(&v.abs()) {
        return plain(v, digits);
    }
    let t = format!("{:.*e}", digits.saturating_sub(1), v);
    let (m, e) = t.split_once('e').unwrap_or((&t, "0"));
    let m = if m.contains('.') { m.trim_end_matches('0').trim_end_matches('.') } else { m };
    format!("{m}e{e}")
}

pub fn number(v: f64) -> String {
    write(v, DIGITS)
}

/// One digit, rounded up.
pub fn error(e: f64) -> String {
    if e <= 0.0 {
        return "0".into();
    }
    let p = 10f64.powf(e.log10().floor());
    write(((e / p) - 1e-9).ceil().max(1.0) * p, 1)
}

/// A value with an error: as many digits as are sure, and the error if that is fewer than usual.
pub fn value(v: f64, err: f64) -> String {
    if v.is_infinite() {
        return write(v, 1);
    }
    if v.abs() <= err {
        // Zero, if nothing but rounding is left
        return "0".into();
    }
    let sure = if err > 0.0 { (v.abs() / err).log10() } else { 99.0 };
    if sure >= DIGITS as f64 - 0.5 {
        return number(v);
    }
    format!("{} ± {}", write(v, (sure.floor() + 2.0).clamp(1.0, DIGITS as f64) as usize), error(err))
}

/// For the axis of a picture, where the ticks are about `step` apart.
pub fn short(v: f64, step: f64) -> String {
    let digits = (v.abs() / step).log10().max(0.0) as usize + 3;
    write(v, digits.min(DIGITS))
}
