//! Exact product of two matrices, or a power of one, with checks of the sizes.
mod exact;
mod format;
mod number;
mod parse;
#[cfg(test)]
mod tests;

pub use format::report;
use num_rational::BigRational as Q;
use parse::Matrix;

/// Per matrix.
pub const MAX_CHARS: usize = 20_000;
pub const MAX_SIZE: usize = 50;
/// Significant digits and power of ten of an entry.
pub const MAX_DIGITS: usize = 30;
pub const MAX_EXPONENT: i64 = 50;
pub const MIN_OUT_DIGITS: u32 = 2;
pub const MAX_OUT_DIGITS: u32 = 15;
pub const DEFAULT_OUT_DIGITS: u32 = 10;
pub const MAX_POWER: u32 = 1000;
pub const MAX_STEPS_SIZE: usize = 5;
/// Exact values with more characters than this are left out.
pub const MAX_EXACT_CHARS: usize = 60;
/// Powers of ten that a JSON number can hold safely.
pub const MAX_OUT_EXPONENT: i64 = 300;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Transpose {
    None,
    A,
    B,
    Both,
}

pub const TRANSPOSE: [&str; 4] = ["none", "a", "b", "both"];

impl Transpose {
    pub fn parse(text: &str) -> Result<Self, String> {
        match text.trim().to_ascii_lowercase().as_str() {
            "" | "none" => Ok(Self::None),
            "a" => Ok(Self::A),
            "b" => Ok(Self::B),
            "both" => Ok(Self::Both),
            other => Err(format!("transpose must be one of {}, not \"{}\".", TRANSPOSE.join(", "), number::short(other))),
        }
    }
    fn a(self) -> bool {
        matches!(self, Self::A | Self::Both)
    }
    fn b(self) -> bool {
        matches!(self, Self::B | Self::Both)
    }
}

pub struct Product {
    /// Such as "A (2 × 3) × B (3 × 2) = 2 × 2 matrix".
    pub calculation: String,
    pub rows: usize,
    pub columns: usize,
    pub digits: usize,
    /// Decimal entries.
    pub product: Vec<Vec<String>>,
    /// At least one decimal entry is rounded.
    pub rounded: bool,
    pub exact: Option<Vec<Vec<String>>>,
    /// One text per entry of the product.
    pub steps: Option<Vec<String>>,
    pub notes: Vec<String>,
    /// The matrices as they were typed.
    pub a: Vec<Vec<String>>,
    pub b: Option<Vec<Vec<String>>>,
    /// The input contains a fraction such as 1/3.
    pub fractions: bool,
}

/// `power` is for A alone, `b` for a product of two matrices.
pub fn multiply(a: &str, b: Option<&str>, transpose: Transpose, power: Option<f64>, digits: Option<f64>, steps: bool) -> Result<Product, String> {
    let digits = digits.unwrap_or(f64::from(DEFAULT_OUT_DIGITS));
    if digits.fract() != 0.0 || !(f64::from(MIN_OUT_DIGITS)..=f64::from(MAX_OUT_DIGITS)).contains(&digits) {
        return Err(format!("digits must be a whole number from {MIN_OUT_DIGITS} to {MAX_OUT_DIGITS}."));
    }
    let digits = digits as usize;
    if let Some(p) = power {
        if p < 0.0 {
            return Err("power must not be negative. For a negative power, invert the matrix first and then use the positive power.".into());
        }
        if p.fract() != 0.0 || !(0.0..=f64::from(MAX_POWER)).contains(&p) {
            return Err(format!("power must be a whole number from 0 to {MAX_POWER}."));
        }
    }
    let power = power.map(|p| p as u32);
    let b = b.filter(|t| !t.trim().is_empty());
    match (b, power) {
        (None, None) if a.trim().is_empty() => return Err(format!("Enter the matrices A and B. {}", parse::EXAMPLE)),
        (None, None) => return Err("Matrix B is empty. Enter B, or set power to multiply A by itself: 2 gives A × A. To only transpose A, set power to 1.".into()),
        (Some(_), Some(p)) if p != 1 => return Err("power works on A alone, but B is given too. Leave power empty to get A × B, or leave B empty to get the power of A.".into()),
        (None, Some(_)) if transpose.b() => return Err("transpose names B, but there is no matrix B. Use \"a\" or \"none\" with a power of A.".into()),
        _ => {}
    }

    let a = parse::parse(a, "A")?;
    let b = b.map(|t| parse::parse(t, "B")).transpose()?;
    let left = if transpose.a() { a.transposed() } else { a.values.clone() };
    let mut notes = vec![];
    let (left_name, power) = (if transpose.a() { "Aᵀ" } else { "A" }, power.unwrap_or(1));
    let mut factors: Option<[Vec<Vec<String>>; 2]> = None;
    let left_texts = || if transpose.a() { flip(&a.texts) } else { a.texts.clone() };
    let (calculation, entries) = if let Some(b) = &b {
        let right = if transpose.b() { b.transposed() } else { b.values.clone() };
        if left[0].len() != right.len() {
            return Err(mismatch(&a, b, transpose));
        }
        // The rows of an input are certain, but text such as 1,500 leaves its columns
        // in doubt. If the other matrix fixes their number, only one reading fits.
        let (a_doubt, b_doubt) = (a.doubt.as_ref(), b.doubt.as_ref());
        let a_open = transpose.a() || (transpose.b() && b_doubt.is_some());
        let b_open = !transpose.b() || (!transpose.a() && a_doubt.is_some());
        // If only 1,5 as two entries fits in one matrix, its author does not use decimal
        // commas, so the other one needs no note about them either.
        let a_open = a_open && !(a.decimal_commas && b.tight && !b_open);
        let b_open = b_open && !(b.decimal_commas && a.tight && !a_open && !transpose.a());
        notes.extend(a_doubt.filter(|_| a_open).map(|t| format!("In A, {t}")));
        notes.extend(b_doubt.filter(|_| b_open).map(|t| format!("In B, {t}")));
        factors = steps.then(|| [left_texts(), if transpose.b() { flip(&b.texts) } else { b.texts.clone() }]);
        let right_name = if transpose.b() { "Bᵀ" } else { "B" };
        let text = format!("{left_name} ({}) × {right_name} ({}) = {} × {} matrix", size(&left), size(&right), left.len(), right[0].len());
        (text, exact::product(&left, &right))
    } else {
        if power != 1 && left.len() != left[0].len() {
            return Err(format!("Only a square matrix has powers, but A is {} (rows × columns).{}", size(&a.values), a.hint()));
        }
        if power == 1 {
            notes.extend(a.doubt.as_ref().map(|t| format!("In A, {t}")));
        }
        if power == 2 {
            factors = steps.then(|| [left_texts(), left_texts()]);
        } else if steps {
            notes.push("Steps are shown only for a single multiplication, so not for this power.".into());
        }
        let name = match (transpose.a(), power) {
            (_, 1) => left_name.to_string(),
            (true, p) => format!("(Aᵀ)^{p}"),
            (false, p) => format!("A^{p}"),
        };
        let text = format!("{name} = {} matrix", size(&left));
        (text, exact::power(&left, power)?)
    };

    let mut rounded = false;
    let mut product = vec![];
    for row in &entries {
        let mut line = vec![];
        for e in row {
            let d = format::decimal(&e.0, &e.1, digits);
            if d.exponent.abs() >= MAX_OUT_EXPONENT {
                return Err(format!("The result has entries beyond 1e{MAX_OUT_EXPONENT} or below 1e-{MAX_OUT_EXPONENT} in size, which are not supported. Use a smaller power, or scale the entries so that they are closer to 1."));
            }
            rounded |= !d.exact;
            line.push(d);
        }
        product.push(line);
    }
    let texts: Vec<Vec<Option<String>>> = entries.iter().map(|r| r.iter().map(exact::reduced).collect()).collect();
    let complete = texts.iter().flatten().all(Option::is_some);
    if !complete {
        notes.push(format!("The exact fractions are left out because some have more than {MAX_EXACT_CHARS} characters.{}", if rounded { "" } else { " The decimals are exact." }));
    }
    let fractions = [Some(&a), b.as_ref()].into_iter().flatten().any(|m| m.texts.iter().flatten().any(|t| t.contains('/')));

    let steps = factors.and_then(|[l, r]| {
        if l.len().max(r.len()).max(r[0].len()) > MAX_STEPS_SIZE {
            notes.push(format!("Steps are shown only if A, B and the product have at most {MAX_STEPS_SIZE} rows and {MAX_STEPS_SIZE} columns."));
            return None;
        }
        Some(format::steps(&l, &r, &product, &texts, fractions))
    });
    Ok(Product {
        calculation,
        rows: entries.len(),
        columns: entries[0].len(),
        digits,
        product: product.into_iter().map(|r| r.into_iter().map(|d| d.text).collect()).collect(),
        rounded,
        exact: complete.then(|| texts.into_iter().map(|r| r.into_iter().flatten().collect()).collect()),
        steps,
        notes,
        a: a.texts,
        b: b.map(|b| b.texts),
        fractions,
    })
}

fn flip<T: Clone>(rows: &[Vec<T>]) -> Vec<Vec<T>> {
    (0..rows[0].len()).map(|j| rows.iter().map(|r| r[j].clone()).collect()).collect()
}

fn size(m: &[Vec<Q>]) -> String {
    format!("{} × {}", m.len(), m[0].len())
}

/// Names both sizes and what would fit.
fn mismatch(a: &Matrix, b: &Matrix, t: Transpose) -> String {
    let dims = |m: &Matrix, flipped: bool| {
        let (r, c) = (m.values.len(), m.values[0].len());
        if flipped { (c, r) } else { (r, c) }
    };
    let name = |n: &str, flipped: bool| if flipped { format!("{n}ᵀ") } else { n.to_string() };
    let ((ar, ac), (br, bc)) = (dims(a, t.a()), dims(b, t.b()));
    let (an, bn) = (name("A", t.a()), name("B", t.b()));
    let count = |n: usize, word: &str| format!("{n} {word}{}", if n == 1 { "" } else { "s" });
    let mut out = format!(
        "These sizes do not fit: {an} is {ar} × {ac} and {bn} is {br} × {bc} (rows × columns). {an} has {}, so {bn} would need {}, but it has {br}.",
        count(ac, "column"),
        count(ac, "row")
    );
    if ar * ac == 1 || br * bc == 1 {
        out += " To multiply every entry by one number, use a square matrix with that number on the diagonal and zeros elsewhere, such as 3 0; 0 3.";
    }
    let mut fits = vec![];
    for (ta, tb, option) in [(false, false, "none"), (true, false, "a"), (false, true, "b"), (true, true, "both")] {
        // Change one matrix at a time.
        if (ta != t.a()) != (tb != t.b()) && dims(a, ta).1 == dims(b, tb).0 {
            fits.push(format!("{} × {} (set transpose to \"{option}\")", name("A", ta), name("B", tb)));
        }
    }
    if t == Transpose::None && bc == ar {
        fits.push("B × A (swap the two matrices)".into());
    }
    if !fits.is_empty() {
        out += &format!(" What would fit: {}.", fits.join(" or "));
    }
    for (m, n) in [(a, "A"), (b, "B")] {
        if m.values.len() == 1 && m.values[0].len() > 1 {
            out += &format!(" {n} was read as one row. Start a new row with a line break or a semicolon.");
        }
        if let Some(d) = &m.doubt {
            out += &format!(" In {n}, {d}");
        }
    }
    out
}
