//! Exact decimal numbers with an optional unit: 90, 30%, $12.50, 1,500, 1e-3.
use num_bigint::{BigInt, Sign};

/// The reason `parse` gives if it has no better one.
pub const NOT_A_NUMBER: &str = "is not a number";

const MAX_DIGITS: usize = 30;
const MAX_EXPONENT: i64 = 30;

/// value = units / 10^scale
#[derive(Clone, Debug, PartialEq)]
pub struct Decimal {
    pub units: BigInt,
    pub scale: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    None,
    Percent,
    Currency(char),
}

impl Unit {
    pub fn name(self) -> String {
        match self {
            Unit::None => "no unit".into(),
            Unit::Percent => "a % sign".into(),
            Unit::Currency(c) => format!("a {c} sign"),
        }
    }

    /// Put the unit on a plain number: 30%, -$5.
    pub fn on(self, number: &str) -> String {
        match self {
            Unit::None => number.to_string(),
            Unit::Percent => format!("{number}%"),
            Unit::Currency(c) => match number.strip_prefix('-') {
                Some(rest) => format!("-{c}{rest}"),
                None => format!("{c}{number}"),
            },
        }
    }
}

/// How to read a comma inside one number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    /// 1,500.5: the comma groups thousands, the point is the decimal mark.
    Point,
    /// 1.500,5: the other way round.
    Comma,
}

#[derive(Clone, Debug)]
pub struct Number {
    pub value: Decimal,
    pub unit: Unit,
    pub raw: String,
}

pub fn pow10(n: u32) -> BigInt {
    BigInt::from(10).pow(n)
}

impl Decimal {
    pub fn plain(&self) -> String {
        place_point(&self.units, self.scale)
    }

    pub fn is_zero(&self) -> bool {
        self.units.sign() == Sign::NoSign
    }

    pub fn is_negative(&self) -> bool {
        self.units.sign() == Sign::Minus
    }

    /// The units at a larger or equal scale.
    pub fn at_scale(&self, scale: u32) -> BigInt {
        &self.units * pow10(scale - self.scale)
    }
}

/// units / 10^scale as text with exactly `scale` decimals.
pub fn place_point(units: &BigInt, scale: u32) -> String {
    let digits = units.magnitude().to_string();
    let scale = scale as usize;
    let sign = if units.sign() == Sign::Minus { "-" } else { "" };
    if scale == 0 {
        return format!("{sign}{digits}");
    }
    let digits = "0".repeat((scale + 1).saturating_sub(digits.len())) + &digits;
    let (whole, part) = digits.split_at(digits.len() - scale);
    format!("{sign}{whole}.{part}")
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// "1,500" or "12,345,678" with `sep` as the separator.
pub fn is_grouped(s: &str, sep: char) -> bool {
    let mut parts = s.split(sep);
    let first = parts.next().unwrap_or("");
    let mut groups = 0;
    digits(first)
        && first.len() <= 3
        && !first.starts_with('0')
        && parts.all(|p| {
            groups += 1;
            digits(p) && p.len() == 3
        })
        && groups > 0
}

pub fn is_currency(c: char) -> bool {
    matches!(c, '$' | '€' | '£' | '¥' | '₹' | '₩' | '₽' | '₺' | '₴' | '₫' | '₱' | '₪' | '฿')
}

/// The number without its sign, currency symbol or percent sign.
pub fn bare(raw: &str) -> &str {
    raw.trim_matches(|c: char| matches!(c, '+' | '-' | '−' | '%' | '\'' | '"') || is_currency(c) || c.is_whitespace())
}

/// Read one number. The error completes the sentence `"<token>" ...`.
pub fn parse(token: &str, mark: Mark) -> Result<Number, String> {
    let raw = token.trim();
    if !raw.bytes().any(|b| b.is_ascii_digit()) {
        return Err(NOT_A_NUMBER.into());
    }
    // Far too long, whatever the rest is: do not work through half a million digits.
    if raw.bytes().filter(u8::is_ascii_digit).nth(10 * MAX_DIGITS).is_some() {
        return Err(format!("has more than {MAX_DIGITS} digits"));
    }
    let mut rest = raw;
    let mut negative = None;
    let mut unit = Unit::None;
    // A sign and a currency symbol, in either order, once each.
    while let Some(c) = rest.chars().next() {
        if matches!(c, '+' | '-' | '−') && negative.is_none() {
            negative = Some(c != '+');
        } else if is_currency(c) && unit == Unit::None {
            unit = Unit::Currency(c);
        } else {
            break;
        }
        rest = &rest[c.len_utf8()..];
    }
    if let Some(c) = rest.chars().last() {
        if c == '%' || is_currency(c) {
            if unit != Unit::None {
                return Err("has more than one unit".into());
            }
            unit = if c == '%' { Unit::Percent } else { Unit::Currency(c) };
            rest = rest[..rest.len() - c.len_utf8()].trim_end();
        }
    }
    let (mantissa, exponent) = match rest.split_once(['e', 'E']) {
        None => (rest, 0),
        Some((m, e)) => {
            let plain = e.strip_prefix(['+', '-']).unwrap_or(e);
            if !digits(plain) {
                return Err(NOT_A_NUMBER.into());
            }
            match e.parse::<i64>() {
                Ok(n) if n.abs() <= MAX_EXPONENT => (m, n),
                _ => return Err(format!("has an exponent outside -{MAX_EXPONENT} to {MAX_EXPONENT}")),
            }
        }
    };
    let (group, point) = match mark {
        Mark::Point => (',', '.'),
        Mark::Comma => ('.', ','),
    };
    let (whole, part) = match mantissa.split_once(point) {
        Some((w, p)) => (w, p),
        None => (mantissa, ""),
    };
    let apostrophe = |c: char| c == '\'' || c == '’';
    let whole_digits = if whole.contains(group) {
        if !is_grouped(whole, group) {
            return Err(if digits(&whole.replace(group, "")) {
                format!("has a {} that does not separate groups of three digits", if group == ',' { "comma" } else { "point" })
            } else {
                NOT_A_NUMBER.into()
            });
        }
        whole.replace(group, "")
    } else if whole.contains(apostrophe) {
        let unified = whole.replace('’', "'");
        if !is_grouped(&unified, '\'') {
            return Err(NOT_A_NUMBER.into());
        }
        unified.replace('\'', "")
    } else {
        whole.to_string()
    };
    let all = format!("{whole_digits}{part}");
    if !digits(&all) {
        return Err(if part.contains(point) && digits(&all.replace(point, "")) {
            format!("has more than one {}", if point == '.' { "point" } else { "comma" })
        } else {
            NOT_A_NUMBER.into()
        });
    }
    if all.len() > MAX_DIGITS {
        return Err(format!("has more than {MAX_DIGITS} digits"));
    }
    let mut units: BigInt = all.parse().map_err(|_| NOT_A_NUMBER.to_string())?;
    let scale = part.len() as i64 - exponent;
    if scale < 0 {
        units *= pow10(-scale as u32);
    }
    if negative == Some(true) {
        units = -units;
    }
    Ok(Number { value: Decimal { units, scale: scale.max(0) as u32 }, unit, raw: raw.to_string() })
}

/// num / den (den > 0) with `decimals` decimals; halves round away from zero.
/// The flag is true when nothing was lost.
pub fn divide(num: &BigInt, den: &BigInt, decimals: u32) -> (String, bool) {
    let scaled = BigInt::from(num.magnitude().clone()) * pow10(decimals);
    let whole = &scaled / den;
    let rest: BigInt = scaled - &whole * den;
    let exact = rest.sign() == Sign::NoSign;
    let up = &rest * 2 >= *den;
    let mut rounded = if up { whole + 1 } else { whole };
    if num.sign() == Sign::Minus {
        rounded = -rounded;
    }
    (place_point(&rounded, decimals), exact)
}

/// Drop zeros after the decimal point: 85.50 to 85.5, 10.00 to 10.
pub fn trim_zeros(s: String) -> String {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}
