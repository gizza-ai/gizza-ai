//! Melting temperature (Tm) of a DNA primer by three methods:
//!
//! - nearest neighbor: the unified table of SantaLucia (1998), PNAS 95:1460, which is also the
//!   table of Allawi & SantaLucia (1997), with its entropy correction for salt;
//! - GC formula: 81.5 + 0.41 × %GC − 675 ÷ N + 16.6 × log10[Na+];
//! - Wallace rule: 2 × (A+T) + 4 × (G+C).
//!
//! Mg2+ is counted as sodium with [Na+] + 120 × √([Mg2+] − [dNTP]) (mM), as von Ahsen et al. (2001),
//! Biopython and Primer3 do.
mod parse;
pub mod report;
#[cfg(test)]
mod tests;

pub const MIN_BASES: usize = 8;
pub const MAX_BASES: usize = 60;
/// Longest text accepted, with end marks, spaces and a FASTA name.
pub const MAX_CHARS: usize = 1000;
/// Most primers that degenerate bases may stand for.
pub const MAX_VARIANTS: usize = 4096;
pub const PRIMER: (f64, f64) = (1.0, 100_000.0);
pub const SODIUM: (f64, f64) = (1.0, 1000.0);
pub const MAGNESIUM: (f64, f64) = (0.01, 100.0);
pub const DNTP: (f64, f64) = (0.01, 20.0);

/// The Wallace rule is for short primers, the GC formula for longer ones.
pub const WALLACE_MAX: usize = 20;
pub const GC_FORMULA_MIN: usize = 14;
/// Usual advice for PCR primers.
pub const USUAL_BASES: (usize, usize) = (18, 30);
pub const USUAL_GC: (f64, f64) = (40.0, 60.0);
/// Self-complementary stretches that get a warning: anywhere, and at the 3' end.
pub const STRETCH: usize = 6;
pub const STRETCH_3: usize = 4;

const KELVIN: f64 = 273.15;
/// Gas constant in cal/(mol·K), as in the paper's formula, Biopython and Primer3.
const R: f64 = 1.987;

#[derive(Clone, Copy, Debug)]
pub struct Conditions {
    /// Total concentration of primer strands, nM.
    pub primer: f64,
    /// Na+ and other monovalent ions, mM.
    pub sodium: f64,
    pub magnesium: f64,
    /// All four dNTPs together, mM.
    pub dntp: f64,
}

impl Default for Conditions {
    fn default() -> Self {
        Conditions { primer: 50.0, sodium: 50.0, magnesium: 0.0, dntp: 0.0 }
    }
}

/// Lowest and highest value over all variants; the same number without degenerate bases.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub min: f64,
    pub max: f64,
}

impl Span {
    const EMPTY: Span = Span { min: f64::INFINITY, max: f64::NEG_INFINITY };
    fn add(&mut self, v: f64) {
        self.min = self.min.min(v);
        self.max = self.max.max(v);
    }
    /// One decimal, and no "-0".
    fn rounded(self) -> Span {
        let r = |v: f64| (v * 10.0).round() / 10.0 + 0.0;
        Span { min: r(self.min), max: r(self.max) }
    }
}

#[derive(Debug)]
pub struct Outcome {
    /// Upper case, 5' to 3'.
    pub sequence: String,
    pub length: usize,
    pub gc_percent: Span,
    pub nearest_neighbor: Span,
    /// The same with C instead of C ÷ 4, for a primer in large excess over its target.
    pub nearest_neighbor_excess: Span,
    pub gc_formula: Span,
    pub wallace: Span,
    /// Number of primers the degenerate bases stand for, 1 without any.
    pub variants: usize,
    /// How many of them are their own reverse complement.
    pub self_complementary: usize,
    /// Longest stretch that can pair with a second copy of the primer.
    pub stretch: String,
    /// The same, but including the last base at the 3' end.
    pub stretch_3: usize,
    /// ΔH in kcal/mol and ΔS in cal/(mol·K) at 1 M Na+, for a primer without degenerate bases.
    pub thermodynamics: Option<(f64, f64)>,
    pub conditions: Conditions,
    /// Sodium equivalent of all salts, mM.
    pub sodium_equivalent: f64,
    pub warnings: Vec<String>,
    pub checks: Vec<String>,
    pub notes: Vec<String>,
}

/// ΔH in 0.1 kcal/mol and ΔS in 0.1 cal/(mol·K), both negated; index 0 to 3 is A, C, G, T.
const NN: [[(i32, i32); 4]; 4] = [
    [(79, 222), (84, 224), (78, 210), (72, 204)],  // AA AC AG AT
    [(85, 227), (80, 199), (106, 272), (78, 210)], // CA CC CG CT
    [(82, 222), (98, 244), (80, 199), (84, 224)],  // GA GC GG GT
    [(72, 213), (82, 222), (85, 227), (79, 222)],  // TA TC TG TT
];

fn is_self_complementary(s: &[u8]) -> bool {
    s.len() % 2 == 0 && (0..s.len() / 2).all(|i| s[i] + s[s.len() - 1 - i] == 3)
}

/// ΔH (0.1 kcal/mol) and ΔS (0.1 cal/(mol·K)) at 1 M Na+, with initiation and symmetry.
fn enthalpy_entropy(s: &[u8]) -> (i32, i32) {
    let (mut h, mut e) = (0, 0);
    for end in [s[0], s[s.len() - 1]] {
        // Initiation: terminal A·T +2.3 and +4.1, terminal G·C +0.1 and −2.8.
        let (dh, de) = if end == 0 || end == 3 { (23, 41) } else { (1, -28) };
        h += dh;
        e += de;
    }
    if is_self_complementary(s) {
        e -= 14;
    }
    for pair in s.windows(2) {
        let (dh, de) = NN[pair[0] as usize][pair[1] as usize];
        h -= dh;
        e -= de;
    }
    (h, e)
}

/// Longest run of bases whose reverse complement is also in the primer, as (start, length), and
/// the longest one that includes the last base.
fn pairing_stretch(s: &[u8]) -> ((usize, usize), usize) {
    let n = s.len();
    let (mut best, mut best_3) = ((0, 0), 0);
    // s[i - k] pairs with s[j + k]: runs along one diagonal of the two antiparallel copies.
    let mut previous = [0usize; MAX_BASES + 1];
    for i in 0..n {
        let mut current = [0usize; MAX_BASES + 1];
        for j in 0..n {
            if s[i] + s[j] == 3 {
                current[j] = previous[j + 1] + 1;
                if current[j] > best.1 {
                    best = ((i + 1 - current[j]), current[j]);
                }
                if i == n - 1 {
                    best_3 = best_3.max(current[j]);
                }
            }
        }
        previous = current;
    }
    (best, best_3)
}

fn check(c: &Conditions) -> Result<f64, String> {
    let range = |name: &str, what: &str, v: f64, (min, max): (f64, f64), unit: &str, zero: bool, hint: String| {
        if (min..=max).contains(&v) || (zero && v == 0.0) {
            return Ok(());
        }
        let zero = if zero { "0, or " } else { "" };
        let hint = if v > 0.0 && v.is_finite() { hint } else { String::new() };
        Err(format!("{name} must be {zero}from {min} to {max} {unit} ({what}).{hint}"))
    };
    let short = |v: f64| (v * 1e9).round() / 1e9;
    range("primer_nanomolar", "nanomolar", c.primer, PRIMER, "nM", false, {
        if c.primer < 1.0 { format!(" If you meant {} µM, enter {}.", c.primer, short(c.primer * 1000.0)) } else { String::new() }
    })?;
    range("sodium_millimolar", "millimolar", c.sodium, SODIUM, "mM", true, {
        if c.sodium < 1.0 { format!(" If you meant {} M, enter {}.", c.sodium, short(c.sodium * 1000.0)) } else { String::new() }
    })?;
    for (name, v, limits) in [("magnesium_millimolar", c.magnesium, MAGNESIUM), ("dntp_millimolar", c.dntp, DNTP)] {
        range(name, "millimolar", v, limits, "mM", true, {
            if v < 1.0 { format!(" If you meant {v} M, enter {}.", short(v * 1000.0)) } else { format!(" If you meant {v} µM, enter {}.", short(v / 1000.0)) }
        })?;
    }
    let free = (c.magnesium - c.dntp).max(0.0);
    let equivalent = c.sodium + 120.0 * free.sqrt();
    if equivalent < SODIUM.0 {
        return Err("There is no salt left: sodium_millimolar is 0 and the dNTPs bind all the Mg2+ there is. Without salt the two strands do not hold together. Enter the salt of your buffer, such as 50 mM.".into());
    }
    Ok(equivalent)
}

pub fn calculate(sequence: &str, conditions: Conditions) -> Result<Outcome, String> {
    let primer = parse::parse(sequence)?;
    let sodium_equivalent = check(&conditions)?;
    let n = primer.bases.len();
    let variants = primer.bases.iter().try_fold(1usize, |v, set| Some(v * set.len()).filter(|v| *v <= MAX_VARIANTS)).ok_or_else(|| {
        format!("The degenerate bases stand for more than {MAX_VARIANTS} different primers, which is the limit. Replace some of them with a single base (A, C, G or T).")
    })?;

    let salt = 0.368 * (n - 1) as f64 * (sodium_equivalent / 1000.0).ln();
    let strands = conditions.primer * 1e-9;
    let empty = Span::EMPTY;
    let (mut gc_percent, mut nn, mut excess, mut gc_formula, mut wallace) = (empty, empty, empty, empty, empty);
    let (mut self_complementary, mut stretch, mut stretch_3) = (0, String::new(), 0);
    let mut thermodynamics = None;
    let mut s = vec![0u8; n];
    for number in 0..variants {
        let mut rest = number;
        for (base, set) in s.iter_mut().zip(&primer.bases) {
            *base = set[rest % set.len()];
            rest /= set.len();
        }
        let gc = s.iter().filter(|b| matches!(b, 1 | 2)).count();
        let percent = 100.0 * gc as f64 / n as f64;
        gc_percent.add(percent);
        wallace.add((2 * (n - gc) + 4 * gc) as f64);
        gc_formula.add(81.5 + 0.41 * percent - 675.0 / n as f64 + 16.6 * (sodium_equivalent / 1000.0).log10());

        let (h, e) = enthalpy_entropy(&s);
        let symmetric = is_self_complementary(&s);
        let tm = |k: f64| 100.0 * h as f64 / (e as f64 / 10.0 + salt + R * k.ln()) - KELVIN;
        // Two copies of the same strand pair with each other: C instead of C ÷ 4.
        nn.add(tm(if symmetric { strands } else { strands / 4.0 }));
        excess.add(tm(strands));
        self_complementary += usize::from(symmetric);
        if variants == 1 {
            thermodynamics = Some((h as f64 / 10.0, e as f64 / 10.0));
        }

        let ((start, len), at_3) = pairing_stretch(&s);
        if len > stretch.len() {
            stretch = s[start..start + len].iter().map(|b| char::from(b"ACGT"[*b as usize])).collect();
        }
        stretch_3 = stretch_3.max(at_3);
    }

    let mut o = Outcome {
        sequence: primer.text,
        length: n,
        gc_percent: gc_percent.rounded(),
        nearest_neighbor: nn.rounded(),
        nearest_neighbor_excess: excess.rounded(),
        gc_formula: gc_formula.rounded(),
        wallace,
        variants,
        self_complementary,
        stretch,
        stretch_3,
        thermodynamics,
        conditions,
        sodium_equivalent: (sodium_equivalent * 10.0).round() / 10.0,
        warnings: vec![],
        checks: vec![],
        notes: primer.notes,
    };
    report::judge(&mut o, gc_percent);
    Ok(o)
}
