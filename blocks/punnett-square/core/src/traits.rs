//! Reads names for the phenotypes: "B=black, b=brown" or "RR=red, Rr=pink, rr=white".
use crate::{pair_name, Allele, Dominance, Gene, Pair, Shows, MAX_TRAITS_CHARS, MAX_TRAIT_NAME};

enum Target {
    Pair(Pair),
    Allele(Allele),
}

/// What a key can name in this gene. The genotypes include ones that no offspring has.
fn targets(gene: &Gene) -> Vec<(String, Target)> {
    let mut alleles: Vec<Allele> = gene.parents.iter().flatten().filter(|a| !a.is_y).cloned().collect();
    if gene.shows != Shows::Abo {
        // With only AA parents, "a" is still a fair key.
        for a in alleles.clone() {
            let swap = |c: char| if c.is_ascii_lowercase() { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() };
            let other = match a.mark {
                Some(m) if gene.is_x() && gene.parents.iter().flatten().filter_map(|x| x.mark).all(|x| x.eq_ignore_ascii_case(&m)) => {
                    Allele::new(a.base, Some(swap(m)))
                }
                Some(_) => continue,
                None => Allele::new(a.base.chars().map(swap).collect::<String>(), None),
            };
            alleles.push(other);
        }
    }
    alleles.sort();
    alleles.dedup();
    let mut out = Vec::new();
    for (i, a) in alleles.iter().enumerate() {
        let one = |name: String| {
            let target = if gene.is_x() { Target::Allele(a.clone()) } else { Target::Pair([a.clone(), a.clone()]) };
            (name, target)
        };
        out.push(one(a.to_string()));
        if let (true, Some(m)) = (gene.is_x(), a.mark) {
            out.push(one(m.to_string()));
            let y = Allele::y_chromosome();
            out.push((format!("{a}Y"), Target::Pair([a.clone(), y])));
        }
        for b in &alleles[i..] {
            out.push((format!("{a}{b}"), Target::Pair([a.clone(), b.clone()])));
            if a != b {
                out.push((format!("{b}{a}"), Target::Pair([a.clone(), b.clone()])));
            }
        }
    }
    out
}

pub(crate) fn apply(text: &str, genes: &mut [Gene], dominance: Dominance) -> Result<(), String> {
    if text.chars().count() > MAX_TRAITS_CHARS {
        return Err(format!("traits is longer than {MAX_TRAITS_CHARS} characters."));
    }
    for entry in text.split([',', ';', '\n']).map(str::trim).filter(|e| !e.is_empty()) {
        let shown: String = entry.chars().take(MAX_TRAIT_NAME).flat_map(char::escape_debug).collect();
        let Some((key, name)) = entry.split_once('=') else {
            return Err(format!("traits: \"{shown}\" has no =. Write an allele or genotype, = and a name, separated by commas: B=black, b=brown."));
        };
        let key: String = crate::parse::plain(key).chars().filter(|c| !c.is_whitespace() && !matches!(c, '^' | '{' | '}')).collect();
        let name = name.trim();
        if key.is_empty() || name.is_empty() {
            return Err(format!("traits: \"{shown}\" is not complete. Write it like B=black."));
        }
        if name.contains('=') {
            return Err(format!("traits: \"{shown}\" has two =. Put a comma between the names: B=black, b=brown."));
        }
        if name.chars().count() > MAX_TRAIT_NAME {
            return Err(format!("traits: the name for {key} is longer than {MAX_TRAIT_NAME} characters."));
        }
        // Control characters and noncharacters are not allowed in SVG; direction marks garble the table.
        if name.chars().any(|c| c.is_control() || matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{fffe}' | '\u{ffff}')) {
            return Err(format!("traits: the name for {key} has an invisible control character. Type the name again."));
        }

        let mut found: Vec<(usize, Target)> = Vec::new();
        for (i, gene) in genes.iter().enumerate() {
            let hit = targets(gene).into_iter().find(|(k, _)| *k == key);
            // H can stand for XH, unless another gene uses the letter.
            let short = gene.is_x() && key.len() == 1;
            match hit {
                Some((_, t)) if short => found.push((i, t)),
                Some((_, t)) => found.insert(0, (i, t)),
                None => {}
            }
        }
        if found.is_empty() {
            let mut examples = Vec::new();
            for gene in genes.iter().filter(|g| g.shows != Shows::Abo) {
                for p in &gene.parents {
                    examples.extend(p.iter().filter(|a| !a.is_y).map(|a| a.to_string()));
                }
            }
            examples.sort();
            examples.dedup();
            let hint = if examples.is_empty() { "Blood groups are named automatically, so leave traits empty.".into() } else { format!("Names can be given for {} and for genotypes of the same gene.", examples.join(", ")) };
            return Err(format!("traits: \"{}\" is not an allele or genotype of this cross. {hint}", key.chars().take(MAX_TRAIT_NAME).flat_map(char::escape_debug).collect::<String>()));
        }
        let (i, target) = found.swap_remove(0);
        let gene = &mut genes[i];
        if gene.shows == Shows::Abo {
            return Err(format!("traits: blood groups are named automatically. Remove {key}."));
        }
        let old = match target {
            Target::Allele(a) => gene.named_alleles.insert(a, name.into()),
            Target::Pair(p) => {
                if gene.shows == Shows::Dominant && dominance == Dominance::Complete && p[0] != p[1] && !p[1].is_y {
                    return Err(format!("traits: with complete dominance {} looks like {}{}. Remove {key}, or set dominance to auto.", pair_name(&p), p[0], p[0]));
                }
                gene.named_pairs.insert(p, name.into())
            }
        };
        if old.is_some() {
            return Err(format!("traits: {key} is named twice. Give one name per phenotype. For a mixed genotype write both letters, such as Rr=pink."));
        }
    }
    Ok(())
}
