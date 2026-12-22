//! Reads genotypes such as "AaBb", "XHXh", "IAi" and "CRCW".
use crate::{Allele, MAX_GENES, MAX_GENOTYPE_CHARS};

/// Reading stops here, so that long input is not searched for ever.
const MAX_READ: usize = 8;

/// What two genotypes must share to be the same gene.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Key {
    /// One letter: Aa.
    Letter(char),
    /// On the X chromosome: XHXh, XHY.
    X,
    /// A letter with an allele letter: CRCW, HbAHbS.
    Marked(String),
    /// Blood group: IA, IB, i.
    Abo,
}

impl Key {
    pub fn name(&self) -> String {
        match self {
            Key::Letter(c) => c.to_string(),
            Key::X => "X".into(),
            Key::Marked(base) => base.clone(),
            Key::Abo => "I (ABO blood group)".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locus {
    pub key: Key,
    pub alleles: [Allele; 2],
}

fn locus(key: Key, a: Allele, b: Allele) -> Locus {
    let alleles = if b < a { [b, a] } else { [a, b] };
    Locus { key, alleles }
}

/// A letter, and whether it was written as a superscript (^H or ᴴ).
type Letter = (char, bool);

fn superscript(c: char) -> Option<char> {
    const UPPER: &str = "ᴬᴮꟲᴰᴱꟳᴳᴴᴵᴶᴷᴸᴹᴺᴼᴾꟴᴿ\u{0}ᵀᵁⱽᵂ";
    const LOWER: &str = "ᵃᵇᶜᵈᵉᶠᵍʰⁱʲᵏˡᵐⁿᵒᵖ\u{0}ʳˢᵗᵘᵛʷˣʸᶻ";
    if c.is_ascii() {
        return None;
    }
    // \0 stands for letters without a superscript character.
    let at = |list: &str, first: u8| list.chars().position(|s| s == c).map(|i| (first + i as u8) as char);
    at(UPPER, b'A').or_else(|| at(LOWER, b'a'))
}

/// Superscript letters written as ^ and a letter.
pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match superscript(c) {
            Some(s) => out.extend(['^', s]),
            None => out.push(c),
        }
    }
    out
}

fn letters(field: &str, text: &str) -> Result<Vec<Letter>, String> {
    let mut out = Vec::new();
    let mut raised = false;
    for c in plain(text).chars() {
        match c {
            '^' => raised = true,
            c if c.is_ascii_alphabetic() => {
                out.push((c, raised));
                raised = false;
            }
            c if c.is_whitespace() || matches!(c, ',' | ';' | '/' | '|' | '{' | '}') => {}
            '+' => {
                return Err(format!(
                    "{field}: + for the wild type is not supported. Use a capital letter for the dominant allele and the same small letter for the other one, such as Ww or XWXw."
                ))
            }
            '×' | '*' => return Err(one_parent(field)),
            c => {
                return Err(format!(
                    "{field}: \"{}\" is not expected. Write the genotype with the letters A to Z, such as Aa, AaBb, XHXh, IAi or CRCW.",
                    c.escape_debug()
                ))
            }
        }
    }
    Ok(out)
}

fn one_parent(field: &str) -> String {
    format!("{field} must be one genotype, such as AaBb. Put the other parent in the other field.")
}

// Each reader returns the gene that starts at the first letter and its length.

fn letter_pair(s: &[Letter]) -> Option<(Locus, usize)> {
    let [(a, false), (b, false), ..] = *s else { return None };
    let allele = |c: char| Allele::new(c.to_string(), None);
    a.eq_ignore_ascii_case(&b).then(|| (locus(Key::Letter(a.to_ascii_uppercase()), allele(a), allele(b)), 2))
}

fn blood_allele(s: &[Letter]) -> Option<(Allele, usize)> {
    match *s {
        [('I', false), (m @ ('A' | 'B'), _), ..] => Some((Allele::new("I", Some(m)), 2)),
        // Some books write IO for i.
        [('I', false), ('O', _), ..] => Some((Allele::new("i", None), 2)),
        [('i', false), ..] => Some((Allele::new("i", None), 1)),
        _ => None,
    }
}

fn blood_group(s: &[Letter]) -> Option<(Locus, usize)> {
    let (a, n) = blood_allele(s)?;
    let (b, m) = blood_allele(&s[n..])?;
    // "ii" can be any gene; `match_parents` decides.
    (n + m > 2).then(|| (locus(Key::Abo, a, b), n + m))
}

fn same_letter(a: char, b: char) -> bool {
    a.eq_ignore_ascii_case(&b)
}

fn x_linked(s: &[Letter]) -> Option<(Locus, usize)> {
    let allele = |m: char| Allele::new("X", Some(m));
    let ok = |m: char| !matches!(m, 'X' | 'x' | 'Y' | 'y');
    match *s {
        [('X', false), (m, _), ('Y', false), ..] if ok(m) => {
            Some((locus(Key::X, allele(m), Allele::y_chromosome()), 3))
        }
        [('X', false), (m, _), ('X', false), (n, _), ..]
            if ok(m) && ok(n) && (same_letter(m, n) || (m.is_ascii_uppercase() && n.is_ascii_uppercase())) =>
        {
            Some((locus(Key::X, allele(m), allele(n)), 4))
        }
        _ => None,
    }
}

/// CRCW, or HbAHbS with a base of two letters.
fn marked(s: &[Letter], base_len: usize) -> Option<(Locus, usize)> {
    let size = base_len + 1;
    let (first, second) = (s.get(..size)?, s.get(size..2 * size)?);
    let base = &first[..base_len];
    let mark = |half: &[Letter]| Some(half[base_len].0).filter(|c| c.is_ascii_uppercase() && *c != base[0].0);
    let good = base == &second[..base_len]
        && base.iter().all(|l| !l.1)
        && base[0].0.is_ascii_uppercase()
        && base[0].0 != 'X'
        && base[1..].iter().all(|l| l.0.is_ascii_lowercase() && !same_letter(l.0, base[0].0));
    if !good {
        return None;
    }
    let (m, n) = (mark(first)?, mark(second)?);
    let base: String = base.iter().map(|l| l.0).collect();
    if base == "I" && [m, n].iter().all(|c| matches!(c, 'A' | 'B' | 'O')) {
        return None;
    }
    let allele = |c| Allele::new(base.clone(), Some(c));
    Some((locus(Key::Marked(base.clone()), allele(m), allele(n)), 2 * size))
}

#[derive(Default)]
struct Search {
    found: Vec<Vec<Locus>>,
    too_many: bool,
}

fn search(rest: &[Letter], so_far: &mut Vec<Locus>, out: &mut Search) {
    if rest.is_empty() {
        if !out.found.contains(so_far) {
            out.found.push(so_far.clone());
        }
        return;
    }
    if so_far.len() == MAX_READ {
        out.too_many = true;
        return;
    }
    for (gene, used) in
        [letter_pair(rest), blood_group(rest), x_linked(rest), marked(rest, 1), marked(rest, 2)].into_iter().flatten()
    {
        so_far.push(gene);
        search(&rest[used..], so_far, out);
        so_far.pop();
    }
}

pub fn genotype(field: &str, text: &str) -> Result<Vec<Locus>, String> {
    if text.chars().count() > MAX_GENOTYPE_CHARS {
        return Err(format!("{field} is longer than {MAX_GENOTYPE_CHARS} characters. Write one genotype, such as AaBb."));
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.windows(3).any(|w| matches!(w[1], "x" | "X") && w[0].len() > 1 && w[2].len() > 1) {
        return Err(one_parent(field));
    }
    let letters = letters(field, text)?;
    if letters.is_empty() {
        return Err(format!("{field} is empty. Write a genotype, such as Aa, AaBb, XHXh or IAi."));
    }
    let mut out = Search::default();
    search(&letters, &mut Vec::new(), &mut out);
    let twice = |genes: &Vec<Locus>| {
        genes.iter().enumerate().find(|(i, g)| genes[..*i].iter().any(|h| h.key == g.key)).map(|(_, g)| g.key.clone())
    };
    let (mut good, bad): (Vec<_>, Vec<_>) = out.found.into_iter().partition(|genes| twice(genes).is_none());
    if good.len() > 1 {
        let ways: Vec<String> =
            good.iter().map(|genes| genes.iter().map(|g| g.alleles[0].to_string() + &g.alleles[1].to_string()).collect::<Vec<_>>().join(" ")).collect();
        return Err(format!("{field} can be read as {}. Use other letters for one of the genes.", ways.join(" or as ")));
    }
    match good.pop() {
        Some(genes) if genes.len() > MAX_GENES => Err(too_many(field)),
        Some(genes) => Ok(genes),
        None if out.too_many => Err(too_many(field)),
        None => Err(match bad.first().and_then(twice) {
            Some(Key::X) => format!("{field} has two genes on the X chromosome. They are inherited together, which this tool does not calculate. Use one X-linked gene."),
            Some(key) => format!("{field} has gene {} more than once. Each parent has two alleles per gene, such as Aa.", key.name()),
            None => explain(field, &letters),
        }),
    }
}

fn too_many(field: &str) -> String {
    format!("{field} has more than {MAX_GENES} genes. Use at most {MAX_GENES}, such as AaBbCcDd.")
}

/// No reading fits: say what to write instead.
fn explain(field: &str, letters: &[Letter]) -> String {
    let text: String = letters.iter().map(|l| l.0).collect();
    let start = format!("{field}: \"{text}\" cannot be read as a genotype.");
    let mut sorted: Vec<char> = text.chars().collect();
    sorted.sort_by_key(|c| (c.to_ascii_uppercase(), *c));
    let paired = sorted.len() % 2 == 0
        && sorted.chunks(2).all(|p| same_letter(p[0], p[1]))
        && sorted.chunks(2).zip(sorted.chunks(2).skip(1)).all(|(p, q)| !same_letter(p[0], q[0]));
    let small_x = text.starts_with('x') && matches!(text.chars().nth(2), Some('x' | 'X' | 'y' | 'Y'));
    let advice = if text.starts_with('X') || text == "Y" || small_x {
        "For a gene on the X chromosome, give every X an allele letter: XHXH, XHXh or XhXh for the mother, XHY or XhY for the father. Use capital X and Y, and the same letter in both cases, such as H and h.".into()
    } else if letters.len() == 1 {
        format!("It has one allele, and a parent has two. Write for example {0}{0} or {0}{1}. For blood group A write IAIA or IAi, and for O write ii.", text.to_ascii_uppercase(), text.to_ascii_lowercase())
    } else if matches!(text.as_str(), "AB" | "BA" | "AO" | "OA" | "BO" | "OB") {
        "For blood groups write IAIB for AB, IAi for AO and IBi for BO, and ii for OO.".into()
    } else if paired {
        let fixed: String = sorted.into_iter().collect();
        format!("Write the two alleles of each gene next to each other: {fixed}.")
    } else if text.len() == 2 && text.chars().all(|c| c.is_ascii_uppercase()) {
        format!("For two alleles that both show, write one gene letter before each: C{}C{}.", &text[..1], &text[1..])
    } else {
        "Give each gene two alleles, with the same letter: AA, Aa or aa. For several genes write AaBb. Other forms: XHXh and XHY for a gene on the X chromosome, IAi, IBi, IAIB or ii for ABO blood groups, CRCW for alleles that both show.".into()
    };
    format!("{start} {advice}")
}

/// Puts the genes of the second parent in the order of the first.
pub fn match_parents(mut a: Vec<Locus>, mut b: Vec<Locus>) -> Result<(Vec<Locus>, Vec<Locus>), String> {
    // "ii" is blood group O if the other parent has IA or IB.
    let recessive = |g: &Locus| g.key == Key::Letter('I') && g.alleles.iter().all(|x| x.base == "i");
    let has_abo = |genes: &[Locus]| genes.iter().any(|g| g.key == Key::Abo);
    let (abo_a, abo_b) = (has_abo(&a), has_abo(&b));
    for (genes, own, other) in [(&mut a, abo_a, abo_b), (&mut b, abo_b, abo_a)] {
        if other && !own {
            genes.iter_mut().filter(|g| recessive(g)).for_each(|g| g.key = Key::Abo);
        }
    }
    let list = |genes: &[Locus]| genes.iter().map(|g| g.key.name()).collect::<Vec<_>>().join(", ");
    let mismatch = format!(
        "Both parents need the same genes: parent1 has {}, parent2 has {}. Write every gene for both parents with the same letters, such as AaBb and aabb.",
        list(&a),
        list(&b)
    );
    if a.len() != b.len() {
        return Err(mismatch);
    }
    let ordered: Option<Vec<Locus>> = a.iter().map(|g| b.iter().find(|h| h.key == g.key).cloned()).collect();
    Ok((a, ordered.ok_or(mismatch)?))
}
