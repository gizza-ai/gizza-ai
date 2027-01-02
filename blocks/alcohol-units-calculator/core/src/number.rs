//! Numbers in a drink. number-text reads them; this decides about a comma or a point that can
//! have two meanings. `3,330 ml` is also a line of a table: 3 drinks of 330 ml.
use gizza_ai_number_text::{plain, read, shorten};

pub const MAX_COUNT: u32 = 1000;
pub const MAX_ABV: f64 = 96.0;
/// Of one drink, in ml.
pub const MIN_ML: f64 = 1.0;
pub const MAX_ML: f64 = 100_000.0;
const MAX_LEN: usize = 15;

/// The value, and a note if the comma was read as a decimal mark.
fn value(raw: &str, unit: &str, max: f64, comma_is_clear: bool) -> Result<(f64, Option<String>), String> {
    if raw.chars().count() > MAX_LEN {
        return Err(format!("The number {} is longer than {MAX_LEN} characters. Round it.", shorten(raw, MAX_LEN)));
    }
    if raw.starts_with('0') && raw.len() > 1 && raw.bytes().nth(1).is_some_and(|b| b.is_ascii_digit()) {
        let rest = raw.trim_start_matches('0');
        return Err(format!("\"{raw} {unit}\" begins with a zero, so a decimal point may be missing. Write the number without that zero, or with a point, such as 0.5{}.", if rest.is_empty() { String::new() } else { format!(" or {rest}") }));
    }
    let cannot = || format!("\"{raw}\" cannot be read as one number. Write it with a decimal point and without separators, such as 1500 or 4.5.");
    let number = read(raw).map_err(|_| cannot())?;
    let found = number.to_f64()?;
    let other = number.alternative.as_deref().and_then(|a| a.parse::<f64>().ok());
    let Some((whole, decimals)) = raw.split_once(',').filter(|_| !raw.contains('.')) else {
        // 1.125 L is clear, because 1125 L is out of the question. 1.500 ml is not.
        return match other {
            Some(o) if o <= max => Err(format!("\"{raw} {unit}\" can mean {} or {} {unit}. Write one of these.", plain(found, 12), plain(o, 12))),
            _ => Ok((found, None)),
        };
    };
    if decimals.contains(',') {
        return Ok((found, None));
    }
    if whole.bytes().all(|b| b == b'0') {
        return if whole.len() == 1 { Ok((found, None)) } else { Err(cannot()) };
    }
    if other.is_some() || decimals.len() > 2 || !comma_is_clear {
        let small = decimals.trim_start_matches('0');
        let as_decimal = format!("{whole}.{decimals}").parse::<f64>().map_err(|_| cannot())?;
        let mut options = vec![format!("{} {unit}", plain(as_decimal, 12))];
        if other.is_some_and(|_| found <= max) {
            options.push(format!("{} {unit}", plain(found, 12)));
        }
        if !small.is_empty() && !matches!(unit, "%" | "proof" | "pint" | "pints") {
            options.push(format!("{whole} x {small} {unit}"));
        }
        return Err(format!("The comma in \"{raw} {unit}\" is not clear. Write {}{}.", options.join(" or "), if options.len() > 1 { ", whichever you mean" } else { "" }));
    }
    Ok((found, Some(format!("\"{raw}\" was read as {}, with a decimal comma.", plain(found, 12)))))
}

/// In ml. `columns`: other commas in the line separate values, so this one may do so too.
pub fn volume(raw: &str, unit: &str, factor: f64, columns: bool, notes: &mut Vec<String>) -> Result<f64, String> {
    // 1,5 L, 37,5 cl and 1,25 dl are decimals on labels. 2,50 cl and 3,33 cl could be a count and a size.
    let decimals = raw.split_once(',').map_or(0, |(_, d)| d.len());
    let clear = !columns && match unit {
        "L" | "dl" => true,
        "cl" | "ml" => decimals == 1,
        _ => false,
    };
    let (found, note) = value(raw, unit, MAX_ML / factor, clear)?;
    let ml = found * factor;
    if found == 0.0 {
        return Err("The size is zero. Write the size of the drink, such as 330 ml.".into());
    }
    // The tolerance is for noise: 0.1 cl is 1 ml.
    if !(MIN_ML - 1e-9..=MAX_ML + 1e-6).contains(&ml) {
        return Err(format!("{raw} {unit} is out of range. One drink can be {MIN_ML} ml to {} litres.", MAX_ML / 1000.0));
    }
    notes.extend(note);
    Ok(ml)
}

/// A strength, which was written in % or as US proof.
pub fn strength(raw: &str, proof: bool, notes: &mut Vec<String>) -> Result<f64, String> {
    let factor = if proof { 0.5 } else { 1.0 };
    let (found, note) = value(raw, if proof { "proof" } else { "%" }, MAX_ABV / factor, true)?;
    let abv = found * factor;
    if abv > MAX_ABV {
        return Err(format!("{}% ABV is too strong: the highest strength here is {MAX_ABV}%, that of rectified spirit. Check the strength{}.", plain(abv, 12), if proof { ": US proof is twice the % ABV" } else { "" }));
    }
    notes.extend(note);
    if abv > 0.0 && abv < 1.0 {
        let meant = if abv * 100.0 <= MAX_ABV { format!(" If you mean {0}%, write {0}%.", plain(abv * 100.0, 10)) } else { String::new() };
        notes.push(format!("{}% is less than 1%, as in alcohol-free and low-alcohol drinks.{meant}", plain(abv, 10)));
    }
    Ok(abv)
}

pub fn count(raw: &str) -> Result<u32, String> {
    match raw.parse::<u32>() {
        Ok(n @ 1..=MAX_COUNT) if raw.bytes().all(|b| b.is_ascii_digit()) => Ok(n),
        _ => Err(format!("\"{}\" is not a number of drinks. Write a whole number from 1 to {MAX_COUNT}, without separators, such as 3 x 330 ml.", shorten(raw, MAX_LEN))),
    }
}
