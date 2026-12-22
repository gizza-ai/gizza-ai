//! Punnett squares: the offspring of two genotypes, with genotype and phenotype
//! ratios. Every count is a whole number of squares, so all results are exact.
mod parse;
mod render;
mod traits;
#[cfg(test)]
mod tests;

pub use parse::{Key, Locus};
use std::collections::BTreeMap;
use std::fmt;

pub const MAX_GENES: usize = 4;
pub const MAX_GENOTYPE_CHARS: usize = 100;
pub const MAX_TRAITS_CHARS: usize = 1000;
pub const MAX_TRAIT_NAME: usize = 40;

/// One allele: "a", "XH" (base X, mark H), "IA", "i", or the Y chromosome.
/// The order puts the dominant (capital) allele first.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Allele {
    pub base: String,
    pub mark: Option<char>,
    /// The Y chromosome, not an allele of a gene called Y.
    is_y: bool,
}

impl fmt::Display for Allele {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.base)?;
        self.mark.map_or(Ok(()), |m| write!(f, "{m}"))
    }
}

impl Allele {
    fn new(base: impl Into<String>, mark: Option<char>) -> Self {
        Allele { base: base.into(), mark, is_y: false }
    }
    fn y_chromosome() -> Self {
        Allele { base: "Y".into(), mark: None, is_y: true }
    }
    fn is_recessive(&self) -> bool {
        self.mark.or(self.base.chars().next()).is_some_and(|c| c.is_ascii_lowercase())
    }
}

/// The two alleles of one gene, dominant first.
pub type Pair = [Allele; 2];

pub(crate) fn pair_name(p: &Pair) -> String {
    format!("{}{}", p[0], p[1])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dominance {
    Auto,
    Complete,
    Incomplete,
    Codominant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Text,
    Markdown,
    Csv,
}

/// How the alleles of a gene show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shows {
    /// A hides a.
    Dominant,
    /// A mixed genotype looks different from both others.
    Mixed,
    /// IA and IB both show and hide i.
    Abo,
}

#[derive(Clone, Debug)]
pub(crate) struct Gene {
    key: Key,
    shows: Shows,
    parents: [Pair; 2],
    /// Names from `traits` for a genotype.
    named_pairs: BTreeMap<Pair, String>,
    /// Names from `traits` for an allele on the X chromosome.
    named_alleles: BTreeMap<Allele, String>,
}

impl Gene {
    fn is_x(&self) -> bool {
        self.key == Key::X
    }

    /// The name of what shows, and whether that is the recessive trait.
    fn phenotype(&self, p: &Pair) -> (String, bool) {
        let [a, b] = p;
        if self.shows == Shows::Abo {
            let group = match (a.mark, b.mark) {
                (Some('A'), Some('B')) => "AB",
                (Some('A'), _) => "A",
                (Some(_), _) => "B",
                _ => "O",
            };
            return (format!("blood group {group}"), false);
        }
        let recessive = self.shows == Shows::Dominant && a.is_recessive();
        let named = self.named_pairs.get(p).or_else(|| {
            let hidden = self.shows == Shows::Dominant && !b.is_y;
            let pure = [a.clone(), a.clone()];
            let one = a == b || b.is_y || hidden;
            one.then(|| self.named_alleles.get(a).or_else(|| if b.is_y { None } else { self.named_pairs.get(&pure) }))?
        });
        let name = named.cloned().unwrap_or_else(|| {
            if self.shows == Shows::Dominant && !recessive && !b.is_y && !self.named_mixed() {
                format!("{a}{}_", if self.is_x() { "X" } else { "" })
            } else {
                pair_name(p)
            }
        });
        (name, recessive)
    }

    /// A mixed genotype was given its own name, so it does not look like AA.
    fn named_mixed(&self) -> bool {
        self.named_pairs.keys().any(|[a, b]| a != b && !b.is_y)
    }
}

pub type Genotype = Vec<Pair>;

/// Offspring that are the same in genotype or in phenotype.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Class {
    pub name: String,
    pub count: usize,
}

#[derive(Debug)]
pub struct Cross {
    genes: Vec<Gene>,
    /// The gametes of parent 1 (top) and parent 2 (side).
    gametes: [Vec<Vec<Allele>>; 2],
    /// One row per gamete of parent 2: genotype and index in `phenotypes`.
    cells: Vec<Vec<(Genotype, usize)>>,
    pub genotypes: Vec<Class>,
    pub phenotypes: Vec<Class>,
    /// Number of squares.
    pub total: usize,
    pub notes: Vec<String>,
}

/// "9:3:3:1", without common factors.
pub fn ratio(classes: &[Class]) -> String {
    let gcd = classes.iter().fold(0, |mut a, c| {
        let mut b = c.count;
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    });
    classes.iter().map(|c| (c.count / gcd.max(1)).to_string()).collect::<Vec<_>>().join(":")
}

/// An exact percentage. The total is a power of 2 up to 256, so 6 decimals are enough.
pub fn percent(count: usize, total: usize) -> String {
    // u64, because usize has 32 bits in WebAssembly.
    let millionths = count as u64 * 100_000_000 / total as u64;
    let text = format!("{}.{:06}", millionths / 1_000_000, millionths % 1_000_000);
    text.trim_end_matches('0').trim_end_matches('.').to_string() + "%"
}

pub fn dominance(text: &str) -> Result<Dominance, String> {
    Ok(match text.trim().to_ascii_lowercase().as_str() {
        "" | "auto" => Dominance::Auto,
        "complete" => Dominance::Complete,
        "incomplete" => Dominance::Incomplete,
        "codominant" => Dominance::Codominant,
        _ => return Err("dominance must be auto, complete, incomplete or codominant.".into()),
    })
}

pub fn format(text: &str) -> Result<Format, String> {
    Ok(match text.trim().to_ascii_lowercase().as_str() {
        "" | "text" => Format::Text,
        "markdown" => Format::Markdown,
        "csv" => Format::Csv,
        _ => return Err("format must be text, markdown or csv.".into()),
    })
}

fn shows(a: &Locus, b: &Locus, dominance: Dominance) -> Result<Shows, String> {
    let marks: Vec<char> = a.alleles.iter().chain(&b.alleles).filter_map(|x| x.mark).collect();
    let both_show = match &a.key {
        Key::Abo => return Ok(Shows::Abo),
        Key::Letter(_) => false,
        Key::Marked(_) => true,
        Key::X if marks.iter().all(|m| m.eq_ignore_ascii_case(&marks[0])) => false,
        Key::X if marks.iter().all(char::is_ascii_uppercase) => true,
        Key::X => {
            return Err("The alleles on the X chromosome do not match. Use the same letter for both parents, with a capital for the dominant allele, such as XHXh and XhY.".into())
        }
    };
    match dominance {
        Dominance::Complete if both_show => {
            let names: Vec<String> = a.alleles.iter().map(|x| x.to_string()).collect();
            let example = if a.key == Key::X { "XHXh" } else { "Rr" };
            Err(format!(
                "dominance is complete, but {} does not say which allele is dominant. Write the gene as {example}, or set dominance to auto.",
                names.concat()
            ))
        }
        Dominance::Auto | Dominance::Complete if !both_show => Ok(Shows::Dominant),
        _ => Ok(Shows::Mixed),
    }
}

/// Crosses two genotypes. `traits` names the phenotypes; empty text is fine.
pub fn cross(parent1: &str, parent2: &str, dominance: Dominance, traits: &str) -> Result<Cross, String> {
    let (a, b) = parse::match_parents(parse::genotype("parent1", parent1)?, parse::genotype("parent2", parent2)?)?;
    let mut genes = Vec::new();
    for (a, b) in a.into_iter().zip(b) {
        if a.key == Key::X && a.alleles[1].is_y == b.alleles[1].is_y {
            let sex = if a.alleles[1].is_y { "male" } else { "female" };
            return Err(format!("Both parents are {sex}. For a gene on the X chromosome one parent needs two X, such as XHXh, and the other one X and one Y, such as XHY."));
        }
        genes.push(Gene {
            shows: shows(&a, &b, dominance)?,
            key: a.key,
            parents: [a.alleles, b.alleles],
            named_pairs: BTreeMap::new(),
            named_alleles: BTreeMap::new(),
        });
    }
    traits::apply(traits, &mut genes, dominance)?;
    Ok(build(genes))
}

fn build(genes: Vec<Gene>) -> Cross {
    // The first gene changes slowest: AB, Ab, aB, ab.
    let n = genes.len();
    let gametes = [0, 1].map(|parent| {
        (0..1usize << n)
            .map(|g| genes.iter().enumerate().map(|(i, gene)| gene.parents[parent][g >> (n - 1 - i) & 1].clone()).collect())
            .collect::<Vec<Vec<Allele>>>()
    });
    let mut offspring: Vec<Vec<Genotype>> = Vec::new();
    for side in &gametes[1] {
        let row = gametes[0].iter().map(|top| {
            let join = |(a, b): (&Allele, &Allele)| if b < a { [b.clone(), a.clone()] } else { [a.clone(), b.clone()] };
            top.iter().zip(side).map(join).collect()
        });
        offspring.push(row.collect());
    }

    let is_male = |g: &Genotype| genes.iter().zip(g).any(|(gene, p)| gene.is_x() && p[1].is_y);
    let mut counts: BTreeMap<(bool, &Genotype), usize> = BTreeMap::new();
    for g in offspring.iter().flatten() {
        *counts.entry((is_male(g), g)).or_default() += 1;
    }

    // Phenotypes: females first, then by number of recessive traits, then in the
    // order of the genotypes. That gives 9:3:3:1 and 27:9:9:9:3:3:3:1.
    let has_x = genes.iter().any(Gene::is_x);
    let named = genes.iter().any(|g| !g.named_pairs.is_empty() || !g.named_alleles.is_empty());
    let phenotype = |g: &Genotype| {
        let parts: Vec<(String, bool)> = genes.iter().zip(g).map(|(gene, p)| gene.phenotype(p)).collect();
        let recessive = parts.iter().filter(|p| p.1).count();
        let name = parts.into_iter().map(|p| p.0).collect::<Vec<_>>().join(if named { ", " } else { " " });
        let sex = if !has_x { "" } else if is_male(g) { "male, " } else { "female, " };
        (format!("{sex}{name}"), recessive)
    };
    let mut classes: Vec<(bool, usize, Class)> = Vec::new();
    for ((male, g), count) in &counts {
        let (name, recessive) = phenotype(g);
        match classes.iter_mut().find(|c| c.2.name == name) {
            Some(c) => c.2.count += count,
            None => classes.push((*male, recessive, Class { name, count: *count })),
        }
    }
    classes.sort_by_key(|c| (c.0, c.1));
    let phenotypes: Vec<Class> = classes.into_iter().map(|c| c.2).collect();
    let genotypes = counts.iter().map(|((_, g), count)| Class { name: render::genotype(g, &genes), count: *count }).collect();

    let notes = notes(&genes);
    let cells = offspring
        .iter()
        .map(|row| {
            let index = |g: &Genotype| phenotypes.iter().position(|c| c.name == phenotype(g).0).unwrap_or(0);
            row.iter().map(|g| (g.clone(), index(g))).collect()
        })
        .collect();
    Cross { total: 1 << (2 * n), gametes, cells, genotypes, phenotypes, notes, genes }
}

fn notes(genes: &[Gene]) -> Vec<String> {
    let mut notes = Vec::new();
    for gene in genes {
        // The mixed genotype of this gene, with a capital and a small letter.
        let mut alleles: Vec<&Allele> = gene.parents.iter().flatten().filter(|a| gene.shows != Shows::Abo && !a.is_y).collect();
        alleles.sort();
        alleles.dedup();
        match gene.shows {
            Shows::Dominant if !alleles[0].is_recessive() && !gene.named_mixed() => {
                let top = alleles[0];
                let base = if top.mark.is_some() { top.base.clone() } else { top.base.to_ascii_lowercase() };
                let small = Allele::new(base, top.mark.map(|m| m.to_ascii_lowercase()));
                let named = !gene.named_alleles.is_empty() || !gene.named_pairs.is_empty();
                let short = if named { String::new() } else { format!(" ({top}{}_)", if gene.is_x() { "X" } else { "" }) };
                notes.push(format!("{top} is dominant over {small}, so {top}{top} and {top}{small} look the same{short}."));
            }
            Shows::Mixed if alleles.len() > 1 => {
                let names: Vec<String> = alleles.iter().map(|a| a.to_string()).collect();
                notes.push(format!("No allele of {} hides another, so {}{} has its own phenotype.", names.join(", "), names[0], names[1]));
            }
            _ => {}
        }
    }
    if genes.len() > 1 {
        notes.push("The genes are assumed to be inherited independently. Genes close together on one chromosome give other ratios.".into());
    }
    notes
}

impl Cross {
    pub fn has_x(&self) -> bool {
        self.genes.iter().any(Gene::is_x)
    }
}
