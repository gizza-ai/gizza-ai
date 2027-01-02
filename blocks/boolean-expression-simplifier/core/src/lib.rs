//! The simplest sum of products and product of sums of a boolean function.
mod cover;
mod input;
mod primes;
mod render;
#[cfg(test)]
mod tests;

use cover::cheapest;
pub use gizza_ai_truth_table_generator_core::{MAX_BRACKETS, MAX_CHARS, MAX_NAME, MAX_VARIABLES};
use primes::{prime_implicants, Cube};
pub use render::report;

/// Row numbers from 0 to 1,023 with separators take about 5,000 characters.
pub const MAX_LIST_CHARS: usize = 8000;
/// Forms of equal cost that are listed, with the first one.
pub const MAX_FORMS: usize = 10;
/// The other forms stop at this many characters together.
const MAX_FORMS_CHARS: usize = 4000;
pub const MAX_PRIMES: usize = 100;
pub const MAX_MAP_VARIABLES: usize = 4;

/// The settings as text, as every surface passes them. Empty means default.
#[derive(Debug, Clone, Copy, Default)]
pub struct Options<'a> {
    pub variables: &'a str,
    pub dont_cares: &'a str,
    /// Read AB as A AND B.
    pub single_letters: bool,
    pub notation: &'a str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Form {
    pub expression: String,
    /// Products of the sum, or sums of the product. 0 for a constant.
    pub terms: usize,
    pub literals: usize,
    /// No form of this kind has fewer terms, or as many terms and fewer literals.
    pub proven_minimal: bool,
    /// What is known if it is not proven.
    pub at_least_terms: usize,
    pub other_minimal_forms: Vec<String>,
    /// There is no other form of the same cost than those listed.
    pub all_listed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Prime {
    pub term: String,
    /// 1, 0 and - per variable.
    pub pattern: String,
    pub rows: Vec<usize>,
    pub essential: bool,
    /// Covers no row that must be 1.
    pub only_dont_cares: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Simplified {
    pub read_as: String,
    pub variables: Vec<String>,
    /// tautology, contradiction or contingency.
    pub kind: &'static str,
    pub sop: Form,
    pub pos: Form,
    pub prime_count: usize,
    pub essential_count: usize,
    /// Essential ones first; at most MAX_PRIMES.
    pub primes: Vec<Prime>,
    /// For 2 to 4 variables.
    pub karnaugh_map: Option<String>,
    pub minterms: Vec<usize>,
    pub dont_cares: Vec<usize>,
    pub notes: Vec<String>,
}

pub(crate) fn list(rows: &[usize]) -> String {
    rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")
}

fn positions(flags: &[bool]) -> Vec<usize> {
    (0..flags.len()).filter(|&i| flags[i]).collect()
}

/// The cheapest forms of the rows `target`, with their prime implicants.
fn minimize(target: &[bool], free: &[bool], n: usize) -> (Vec<Cube>, cover::Covers) {
    let on: Vec<bool> = target.iter().zip(free).map(|(a, b)| *a || *b).collect();
    let primes = prime_implicants(n, &on);
    let columns: Vec<(Vec<usize>, usize)> = primes.iter().map(|p| (p.rows(), p.literals(n))).collect();
    let covers = cheapest(&positions(target), &columns, MAX_FORMS);
    (primes, covers)
}

fn form(primes: &[Cube], covers: &cover::Covers, n: usize, write: impl Fn(&[Cube]) -> String) -> Form {
    let cubes = |cover: &[usize]| cover.iter().map(|&i| primes[i]).collect::<Vec<_>>();
    let first = cubes(&covers.covers[0]);
    let literals: usize = first.iter().map(|c| c.literals(n)).sum();
    let mut others = Vec::new();
    let mut size = 0;
    for cover in &covers.covers[1..] {
        let text = write(&cubes(cover));
        size += text.chars().count();
        if size > MAX_FORMS_CHARS {
            break;
        }
        others.push(text);
    }
    Form {
        expression: write(&first),
        terms: if literals == 0 { 0 } else { first.len() },
        literals,
        proven_minimal: covers.proven,
        at_least_terms: if literals == 0 { 0 } else { covers.at_least },
        all_listed: covers.complete && others.len() + 1 == covers.covers.len(),
        other_minimal_forms: others,
    }
}

pub fn simplify(expression: &str, options: &Options) -> Result<Simplified, String> {
    let notation = render::Notation::parse(options.notation)?;
    let f = input::read(expression, options)?;
    let n = f.variables.len();
    let style = render::Style { notation, variables: &f.variables };
    let zeros: Vec<bool> = f.ones.iter().zip(&f.dont_care).map(|(a, b)| !a && !b).collect();

    let (primes, sums) = minimize(&f.ones, &f.dont_care, n);
    let (factors, products) = minimize(&zeros, &f.dont_care, n);
    let sop = form(&primes, &sums, n, |cubes| style.sum_of_products(cubes));
    let pos = form(&factors, &products, n, |cubes| style.product_of_sums(cubes));

    let minterms = positions(&f.ones);
    let dont_cares = positions(&f.dont_care);
    let mut times = vec![0u8; 1 << n];
    for p in &primes {
        p.rows().iter().for_each(|&r| times[r] = (times[r] + 1).min(2));
    }
    let mut table: Vec<Prime> = primes
        .iter()
        .map(|p| {
            let rows = p.rows();
            Prime {
                term: style.product(*p),
                pattern: p.pattern(n),
                essential: rows.iter().any(|&r| f.ones[r] && times[r] == 1),
                only_dont_cares: !rows.iter().any(|&r| f.ones[r]),
                rows,
            }
        })
        .collect();
    table.sort_by_key(|p| (!p.essential, p.only_dont_cares));

    let kind = match (minterms.is_empty(), zeros.contains(&true)) {
        (false, false) => "tautology",
        (true, _) => "contradiction",
        _ => "contingency",
    };
    let mut notes = f.notes;
    if kind != "contingency" && !dont_cares.is_empty() {
        notes.push(format!("Always {} on every row that is not a don't-care.", if kind == "tautology" { 1 } else { 0 }));
    }
    let used = |cubes: &[Cube], covers: &cover::Covers| covers.covers[0].iter().fold(0, |bits, &i| bits | !cubes[i].free);
    let bits = used(&primes, &sums) | used(&factors, &products);
    let unused: Vec<&str> = (0..n).filter(|i| bits >> (n - 1 - i) & 1 == 0).map(|i| f.variables[i].as_str()).collect();
    if kind == "contingency" && !unused.is_empty() {
        notes.push(format!("Not needed in the result: {}.", unused.join(", ")));
    }
    let value = |cubes: &[Cube], cover: &[usize], row: usize| cover.iter().any(|&i| cubes[i].covers(row));
    if dont_cares.iter().any(|&r| value(&primes, &sums.covers[0], r) == value(&factors, &products.covers[0], r)) {
        notes.push("The two forms differ on some don't-care rows. They agree on all other rows.".into());
    }
    if [" XOR ", " XNOR ", " IFF ", "⊕", "⊙", "↔"].iter().any(|s| f.read_as.contains(s)) && sop.terms > 1 {
        notes.push("XOR has no short form with only AND, OR and NOT. A circuit with XOR gates can be smaller.".into());
    }
    for (name, form) in [("sum of products", &sop), ("product of sums", &pos)] {
        if !form.proven_minimal {
            notes.push(format!(
                "The {name} is correct, but the search for the minimum was stopped. A form with {} could exist, but none with fewer than {} terms.",
                if form.at_least_terms < form.terms { "fewer terms" } else { "as many terms and fewer literals" },
                form.at_least_terms
            ));
        }
    }

    Ok(Simplified {
        kind,
        karnaugh_map: (2..=MAX_MAP_VARIABLES).contains(&n).then(|| render::karnaugh_map(&f.variables, &f.ones, &f.dont_care)),
        read_as: f.read_as,
        sop,
        pos,
        prime_count: table.len(),
        essential_count: table.iter().filter(|p| p.essential).count(),
        primes: table.into_iter().take(MAX_PRIMES).collect(),
        variables: f.variables,
        minterms,
        dont_cares,
        notes,
    })
}
