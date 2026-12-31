//! Finds the whole numbers of atoms.
//!
//! Every composition fits some formula if its numbers may be large enough, so a small
//! deviation alone proves nothing. Every formula with up to `MAX_ATOMS` atoms gets a weight,
//! which is the product of
//! - how plausible it is before looking at the numbers: small numbers of atoms are more so;
//! - how well the percentages agree. They may be calculated and rounded (`TYPED`), measured
//!   with an error up to the tolerance (`MEASURED`), or more exact than typed (`SHARP`);
//! - how well the molar mass agrees, if there is one. It may be exact, from rounded atomic
//!   weights, rough, or wrong.
//!
//! The heaviest formula wins, and its share of all weights says how sure that is. The shares
//! below were tuned on known compounds with random errors.

pub const MAX_ATOMS: u64 = 250;
/// A rough molar mass may be off by this much, relative to it.
pub const MAX_MASS_ERROR: f64 = 0.05;

/// How often percentages are as exact as their digits, with the atomic weights used here and
/// with others, such as H 1.0. The second number is the difference allowed for that, in
/// percentage points.
const TYPED: [(f64, f64); 2] = [(0.4, 0.01), (0.1, 0.06)];
/// How often percentages and molar masses are calculated with the atomic weights of school
/// books, such as C 12, H 1 and Cl 35.5, and are as exact as their digits with those.
const SCHOOL: f64 = 0.2;
/// How often percentages are calculated although their sum says otherwise, relative to that.
const WRONG_SUM: f64 = 0.1;
/// How often they have errors up to the tolerance.
const MEASURED: f64 = 0.35;
/// How often "1 g" means 1.00 g, and the relative error of that.
const SHARP: (f64, f64) = (0.15, 0.005);
/// How often the errors are larger than the tolerance, and their usual size in points.
const GROSS: (f64, f64) = (0.02, 1.5);
/// Formulas further off are not considered, unless the tolerance allows them.
const MAX_GROSS: f64 = 3.0;
const MAX_GROSS_ATOMS: u64 = 12;
/// How often a molar mass has this relative error.
const EXACT_MASS: (f64, f64) = (0.6, 0.00005);
const BOOK_MASS: (f64, f64) = (0.25, 0.002);
const ROUGH_MASS: (f64, f64) = (0.1, 0.02);
const WRONG_MASS: f64 = 0.05;
/// A formula is less plausible by this power of the numbers of its atoms. Large numbers are
/// common only in compounds with carbon and hydrogen.
pub const ORGANIC: f64 = 1.15;
pub const INORGANIC: f64 = 1.5;
/// Alkanes, CnH2n+2, are common at every length: how often a formula of carbon and hydrogen is
/// one of them, whatever the number of H.
const ALKANE: f64 = 0.1;
/// For more H than an alkane has, which is impossible. Not 0, so that strange data still get
/// the formula that fits them.
const TOO_MUCH_HYDROGEN: f64 = 0.001;
/// How often a formula with an odd number of bonds is an ion or a radical, which
/// may have one.
const UNPAIRED: f64 = 0.2;
/// The same for a whole molecule of known molar mass. Rounded atomic weights such as H 1.0 make
/// large molecules look one H too small: C40H56 is 536 g/mol with them, closer to C40H55.
const UNPAIRED_MOLECULE: f64 = 0.03;
/// For one number of atoms of the reference element.
const MAX_PARTIAL: usize = 64;
/// Numbers of atoms tried on each side of the nearest one.
const SPREAD: u64 = 4;

pub struct Element {
    pub weight: f64,
    /// Percent of the sum of all elements.
    pub percent: f64,
    /// The percentage typed, before scaling the sum to 100. The same as `percent` for masses.
    pub entered: f64,
    /// Rounding error of the number typed, relative to it.
    pub rounding: f64,
}

pub struct MolarMass {
    pub value: f64,
    /// Rounding error of the number typed.
    pub half: f64,
}

impl MolarMass {
    /// The number typed may stand for `mass`, also with rounded atomic weights.
    pub fn matches(&self, mass: f64) -> bool {
        (self.value - mass).abs() <= (self.half * 1.1).max(self.value * BOOK_MASS.1)
    }

    /// Weight of `mass` as the true molar mass. `school` is the same with `school_weight`.
    fn weight(&self, mass: f64, school: f64) -> f64 {
        let off = (self.value - mass).abs();
        let within = |off: f64, (share, error): (f64, f64)| {
            let half = self.half + self.value * error;
            if off <= half { share / (2.0 * half) } else { 0.0 }
        };
        let window = |errors| within(off, errors);
        // Nobody writes 323.44 for a rough value.
        let precision = (self.half / self.value / 0.001).clamp(0.05, 1.0);
        let rough = ROUGH_MASS.0 * precision * normal(off, (self.value * ROUGH_MASS.1).hypot(self.half));
        window(EXACT_MASS) + window(BOOK_MASS) + within((self.value - school).abs(), (SCHOOL, EXACT_MASS.1)) + if self.may_be(mass) { rough } else { 0.0 }
    }

    /// Close enough for a rough molar mass.
    pub fn may_be(&self, mass: f64) -> bool {
        (self.value - mass).abs() <= (self.value * MAX_MASS_ERROR).max(self.half * 1.1)
    }

    /// The smallest and largest number of units that agree with the molar mass, and the error
    /// in g/mol assumed for that.
    pub fn multiples(&self, unit: f64) -> (u64, u64, f64) {
        let nearest = nearest_multiple(self.value, unit);
        let range = |error: f64| {
            let error = (self.value * error).max(self.half);
            let (low, high) = (((self.value - error) / unit).ceil(), ((self.value + error) / unit).floor());
            ((low.max(1.0) as u64).min(nearest), (high as u64).max(nearest), error)
        };
        let usual = range(if self.matches(nearest as f64 * unit) { BOOK_MASS.1 } else { ROUGH_MASS.1 });
        if usual.0 < usual.1 { usual } else { range(MAX_MASS_ERROR) }
    }
}

/// Whole number of formula units closest to the molar mass.
pub fn nearest_multiple(molar_mass: f64, unit: f64) -> u64 {
    (molar_mass / unit).round().max(1.0) as u64
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub counts: Vec<u64>,
    /// Largest difference in percent by mass, in percentage points, from the percentages typed
    /// or from those scaled to a sum of 100, whichever is closer.
    pub deviation: f64,
    /// Agrees with every digit that was typed.
    pub exact: bool,
    /// From the percentages alone.
    composition: f64,
    /// The same without `SHARP`.
    cautious: f64,
    /// Factor for the molar mass.
    mass: f64,
    /// Share of the nearest multiple among all numbers of units.
    pub units_certainty: f64,
}

impl Candidate {
    pub fn atoms(&self) -> u64 {
        self.counts.iter().sum()
    }
}

pub struct Search {
    /// Within the tolerance or the rounding of the numbers typed, the best first.
    pub fitting: Vec<Candidate>,
    /// Outside the tolerance, the best first.
    pub others: Vec<Candidate>,
}

/// How plausible numbers of atoms are before looking at the percentages.
pub struct Prior {
    /// `ORGANIC` or `INORGANIC`.
    simplicity: f64,
    /// For molecules of nonmetals with C and H: whether each element forms an odd number of bonds.
    odd: Vec<bool>,
    /// The positions of C and H, if there is nothing else.
    hydrocarbon: Option<(usize, usize)>,
}

impl Prior {
    pub fn new(symbols: &[&str]) -> Self {
        let at = |symbol: &str| symbols.iter().position(|s| *s == symbol);
        let (Some(c), Some(h)) = (at("C"), at("H")) else {
            return Prior { simplicity: INORGANIC, odd: Vec::new(), hydrocarbon: None };
        };
        let odd: Option<Vec<bool>> = symbols
            .iter()
            .map(|s| match *s {
                "H" | "N" | "P" | "B" | "F" | "Cl" | "Br" | "I" => Some(true),
                "C" | "O" | "S" | "Se" | "Si" => Some(false),
                _ => None,
            })
            .collect();
        Prior { simplicity: ORGANIC, odd: odd.unwrap_or_default(), hydrocarbon: (symbols.len() == 2).then_some((c, h)) }
    }

    /// Whether a molecule of this many units has an odd number of bonds.
    fn is_unpaired(&self, counts: &[u64], units: u64) -> bool {
        let bonds: u64 = counts.iter().zip(&self.odd).filter(|(_, odd)| **odd).map(|(c, _)| c).sum();
        bonds * units % 2 == 1
    }

    /// Of the simplest molecule with this empirical formula, if the molar mass is unknown. The
    /// atoms with an odd number of bonds are even in number, so C4H9 can only be C8H18 or larger
    /// and is not simpler than C9H20. With a molar mass, that says how large the molecule is.
    fn weight(&self, counts: &[u64], mass_known: bool) -> f64 {
        let simple = |units: u64| -> f64 { counts.iter().map(|c| ((c * units) as f64).powf(-self.simplicity)).product() };
        if self.hydrocarbon.is_some_and(|(c, h)| counts[h] > 2 * counts[c] + 2) {
            return TOO_MUCH_HYDROGEN * simple(1);
        }
        if mass_known {
            return simple(1);
        }
        let odd = self.is_unpaired(counts, 1);
        let units = 1 + u64::from(odd);
        let alkane = self.hydrocarbon.filter(|(c, h)| counts[*h] * units == 2 * counts[*c] * units + 2);
        let unpaired = if odd { UNPAIRED * simple(1) } else { 0.0 };
        simple(units) + unpaired + alkane.map_or(0.0, |(c, _)| ALKANE * ((counts[c] * units) as f64).powf(-self.simplicity))
    }
}

/// `atoms` is so close to 0 that rounding it up to 1 would invent an atom, even if the
/// number typed is off by all of its rounding error.
fn is_absent(atoms: f64, rounding: f64) -> bool {
    atoms * (1.0 + rounding) < 0.5
}

/// To the two decimals that are shown.
pub fn tolerates(tolerance: f64, deviation: f64) -> bool {
    deviation < tolerance + 0.005
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn normal(x: f64, sigma: f64) -> f64 {
    (-0.5 * (x / sigma).powi(2)).exp() / (sigma * 2.507)
}

/// The atomic weight as school books round it: whole, but Cl 35.5 and Cu 63.5.
fn school_weight(weight: f64) -> f64 {
    if (0.4..=0.6).contains(&weight.fract()) { weight.floor() + 0.5 } else { weight.round() }
}

fn school_mass(elements: &[Element], counts: &[u64]) -> f64 {
    elements.iter().zip(counts).map(|(e, n)| school_weight(e.weight) * *n as f64).sum()
}

pub fn mass(elements: &[Element], counts: &[u64]) -> f64 {
    elements.iter().zip(counts).map(|(e, n)| e.weight * *n as f64).sum()
}

/// Percent by mass of each element in the formula.
pub fn percents(elements: &[Element], counts: &[u64]) -> Vec<f64> {
    let total = mass(elements, counts);
    elements.iter().zip(counts).map(|(e, n)| e.weight * *n as f64 / total * 100.0).collect()
}

/// What the numbers typed allow, in percentage points for each element.
struct Data<'a> {
    elements: &'a [Element],
    tolerance: f64,
    prior: &'a Prior,
    mass_known: bool,
    /// Rounding error of each percentage, including that of the sum.
    typed: Vec<f64>,
    sharp: Vec<f64>,
    /// The percentages add up to 100, so one of them says nothing new: the least exact.
    implied: usize,
    typed_share: f64,
}

impl<'a> Data<'a> {
    fn new(elements: &'a [Element], tolerance: f64, prior: &'a Prior, mass_known: bool) -> Self {
        let errors = |limit: f64| -> Vec<f64> {
            let own: Vec<f64> = elements.iter().map(|e| e.rounding.min(limit) * e.percent).collect();
            let all: f64 = own.iter().sum();
            elements.iter().zip(&own).map(|(e, h)| h + (all - 2.0 * h) * e.percent / 100.0).collect()
        };
        let typed = errors(f64::INFINITY);
        let implied = (1..typed.len()).fold(0, |worst, i| if typed[i] > typed[worst] { i } else { worst });
        // Who raises the tolerance says that the numbers are measured.
        let mut typed_share = (crate::DEFAULT_TOLERANCE / tolerance).min(1.0).powi(2);
        // Calculated percentages add up to 100, apart from the rounding, with any atomic
        // weights. Digits may also be cut off instead of rounded: twice the error.
        let sum: f64 = elements.iter().map(|e| e.entered).sum();
        let rounded: f64 = elements.iter().map(|e| e.rounding * e.entered).sum();
        if (sum - 100.0).abs() > rounded * 2.0 + 1e-9 {
            typed_share *= WRONG_SUM;
        }
        Data { elements, tolerance, prior, mass_known, sharp: errors(SHARP.1), typed, implied, typed_share }
    }

    fn candidate(&self, counts: Vec<u64>) -> Candidate {
        let of_formula = percents(self.elements, &counts);
        let compare = |percent: fn(&Element) -> f64| {
            let off: Vec<f64> = self.elements.iter().zip(&of_formula).map(|(e, p)| (p - percent(e)).abs()).collect();
            let deviation = off.iter().copied().fold(0.0, f64::max);
            (off, deviation)
        };
        // A sum of 99.5 can be an error in one element or in all of them.
        let (scaled, entered) = (compare(|e| e.percent), compare(|e| e.entered));
        let (off, deviation) = if entered.1 < scaled.1 { entered } else { scaled };
        let within = |off: &[f64], errors: &[f64], more: f64| {
            let mut density = 1.0;
            for (i, (d, e)) in off.iter().zip(errors).enumerate() {
                if *d > e + more {
                    return 0.0;
                }
                if i != self.implied {
                    density /= 2.0 * (e + more);
                }
            }
            density
        };
        let window = |errors: &[f64], more: f64| within(&off, errors, more);
        let school = {
            let total = school_mass(self.elements, &counts);
            let percents = self.elements.iter().zip(&counts).map(|(e, n)| school_weight(e.weight) * *n as f64 / total * 100.0);
            let off: Vec<f64> = self.elements.iter().zip(percents).map(|(e, p)| (p - e.percent).abs().min((p - e.entered).abs())).collect();
            SCHOOL * within(&off, &self.typed, TYPED[0].1)
        };
        let spread = |usual: f64| -> f64 {
            let each = off.iter().zip(&self.typed).enumerate();
            each.filter(|(i, _)| *i != self.implied).map(|(_, (d, e))| normal(*d, usual.hypot(e / 1.73))).product()
        };
        let exact = window(&self.typed, TYPED[1].1) > 0.0;
        let atoms: u64 = counts.iter().sum();
        let mut cautious = 0.0;
        if exact || tolerates(self.tolerance, deviation) {
            cautious = MEASURED * spread(self.tolerance / 2.0);
            for (share, more) in TYPED {
                cautious += self.typed_share * share * window(&self.typed, more);
            }
            cautious += self.typed_share * school;
        } else if deviation <= MAX_GROSS && atoms <= MAX_GROSS_ATOMS {
            cautious = GROSS.0 * spread(GROSS.1);
        }
        let sharp = SHARP.0 * self.typed_share * window(&self.sharp, TYPED[0].1);
        let prior = self.prior.weight(&counts, self.mass_known);
        Candidate { counts, deviation, exact, composition: prior * (cautious + sharp), cautious: prior * cautious, mass: 1.0, units_certainty: 1.0 }
    }
}

type Counts = [u16; crate::MAX_ELEMENTS];

/// Combinations of numbers of atoms near `atoms`, the most promising `MAX_PARTIAL` of them.
fn combinations(data: &Data, atoms: &[f64], reference: usize, n: u64) -> Vec<Vec<u64>> {
    let relative = |i: usize, points: f64| (points.hypot(data.typed[i]) / data.elements[i].percent).min(1.0);
    let mut partial: Vec<(f64, Counts)> = vec![(0.0, [0; crate::MAX_ELEMENTS])];
    for (i, x) in atoms.iter().enumerate() {
        let mut options: Vec<(f64, u64)> = Vec::new();
        if i == reference {
            options.push((0.0, n));
        } else {
            let nearest = x.round().clamp(1.0, 1e6) as u64;
            let limit = relative(i, data.tolerance.max(MAX_GROSS / 2.0)) + relative(reference, data.tolerance);
            let sigma = relative(i, data.tolerance / 2.0).hypot(relative(reference, data.tolerance / 2.0));
            for count in nearest.saturating_sub(SPREAD).max(1)..=(nearest + SPREAD).min(MAX_ATOMS) {
                let off = (count as f64 - x).abs() / count as f64;
                if count == nearest || off <= limit {
                    options.push((0.5 * (off / sigma).powi(2) + data.prior.simplicity * (count as f64).ln(), count));
                }
            }
        }
        let mut next = Vec::with_capacity(partial.len() * options.len());
        for (cost, counts) in &partial {
            for (more, count) in &options {
                let mut counts = *counts;
                counts[i] = *count as u16;
                next.push((cost + more, counts));
            }
        }
        if next.len() > MAX_PARTIAL {
            next.select_nth_unstable_by(MAX_PARTIAL, |a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            next.truncate(MAX_PARTIAL);
        }
        partial = next;
    }
    partial.into_iter().map(|(_, counts)| counts[..atoms.len()].iter().map(|c| *c as u64).collect()).collect()
}

/// `tolerance` in percentage points.
pub fn search(elements: &[Element], tolerance: f64, molar_mass: Option<&MolarMass>, prior: &Prior) -> Search {
    let data = Data::new(elements, tolerance, prior, molar_mass.is_some());
    let moles: Vec<f64> = elements.iter().map(|e| e.percent / e.weight).collect();
    // The element known best sets the scale, the most abundant one if there are several.
    let error = |i: usize| (data.typed[i] + tolerance / 2.0) / elements[i].percent;
    let better = |a: usize, b: usize| (error(a), -moles[a]) < (error(b), -moles[b]);
    let reference = (1..elements.len()).fold(0, |best, i| if better(i, best) { i } else { best });
    let mut found = Search { fitting: Vec::new(), others: Vec::new() };
    for n in 1..=MAX_ATOMS {
        let scale = n as f64 / moles[reference];
        let atoms: Vec<f64> = moles.iter().map(|m| scale * m).collect();
        // The errors allowed cannot halve the number of atoms.
        if atoms.iter().sum::<f64>() > 2.0 * MAX_ATOMS as f64 {
            break;
        }
        if elements.iter().zip(&atoms).any(|(e, x)| is_absent(*x, e.rounding)) {
            continue;
        }
        for counts in combinations(&data, &atoms, reference, n) {
            if counts.iter().sum::<u64>() > MAX_ATOMS || counts.iter().fold(0, |a, b| gcd(a, *b)) != 1 {
                continue;
            }
            let mut c = data.candidate(counts);
            if let Some(m) = molar_mass {
                let unit = mass(elements, &c.counts);
                let school = school_mass(elements, &c.counts);
                let k = nearest_multiple(m.value, unit);
                let pairs = |k: u64| if prior.is_unpaired(&c.counts, k) { UNPAIRED_MOLECULE } else { 1.0 };
                let weight = |k: u64| if k == 0 { 0.0 } else { m.weight(unit * k as f64, school * k as f64) * pairs(k) / k as f64 };
                let all = weight(k - 1) + weight(k) + weight(k + 1);
                c.units_certainty = if all > 0.0 { weight(k) / all } else { 0.0 };
                c.mass = WRONG_MASS / m.value + all;
            }
            let fits = c.exact || tolerates(tolerance, c.deviation);
            if fits { &mut found.fitting } else { &mut found.others }.push(c);
        }
    }
    let weight = |c: &Candidate| c.composition * c.mass;
    for list in [&mut found.fitting, &mut found.others] {
        list.sort_by(|a, b| weight(b).total_cmp(&weight(a)).then(a.atoms().cmp(&b.atoms())));
    }
    found
}

impl Search {
    fn share(&self, of: f64, weight: impl Fn(&Candidate) -> f64) -> f64 {
        let all: f64 = self.fitting.iter().chain(&self.others).map(weight).sum();
        if all > 0.0 { of / all } else { 0.0 }
    }

    /// Share of the best formula in the weight of all.
    pub fn support(&self, c: &Candidate) -> f64 {
        self.share(c.composition * c.mass, |c| c.composition * c.mass)
    }

    /// The same, without taking the numbers as more exact than typed.
    pub fn certainty(&self, c: &Candidate) -> f64 {
        self.support(c).min(self.share(c.cautious * c.mass, |c| c.cautious * c.mass))
    }

    /// Another formula would be better if the numbers were not more exact than typed.
    pub fn needs_more_digits(&self, c: &Candidate) -> bool {
        self.fitting.iter().any(|o| o.cautious * o.mass > c.cautious * c.mass)
    }

    /// Share without the molar mass.
    pub fn composition_share(&self, c: &Candidate) -> f64 {
        self.share(c.composition, |c| c.composition)
    }

    /// The best formulas without the molar mass.
    pub fn from_composition(&self) -> Vec<&Candidate> {
        let mut out: Vec<&Candidate> = self.fitting.iter().collect();
        out.sort_by(|a, b| b.composition.total_cmp(&a.composition));
        out
    }

    /// Other formulas whose weight is at least `least` of that of `best`, the heaviest first.
    pub fn rivals(&self, best: &Candidate, least: f64) -> Vec<&Candidate> {
        let weight = |c: &Candidate| c.composition * c.mass;
        let least = weight(best) * least;
        let mut out: Vec<&Candidate> = self.fitting.iter().chain(&self.others).filter(|c| weight(c) >= least && c.counts != best.counts).collect();
        out.sort_by(|a, b| weight(b).total_cmp(&weight(a)));
        out
    }
}
