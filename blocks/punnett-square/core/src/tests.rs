//! Expected ratios are published ones; the source is named at each test.
use crate::*;

fn ok(a: &str, b: &str, traits: &str) -> Cross {
    cross(a, b, Dominance::Auto, traits).unwrap()
}

fn err(a: &str, b: &str, traits: &str) -> String {
    cross(a, b, Dominance::Auto, traits).unwrap_err()
}

fn list(classes: &[Class]) -> String {
    classes.iter().map(|c| format!("{} {}", c.count, c.name)).collect::<Vec<_>>().join("; ")
}

// OpenStax Biology 2e, 12.2, "The Punnett Square Approach for a Monohybrid Cross":
// YY x yy gives only Yy; Yy x Yy gives YY:Yy:yy 1:2:1 and 3 yellow : 1 green.
#[test]
fn openstax_monohybrid() {
    assert_eq!(list(&ok("YY", "yy", "Y=yellow, y=green").genotypes), "4 Yy");
    let c = ok("Yy", "yY", "Y=yellow, y=green");
    assert_eq!((list(&c.genotypes).as_str(), list(&c.phenotypes).as_str()), ("1 YY; 2 Yy; 1 yy", "3 yellow; 1 green"));
    assert_eq!((ratio(&c.genotypes).as_str(), ratio(&c.phenotypes).as_str()), ("1:2:1", "3:1"));
}

// OpenStax Biology 2e, 12.2, "The Test Cross": a heterozygote gives 1:1, a homozygote only Yy.
#[test]
fn openstax_test_cross() {
    assert_eq!(ratio(&ok("Yy", "yy", "").phenotypes), "1:1");
    assert_eq!(list(&ok("YY", "yy", "").phenotypes), "4 Y_");
}

// Wikipedia, "Dihybrid cross": RRYY 1, RRYy 2, RRyy 1, RrYY 2, RrYy 4, Rryy 2, rrYY 1,
// rrYy 2, rryy 1. Wikipedia, "Punnett square": 9 round yellow, 3 round green,
// 3 wrinkled yellow, 1 wrinkled green.
#[test]
fn wikipedia_dihybrid() {
    let c = ok("RrYy", "RrYy", "R=round, r=wrinkled, Y=yellow, y=green");
    assert_eq!(list(&c.genotypes), "1 RRYY; 2 RRYy; 1 RRyy; 2 RrYY; 4 RrYy; 2 Rryy; 1 rrYY; 2 rrYy; 1 rryy");
    assert_eq!(list(&c.phenotypes), "9 round, yellow; 3 round, green; 3 wrinkled, yellow; 1 wrinkled, green");
}

// Pearson dihybrid cross calculator, worked examples: RrYy x rryy is 1:1:1:1, AABB x aabb is all
// AaBb. Albert.io, "Punnett square calculator": AaBb x aaBb is 6, 2, 6 and 2 of 16.
#[test]
fn published_two_gene_crosses() {
    assert_eq!(ratio(&ok("RrYy", "rryy", "").phenotypes), "1:1:1:1");
    assert_eq!(list(&ok("AABB", "aabb", "").genotypes), "16 AaBb");
    let c = ok("AaBb", "aaBb", "");
    assert_eq!((list(&c.phenotypes).as_str(), ratio(&c.phenotypes).as_str()), ("6 A_ B_; 2 A_ bb; 6 aa B_; 2 aa bb", "3:1:3:1"));
}

// OpenStax Biology 2e, 12.3, "Forked-Line Method", with the classes of figure 12.17.
// Omni Calculator, trihybrid cross: 27 genotypes in 64 boxes.
#[test]
fn openstax_trihybrid() {
    let c = ok("YyRrTt", "YyRrTt", "Y=yellow, y=green, R=round, r=wrinkled, T=tall, t=dwarf");
    assert_eq!(ratio(&c.phenotypes), "27:9:9:9:3:3:3:1");
    for class in [
        "27 yellow, round, tall", "9 yellow, round, dwarf", "9 yellow, wrinkled, tall", "9 green, round, tall",
        "3 yellow, wrinkled, dwarf", "3 green, round, dwarf", "3 green, wrinkled, tall", "1 green, wrinkled, dwarf",
    ] {
        assert!(list(&c.phenotypes).split("; ").any(|c| c == class), "{class}");
    }
    assert_eq!((c.genotypes.len(), c.total), (27, 64));
}

// OpenStax Biology 2e, 12.2, "Incomplete Dominance": 1 CRCR : 2 CRCW : 1 CWCW, red:pink:white.
#[test]
fn openstax_snapdragons() {
    let c = ok("CRCW", "CRCW", "CR=red, CRCW=pink, CW=white");
    assert_eq!((list(&c.genotypes).as_str(), list(&c.phenotypes).as_str()), ("1 CRCR; 2 CRCW; 1 CWCW", "1 red; 2 pink; 1 white"));
    // The same cross in other notations.
    let named = ok("Rr", "Rr", "RR=red, Rr=pink, rr=white");
    let set = cross("Rr", "Rr", Dominance::Incomplete, "").unwrap();
    assert_eq!((list(&named.phenotypes).as_str(), list(&set.phenotypes).as_str()), ("1 red; 2 pink; 1 white", "1 RR; 2 Rr; 1 rr"));
    // "Codominance": LMLN x LMLN has three distinct phenotypes in the ratio 1:2:1.
    assert_eq!(list(&ok("L^M L^N", "LᴺLᴹ", "").phenotypes), "1 LMLM; 2 LMLN; 1 LNLN");
}

// Wikipedia, "ABO blood group system", "Blood group inheritance": the four offspring of each cross.
#[test]
fn wikipedia_blood_groups() {
    for (a, b, genotypes, groups) in [
        ("IAi", "IBi", "1 IAIB; 1 IAi; 1 IBi; 1 ii", "AB A B O"),
        ("IAi", "IAi", "1 IAIA; 2 IAi; 1 ii", "A O"),
        ("IAIB", "IAIB", "1 IAIA; 2 IAIB; 1 IBIB", "A AB B"),
        ("IAIA", "IBIB", "4 IAIB", "AB"),
        ("ii", "IAIB", "2 IAi; 2 IBi", "A B"),
        ("IOIO", "iI^A", "2 IAi; 2 ii", "A O"),
    ] {
        let c = ok(a, b, "");
        assert_eq!(list(&c.genotypes), genotypes, "{a} x {b}");
        let names: Vec<&str> = c.phenotypes.iter().map(|c| c.name.strip_prefix("blood group ").unwrap()).collect();
        assert_eq!(names.join(" "), groups, "{a} x {b}");
    }
}

// OpenStax Biology 2e, 12.2, "X-Linked Traits": white-eyed males and red-eyed females, both generations.
#[test]
fn openstax_fruit_fly_eyes() {
    let eyes = "XW=red, Xw=white";
    let f = |a, b| list(&ok(a, b, eyes).phenotypes);
    // Red female x white male: all red. Their offspring: only red females, and red and white males.
    assert_eq!(f("XWXW", "XwY"), "2 female, red; 2 male, red");
    assert_eq!(f("XWXw", "XWY"), "2 female, red; 1 male, red; 1 male, white");
    // White female x red male: red heterozygous females and white males. Their offspring: half of each sex.
    assert_eq!(list(&ok("XWY", "XwXw", "").genotypes), "2 XWXw; 2 XwY");
    assert_eq!(f("XWXw", "XwY"), "1 female, red; 1 female, white; 1 male, red; 1 male, white");
}

// Omni Calculator, Punnett square, hemophilia: XDXD x XdY gives healthy sons and daughters who are carriers.
// OpenStax Biology 2e, figure 12.13: half of the sons of a carrier are affected, half of the daughters are carriers.
#[test]
fn published_hemophilia() {
    assert_eq!(list(&ok("XDXD", "XdY", "").genotypes), "2 XDXd; 2 XDY");
    let c = ok("XHXh", "XHY", "H=healthy, XHXh=carrier, h=affected");
    assert_eq!(list(&c.phenotypes), "1 female, healthy; 1 female, carrier; 1 male, healthy; 1 male, affected");
    let text = c.report(Format::Text);
    for line in ["female, carrier   1 of 4     25%  50% of daughters", "male, affected    1 of 4     25%       50% of sons"] {
        assert!(text.contains(line), "{text}");
    }
}

#[test]
fn text_markdown_and_csv() {
    let c = ok("Aa", "Aa", "A=purple, a=white \"x\"");
    assert_eq!(
        c.report(Format::Text),
        "Aa × Aa\nPhenotype ratio: 3:1\nGenotype ratio: 1:2:1\n\n\
         Phenotype  Squares  Chance\npurple      3 of 4     75%\nwhite \"x\"   1 of 4     25%\n\n\
         Genotype  Squares  Chance\nAA         1 of 4     25%\nAa         2 of 4     50%\naa         1 of 4     25%\n\n\
         Punnett square (Parent 1 across the top, parent 2 down the side)\n    A   a\nA  AA  Aa\na  Aa  aa\n\n\
         Note: A is dominant over a, so AA and Aa look the same."
    );
    assert_eq!(
        c.report(Format::Csv),
        "type,offspring,squares,total,percent\nphenotype,purple,3,4,75\nphenotype,\"white \"\"x\"\"\",1,4,25\n\
         genotype,AA,1,4,25\ngenotype,Aa,2,4,50\ngenotype,aa,1,4,25"
    );
    let md = ok("Aa", "aa", "a=x|y").report(Format::Markdown);
    assert!(md.contains("|  | A | a |\n| --- | ---: | ---: |\n| a | Aa | aa |") && md.contains("x\\|y") && md.contains("| A\\_ |"), "{md}");
    let x = ok("XHXh", "XHY", "").report(Format::Csv);
    assert!(x.starts_with("type,offspring,squares,total,percent,percent_within_sex\nphenotype,\"female, XHX_\",2,4,50,100\n"), "{x}");
}

#[test]
fn percentages_are_exact() {
    // 1/256 = 0.00390625
    assert_eq!([percent(1, 256), percent(255, 256), percent(256, 256), percent(4, 16)], ["0.390625%", "99.609375%", "100%", "25%"]);
}

#[test]
fn gene_order_and_mixed_genes() {
    assert_eq!(list(&ok("AaBB", "bbAa", "").genotypes), "4 AABb; 8 AaBb; 4 aaBb");
    let c = ok("AaCRCW", "CWCRaa", "CR=red, CRCW=pink, CW=white, A=tall, a=short");
    assert_eq!(ratio(&c.phenotypes), "1:2:1:1:2:1");
    // Two genes with the letter B, one of them on the X chromosome.
    let c = ok("BbXBXb", "bbXbY", "B=auto, XB=linked");
    assert!(c.phenotypes.iter().any(|p| p.name == "female, auto, linked"), "{:?}", c.phenotypes);
    // A sickle cell cross, two-letter base; spaces and separators do not matter.
    assert_eq!(ratio(&ok("Hb^A Hb^S", "HbA/HbS", "").genotypes), "1:2:1");
    assert_eq!(list(&ok("A a, B b", "aa|bb", "").genotypes), "4 AaBb; 4 Aabb; 4 aaBb; 4 aabb");
    // Genes called X and Y, and I together with a blood group.
    assert_eq!(list(&ok("XxYy", "XxYy", "Y=tall").phenotypes), "9 X_, tall; 3 X_, yy; 3 xx, tall; 1 xx, yy");
    assert_eq!(list(&ok("YY", "Yy", "").phenotypes), "4 Y_");
    assert_eq!(ok("AaIAi", "AaIBi", "").phenotypes.len(), 8);
    assert_eq!(ratio(&ok("Ii", "ii", "").phenotypes), "1:1");
    // Calico cats: both alleles show in females.
    assert_eq!(list(&ok("XBXO", "XBY", "").phenotypes), "1 female, XBXB; 1 female, XBXO; 1 male, XBY; 1 male, XOY");
}

#[test]
fn dominance_setting() {
    let e = cross("CRCW", "CRCW", Dominance::Complete, "").unwrap_err();
    assert!(e.contains("does not say which allele is dominant"), "{e}");
    let e = cross("Rr", "Rr", Dominance::Complete, "Rr=pink").unwrap_err();
    assert!(e.contains("set dominance to auto"), "{e}");
    assert_eq!(ratio(&cross("XHXh", "XHY", Dominance::Codominant, "").unwrap().phenotypes), "1:1:1:1");
    assert_eq!((dominance("Complete"), dominance("")), (Ok(Dominance::Complete), Ok(Dominance::Auto)));
    assert!(dominance("partial").is_err() && format("pdf").is_err());
}

#[test]
fn unclear_genotypes() {
    for (a, message) in [
        ("", "parent1 is empty"),
        (" \n", "parent1 is empty"),
        ("A", "It has one allele"),
        ("ABab", "next to each other: AaBb"),
        ("AB", "write IAIB for AB"),
        ("RW", "CRCW"),
        ("XY", "XHY or XhY for the father"),
        ("xHxh", "Use capital X and Y"),
        ("AaAa", "gene A more than once"),
        ("AAaa", "gene A more than once"),
        ("AaBbCcDdEe", "more than 4 genes"),
        ("AaBbCcDdEeFfGgHhIiJj", "more than 4 genes"),
        ("Aa x Aa", "Put the other parent in the other field"),
        ("Aa × Aa", "Put the other parent in the other field"),
        ("w+w", "+ for the wild type"),
        ("XAXaXBXb", "two genes on the X chromosome"),
        ("Aa1", "\"1\" is not expected"),
        ("Aé", "\"é\" is not expected"),
        ("😀", "is not expected"),
        ("\0", "is not expected"),
        ("Aab", "Give each gene two alleles"),
    ] {
        let e = err(a, "Aa", "");
        assert!(e.contains(message), "{a:?}: {e}");
    }
    assert!(err("Aa", "", "").starts_with("parent2 is empty"));
    assert!(err("AaBb", "Aa", "").contains("parent1 has A, B, parent2 has A"));
    assert!(err("AaBb", "AaCc", "").contains("Both parents need the same genes"));
    assert!(err("XHXh", "XHXh", "").contains("Both parents are female"));
    assert!(err("XHY", "XHY", "").contains("Both parents are male"));
    assert!(err("XHXh", "XbY", "").contains("do not match"));
}

#[test]
fn unclear_traits() {
    for (t, message) in [
        ("black", "has no ="),
        ("B=", "not complete"),
        ("=x", "not complete"),
        ("B=black b=brown", "Put a comma"),
        ("C=black", "\"C\" is not an allele"),
        ("B=black, BB=dark", "BB is named twice"),
        ("B=bl\u{202e}ack", "invisible control character"),
        ("B=bl\tack", "invisible control character"),
    ] {
        let e = err("Bb", "Bb", t);
        assert!(e.contains(message), "{t:?}: {e}");
    }
    assert!(err("IAi", "IBi", "i=O").contains("named automatically"));
    assert!(err("IAi", "IBi", "Q=O").contains("named automatically"));
    assert_eq!(list(&ok("Bb", "Bb", "B = schwarz; b = weiß 白\n").phenotypes), "3 schwarz; 1 weiß 白");
    // Naming the mixed genotype alone separates it from BB.
    assert_eq!(list(&ok("Bb", "Bb", "Bb=carrier").phenotypes), "1 BB; 2 carrier; 1 bb");
    // A name for an allele that neither parent has is allowed.
    assert_eq!(list(&ok("BB", "BB", "B=black, b=brown").phenotypes), "4 black");
}

#[test]
fn size_limits() {
    let pad = |n: usize| format!("{:<n$}", "Aa");
    assert!(cross(&pad(MAX_GENOTYPE_CHARS), "Aa", Dominance::Auto, "").is_ok());
    assert!(err(&pad(MAX_GENOTYPE_CHARS + 1), "Aa", "").contains("longer than 100 characters"));
    assert!(err("iIA".repeat(33).as_str(), "Aa", "").contains("more than 4 genes"));
    let long = |n: usize| format!("A={}", "é".repeat(n));
    assert_eq!(ok("Aa", "Aa", &long(MAX_TRAIT_NAME)).phenotypes.len(), 2);
    assert!(err("Aa", "Aa", &long(MAX_TRAIT_NAME + 1)).contains("longer than 40 characters"));
    assert!(err("Aa", "Aa", &" ".repeat(MAX_TRAITS_CHARS + 1)).contains("longer than 1000 characters"));
    let c = ok("AaBbCcDd", "AaBbCcDd", "");
    assert_eq!((c.genotypes.len(), c.phenotypes.len(), c.total), (81, 16, 256));
}

#[test]
fn svg_is_escaped_and_complete() {
    let svg = ok("Aa", "Aa", "A=<b>&\"").svg();
    assert!(svg.contains("&lt;b&gt;&amp;&quot;: 3 of 4 (75%)") && !svg.contains("<b>"));
    assert_eq!(svg.matches("fill=\"#fde68a\" stroke").count(), 4, "three squares and the legend");
    assert!(ok("AaBbCcDd", "AaBbCcDd", "").svg().contains("16 different phenotypes"));
}

/// Any mix of letters gives a result or a message, never a panic, and the squares add up.
#[test]
fn random_input() {
    let alphabet: Vec<char> = "AaBbIiXYHhCRW^ᴬʰ/ é".chars().collect();
    let mut seed = 7u64;
    let mut word = |len: usize| -> String {
        (0..len)
            .map(|_| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                alphabet[(seed >> 33) as usize % alphabet.len()]
            })
            .collect()
    };
    let mut good = 0;
    for i in 0..60_000 {
        // Two parents of one gene often share letters; a random pair of long ones does not.
        let (a, t) = (word(2 + i % 4), word(3));
        let b = if i % 2 == 0 { a.chars().rev().collect() } else { word(2) };
        if let Ok(c) = cross(&a, &b, Dominance::Auto, &if i % 9 == 0 { t + "=x" } else { String::new() }) {
            good += 1;
            assert_eq!(c.genotypes.iter().map(|c| c.count).sum::<usize>(), c.total);
            assert_eq!(c.phenotypes.iter().map(|c| c.count).sum::<usize>(), c.total);
            c.svg();
        }
    }
    assert!(good > 200, "{good}");
}
