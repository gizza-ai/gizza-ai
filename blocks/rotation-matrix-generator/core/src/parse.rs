//! Reads angles, axes and points as people type them. Whatever has two readings is refused or gets a note.
use crate::surd::Q;
use num_traits::{CheckedMul, Zero};

/// Characters in one field.
pub const MAX_CHARS: usize = 500;
/// Characters in one number.
pub const MAX_NUMBER_CHARS: usize = 60;

/// factor · √root · π^pi, exactly as typed.
#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub factor: Q,
    pub root: i128,
    pub pi: i32,
    /// What to show the user.
    pub text: String,
    /// Digits after the point, for a plain decimal.
    pub decimals: Option<usize>,
}

impl Number {
    pub fn value(&self) -> f64 {
        *self.factor.numer() as f64 / *self.factor.denom() as f64 * (self.root as f64).sqrt() * std::f64::consts::PI.powi(self.pi)
    }
}

/// Never more than a few words of the input in a message.
pub fn short(text: &str) -> String {
    let text = text.trim();
    let clean: String = text.chars().take(40).map(|c| if c.is_control() { ' ' } else { c }).collect();
    if text.chars().count() > 40 { clean + "…" } else { clean }
}

/// Typographic characters that mean the same as an ASCII one.
pub fn clean(name: &str, text: &str) -> Result<String, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("\"{name}\" is too long: at most {MAX_CHARS} characters."));
    }
    Ok(text
        .trim()
        .chars()
        .map(|c| match c {
            '−' | '–' | '‐' | '‑' | '﹣' | '－' => '-',
            '×' | '·' | '⋅' | '∙' => '*',
            '÷' | '⁄' | '∕' => '/',
            '；' => ';',
            '，' => ',',
            'º' | '˚' => '°',
            'Π' | '𝜋' | 'ℼ' => 'π',
            c if c.is_whitespace() => ' ',
            c => c,
        })
        .collect())
}

/// Without one pair of brackets around everything.
pub fn unbracket(text: &str) -> &str {
    let t = text.trim();
    for (open, close) in [('(', ')'), ('[', ']'), ('{', '}'), ('<', '>'), ('⟨', '⟩')] {
        if let Some(inner) = t.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
            // Not for "(1)/(2)", which has two groups.
            let first = if open == '(' { inner.find(')').unwrap_or(usize::MAX) >= inner.find('(').unwrap_or(0) } else { true };
            return if first { unbracket(inner) } else { t };
        }
    }
    t
}

/// Separate values of a list.
pub struct List {
    pub items: Vec<String>,
    /// Separated by commas without any space, such as 1,500.
    pub tight: bool,
    /// Some commas have a space after them and some do not, such as "1,5, 2".
    pub mixed: bool,
}

pub fn split(text: &str) -> List {
    let t = unbracket(text);
    let list = |items: Vec<String>, tight, mixed| List { items, tight, mixed };
    let own = |parts: std::str::Split<'_, char>| parts.map(|p| unbracket(p).to_string()).collect::<Vec<_>>();
    if t.contains(';') {
        let mut items = own(t.split(';'));
        if items.last().is_some_and(String::is_empty) {
            items.pop();
        }
        return list(items, false, false);
    }
    if t.contains(',') {
        let items = own(t.split(','));
        let spaced = t.split(',').skip(1).filter(|p| p.starts_with(' ')).count();
        return list(items, spaced == 0, spaced > 0 && spaced + 1 < t.split(',').count());
    }
    list(t.split_whitespace().map(str::to_string).collect(), false, false)
}

/// One number: a decimal, fraction, multiple of pi or square root. `notes` gets the readings to check.
pub fn number(name: &str, text: &str, notes: &mut Vec<String>) -> Result<Number, String> {
    let typed = unbracket(text);
    let fail = |why: &str| Err(format!("\"{name}\": \"{}\" {why}", short(typed)));
    if typed.is_empty() {
        return Err(format!("\"{name}\": a number is missing. Write 0 for a value that is zero."));
    }
    if typed.chars().count() > MAX_NUMBER_CHARS {
        return fail(&format!("is too long. A number can have at most {MAX_NUMBER_CHARS} characters."));
    }
    let mut t = typed.to_string();
    if t.contains(',') {
        let mut parts = t.split(',');
        let (whole, rest) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        let whole = whole.trim_start_matches(['-', '+']);
        if parts.next().is_some() || !digits(whole) || !digits(rest) {
            return fail("is not one number. Write numbers with a decimal point and without thousands separators, such as 1234.5.");
        }
        if rest.len() == 3 && !whole.starts_with('0') {
            return fail(&format!("could be {whole}{rest} or the decimal {whole}.{rest}. Write one of these."));
        }
        t = t.replace(',', ".");
        notes.push(format!("\"{typed}\" was read as the decimal {t}."));
    }
    let lower = t.to_lowercase();
    let mut rest = lower.trim();
    let mut out = Number { factor: Q::from_integer(1), root: 1, pi: 0, text: t.trim().replace("pi", "π").replace("Pi", "π").replace("PI", "π"), decimals: None };
    if let Some(r) = rest.strip_prefix('-') {
        out.factor = -out.factor;
        rest = r.trim_start();
    } else if let Some(r) = rest.strip_prefix('+') {
        rest = r.trim_start();
        out.text = out.text.trim_start_matches('+').trim().to_string();
    }
    let too_big = "is too large, too small or has too many digits. Use at most 30 digits.";
    let (mut divide, mut factors, mut divided) = (false, 0, false);
    loop {
        // One factor: number, pi or square root.
        let (value, root, pi, next);
        if let Some(r) = rest.strip_prefix("pi").or_else(|| rest.strip_prefix('π')) {
            (value, root, pi, next) = (Q::from_integer(1), 1, 1, r);
        } else if let Some(r) = rest.strip_prefix("sqrt").or_else(|| rest.strip_prefix('√')) {
            let r = r.trim_start();
            let (inside, after) = match r.strip_prefix('(') {
                Some(r) => match r.split_once(')') {
                    Some((inside, after)) => (inside.trim(), after),
                    None => return fail("has a parenthesis that is not closed."),
                },
                None => r.split_at(r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len())),
            };
            match inside.parse::<i128>() {
                Ok(n) if (1..=1_000_000).contains(&n) => (value, root, pi, next) = (Q::from_integer(1), n, 0, after),
                _ => return fail("has an unsupported root. Square roots need a whole number from 1 to 1000000, such as sqrt(2)."),
            }
        } else {
            let (text, after) = decimal_prefix(rest);
            if text.is_empty() {
                return fail("is not a number this tool can read. Use forms such as -90, 0.25, 1/3, pi/2, 2pi/3 or sqrt(2)/2. Calculations with + and -, names and variables are not supported.");
            }
            let digits = text.split('e').next().unwrap_or("");
            if digits.starts_with("00") {
                return fail("starts with extra zeros. If it is part of a number such as 1,000, write that without a thousands separator.");
            }
            let Some(q) = decimal(text) else { return fail(too_big) };
            if factors == 0 && after.trim().is_empty() && !text.contains('e') {
                out.decimals = Some(text.split_once('.').map_or(0, |(_, d)| d.len()));
                // Some countries write 1500 as 1.500.
                if text.split_once('.').is_some_and(|(w, d)| (1..=3).contains(&w.len()) && !w.starts_with('0') && d.len() == 3 && d.ends_with("00")) && !typed.contains(',') {
                    notes.push(format!("\"{typed}\" was read as {}, not as {}: the point is a decimal point.", text.trim_end_matches('0').trim_end_matches('.'), text.replace('.', "")));
                }
            }
            (value, root, pi, next) = (q, 1, 0, after);
        }
        let value = if divide {
            if value.is_zero() {
                return fail("is a division by zero.");
            }
            // 1/√n = √n/n
            value.recip() / root
        } else {
            value
        };
        out.factor = match out.factor.checked_mul(&value) {
            Some(f) => f,
            None => return fail(too_big),
        };
        out.root *= root;
        if out.root > 1_000_000 {
            return fail("has roots that are too large. Use at most sqrt(1000000).");
        }
        out.pi += if divide { -pi } else { pi };
        factors += 1;
        rest = next.trim_start();
        if rest.is_empty() {
            if out.factor.is_zero() {
                out.text = "0".into(); // not "-0"
            }
            return Ok(out);
        }
        if let Some(r) = rest.strip_prefix('*') {
            (divide, rest) = (false, r.trim_start());
        } else if let Some(r) = rest.strip_prefix('/') {
            if divided {
                return fail("has more than one division. Write it as one fraction, such as pi/4.");
            }
            (divide, divided, rest) = (true, true, r.trim_start());
        } else if rest.starts_with("pi") || rest.starts_with('π') || rest.starts_with("sqrt") || rest.starts_with('√') {
            if divided {
                return fail("could mean two things: is the last part above or below the fraction bar? Write pi/2 or 3*pi/4, with the number that divides at the end.");
            }
            divide = false;
        } else {
            return fail("is not a number this tool can read. Use forms such as -90, 0.25, 1/3, pi/2, 2pi/3 or sqrt(2)/2. Separate values with commas, and write 1 1/2 as 3/2.");
        }
        if divided && !divide {
            return fail("could mean two things: is the last part above or below the fraction bar? Write pi/2 or 3*pi/4, with the number that divides at the end.");
        }
    }
}

/// The longest start of `t` that is a decimal such as 12, .5 or 1e-3.
fn decimal_prefix(t: &str) -> (&str, &str) {
    let b = t.as_bytes();
    let digits = |mut i: usize| {
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        i
    };
    let whole = digits(0);
    let mut end = whole;
    let mut count = whole;
    if b.get(whole) == Some(&b'.') {
        end = digits(whole + 1);
        count += end - whole - 1;
    }
    if count == 0 {
        return ("", t);
    }
    if b.get(end) == Some(&b'e') {
        let sign = usize::from(matches!(b.get(end + 1), Some(b'-' | b'+')));
        let last = digits(end + 1 + sign);
        if last > end + 1 + sign {
            end = last;
        }
    }
    // Only ASCII so far, so `end` is a character boundary.
    t.split_at(end)
}

fn decimal(t: &str) -> Option<Q> {
    let (digits, exponent) = t.split_once('e').unwrap_or((t, "0"));
    let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
    let part = part.trim_end_matches('0');
    let all = format!("{whole}{part}");
    let n: i128 = match all.trim_start_matches('0') {
        "" => 0,
        d if d.len() > 30 => return None,
        d => d.parse().ok()?,
    };
    if n == 0 {
        return Some(Q::zero());
    }
    let e = exponent.parse::<i64>().ok()?.checked_sub(part.len() as i64)?;
    let scale = 10i128.checked_pow(u32::try_from(e.unsigned_abs()).ok()?)?;
    Some(if e >= 0 { Q::from_integer(n.checked_mul(scale)?) } else { Q::new(n, scale) })
}
