//! Reads the stake: an amount with or without a currency.
use crate::num::{int, number, R};
use crate::parse::{digits_only, Notes, MAX_STAKE, MAX_STAKE_CHARS};
use num_traits::Zero;

/// ISO 4217 list one, published 2026-09-17, without funds, metals, units of account and test codes.
pub const CURRENCIES: &str = "AED AFN ALL AMD AOA ARS AUD AWG AZN BAM BBD BDT BHD BIF BMD BND BOB BRL BSD BTN BWP BYN BZD CAD CDF CHF CLP CNY COP CRC CUP CVE CZK DJF DKK DOP DZD EGP ERN ETB EUR FJD FKP GBP GEL GHS GIP GMD GNF GTQ GYD HKD HNL HTG HUF IDR ILS INR IQD IRR ISK JMD JOD JPY KES KGS KHR KMF KPW KRW KWD KYD KZT LAK LBP LKR LRD LSL LYD MAD MDL MGA MKD MMK MNT MOP MRU MUR MVR MWK MXN MYR MZN NAD NGN NIO NOK NPR NZD OMR PAB PEN PGK PHP PKR PLN PYG QAR RON RSD RUB RWF SAR SBD SCR SDG SEK SGD SHP SLE SOS SRD SSP STN SVC SYP SZL THB TJS TMT TND TOP TRY TTD TWD TZS UAH UGX USD UYU UZS VED VES VND VUV WST XAF XCD XCG XOF XPF YER ZAR ZMW ZWG";

fn is_currency(unit: &str) -> bool {
    unit.len() == 3 && CURRENCIES.split(' ').any(|c| c.eq_ignore_ascii_case(unit))
}

/// The amount and its currency as written. None if the field is empty.
pub fn stake(field: &str, notes: &mut Notes) -> Result<Option<(R, String)>, String> {
    if field.chars().nth(MAX_STAKE_CHARS).is_some() {
        return Err(format!("stake: this is too long. At most {MAX_STAKE_CHARS} characters are possible."));
    }
    let whole = field.trim();
    if whole.is_empty() {
        return Ok(None);
    }
    let bad = || format!("stake: \"{whole}\" is not an amount this tool can read. Enter a number such as 100 or 25.50, with or without a currency.");
    if whole.starts_with(['-', '\u{2212}', '\u{2013}', '(']) {
        return Err(format!("stake: \"{whole}\" is negative. Enter an amount above 0."));
    }
    let start = whole.find(|c: char| c.is_ascii_digit()).ok_or_else(bad)?;
    let end = whole.rfind(|c: char| c.is_ascii_digit()).map_or(0, |i| i + 1);
    let (before, amount, after) = (whole[..start].trim(), &whole[start..end], whole[end..].trim());
    let unit = match (before, after) {
        (u, "") | ("", u) => u,
        _ => return Err(bad()),
    };
    let code = is_currency(unit);
    if !code && unit.len() == 3 && unit.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Err(format!("stake: \"{unit}\" is not a currency code. Enter only the amount, or a code such as EUR 100."));
    }
    if !(unit.is_empty() || code || ["$", "€", "£", "¥", "₹", "A$", "C$", "US$"].contains(&unit)) {
        return Err(bad());
    }
    let groups: Vec<&str> = amount.split(['.', ',']).collect();
    let marks: Vec<char> = amount.chars().filter(|c| !c.is_ascii_digit()).collect();
    if !groups.iter().all(|g| digits_only(g)) {
        return Err(bad());
    }
    let grouped = |g: &[&str]| g[0].len() <= 3 && !g[0].starts_with('0') && g[1..].iter().all(|p| p.len() == 3);
    let (body, tail) = groups.split_at(groups.len() - 1);
    let amount_text = match marks.as_slice() {
        [] => amount.to_string(),
        ['.'] if grouped(&groups) => {
            return Err(format!("stake: \"{whole}\" could be {} or {}.{}. Write the amount without a separator, or with 2 decimals.", groups.concat(), body[0], &tail[0][..2]));
        }
        ['.'] => amount.to_string(),
        [first @ .., _] if grouped(&groups) && first.iter().all(|c| *c == marks[0]) => {
            notes.general(format!("stake: {whole} was read as {}, with a thousands separator.", groups.concat()));
            groups.concat()
        }
        [','] => {
            notes.general(format!("stake: {whole} was read as {}.{}, with a decimal comma.", body[0], tail[0]));
            format!("{}.{}", body[0], tail[0])
        }
        [first @ .., last] if !first.contains(last) && first.iter().all(|c| *c == first[0]) && grouped(body) => format!("{}.{}", body.concat(), tail[0]),
        _ => return Err(bad()),
    };
    if amount_text.split_once('.').is_some_and(|(_, d)| d.trim_end_matches('0').len() > 2) {
        return Err(format!("stake: \"{whole}\" has more than 2 decimals. Round it to cents."));
    }
    let v = number(&amount_text).map_err(|_| bad())?;
    if v.is_zero() {
        return Err("stake: it must be above 0. Leave it empty if you only want to convert odds.".into());
    }
    if v > int(MAX_STAKE) {
        return Err(format!("stake: it can be at most {MAX_STAKE}."));
    }
    Ok(Some((v, if code { format!("{} ", unit.to_uppercase()) } else { unit.to_string() })))
}
