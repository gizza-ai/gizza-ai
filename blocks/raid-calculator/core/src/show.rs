//! Writes capacities in TB and TiB.
use gizza_ai_number_text::{fixed, group, plain};

const TB: f64 = 1e12;
const TIB: f64 = (1u64 << 40) as f64;

/// For the fields of the result: 10 digits.
pub fn tb(bytes: u128) -> f64 {
    digits(bytes as f64 / TB)
}

pub fn tib(bytes: u128) -> f64 {
    digits(bytes as f64 / TIB)
}

fn digits(value: f64) -> f64 {
    plain(value, 10).parse().unwrap_or(value)
}

/// Up to this many decimals, and 4 digits below 1.
fn number(value: f64, decimals: usize) -> String {
    if value != 0.0 && value < 1.0 {
        return plain(value, 4);
    }
    let text = fixed(value, decimals);
    group(text.trim_end_matches('0').trim_end_matches('.'))
}

/// `16 TB = 14.55 TiB`, below 1 TB with the GB as well: `0.48 TB (480 GB) = 0.4366 TiB (447.03 GiB)`.
pub fn capacity(bytes: u128) -> String {
    let b = bytes as f64;
    if bytes == 0 {
        return "0 TB".into();
    }
    if b / TB < 1.0 {
        return format!("{} TB ({} GB) = {} TiB ({} GiB)", number(b / TB, 3), number(b / 1e9, 3), number(b / TIB, 2), number(b / TIB * 1024.0, 2));
    }
    format!("{} TB = {} TiB", number(b / TB, 3), number(b / TIB, 2))
}

pub fn percent(part: u128, whole: u128) -> f64 {
    plain((part * 1000 * 2 + whole).div_euclid(whole * 2) as f64 / 10.0, 4).parse().unwrap_or(0.0)
}
