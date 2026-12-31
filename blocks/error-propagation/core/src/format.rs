//! Numbers as text. Rounding is done on decimal digits, half away from zero.

/// 15 significant digits as a whole number, and the exponent of the last one.
fn digits(v: f64) -> (u128, i32) {
    let text = format!("{:.14e}", v.abs());
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let whole = mantissa.replace('.', "").parse().unwrap_or(0);
    (whole, exponent.parse().unwrap_or(0) - 14)
}

/// `v` as a multiple of 10^place.
fn round_at(v: f64, place: i32) -> u128 {
    let (d, last) = digits(v);
    match place - last {
        shift @ 1..=20 => (d + 5 * 10u128.pow(shift as u32 - 1)) / 10u128.pow(shift as u32),
        shift if shift > 20 => 0,
        shift => d.saturating_mul(10u128.saturating_pow(shift.unsigned_abs().min(20))),
    }
}

/// The place of the last digit if `v` is rounded to `n` significant digits.
fn place_of(v: f64, n: i32) -> i32 {
    let place = digits(v).1 + 15 - n;
    if round_at(v, place) >= 10u128.pow(n as u32) { place + 1 } else { place }
}

/// m × 10^place without an exponent.
fn plain(negative: bool, m: u128, place: i32) -> String {
    let sign = if negative && m > 0 { "-" } else { "" };
    if place >= 0 {
        let zeros = if m == 0 { 0 } else { place as usize };
        return format!("{sign}{m}{}", "0".repeat(zeros));
    }
    let decimals = place.unsigned_abs() as usize;
    let text = format!("{m:0>width$}", width = decimals + 1);
    let (whole, fraction) = text.split_at(text.len() - decimals);
    format!("{sign}{whole}.{fraction}")
}

/// Up to `n` significant digits, without zeros at the end.
pub fn show(v: f64, n: i32) -> String {
    if v == 0.0 || !v.is_finite() {
        return if v == 0.0 { "0".into() } else { v.to_string() };
    }
    let n = n.clamp(1, 15);
    let mut place = place_of(v, n);
    let mut m = round_at(v, place);
    while m % 10 == 0 {
        (m, place) = (m / 10, place + 1);
    }
    let exponent = place + m.to_string().len() as i32 - 1;
    if (-5..12).contains(&exponent) {
        plain(v < 0.0, m, place)
    } else {
        format!("{}e{exponent}", plain(v < 0.0, m, place - exponent))
    }
}

/// The same number without the noise behind digit `n`.
pub fn tidy(v: f64, n: i32) -> f64 {
    show(v, n).parse().unwrap_or(v)
}

pub struct Pair {
    pub value: String,
    pub uncertainty: String,
    /// 5.10 ± 0.22, or (5.10 ± 0.22) × 10^-7
    pub text: String,
    /// 5.10(22)
    pub concise: String,
}

/// The uncertainty with `n` significant digits, and the value to the same decimal place.
/// `u` must be above 0.
pub fn pair(v: f64, u: f64, n: i32) -> Pair {
    let place = place_of(u, n);
    let (mv, mu) = (round_at(v, place), round_at(u, place));
    let negative = v < 0.0;
    let top = place + mv.max(mu).to_string().len() as i32 - 1;
    let scaled = !(-4..6).contains(&top);
    let shift = if scaled { top } else { 0 };
    let (a, b) = (plain(negative, mv, place - shift), plain(false, mu, place - shift));
    let text = if scaled { format!("({a} ± {b}) × 10^{top}") } else { format!("{a} ± {b}") };
    let concise = if scaled || place > 0 { format!("{}({mu})e{top}", plain(negative, mv, place - top)) } else { format!("{a}({mu})") };
    let power = |s: String| if scaled { format!("{s}e{top}") } else { s };
    Pair { value: power(a), uncertainty: power(b), text, concise }
}

/// Both ends of a range, to two digits of its half width.
pub fn range(low: f64, high: f64) -> (String, String) {
    let half = (high - low) / 2.0;
    if half <= 0.0 {
        return (show(low, 6), show(high, 6));
    }
    let place = place_of(half, 2);
    let end = |v: f64| {
        let m = round_at(v, place);
        let top = place + m.to_string().len() as i32 - 1;
        if m == 0 || (-5..12).contains(&top) {
            plain(v < 0.0, m, place)
        } else {
            format!("{}e{top}", plain(v < 0.0, m, place - top))
        }
    };
    (end(low), end(high))
}
