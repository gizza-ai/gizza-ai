use super::*;
use crate::text::Rng;

fn make(n: i64, unit: &str, start: &str, seed: i64) -> Generated {
    generate(n, unit, start, "plain", seed).unwrap()
}

/// Cicero, De finibus 1.10.33, as on lipsum.com.
const CICERO_33: &str = "At vero eos et accusamus et iusto odio dignissimos ducimus qui blanditiis praesentium voluptatum deleniti atque corrupti quos dolores et quas molestias excepturi sint occaecati cupiditate non provident, similique sunt in culpa qui officia deserunt mollitia animi, id est laborum et dolorum fuga. Et harum quidem rerum facilis est et expedita distinctio. Nam libero tempore, cum soluta nobis est eligendi optio cumque nihil impedit quo minus id quod maxime placeat facere possimus, omnis voluptas assumenda est, omnis dolor repellendus. Temporibus autem quibusdam et aut officiis debitis aut rerum necessitatibus saepe eveniet ut et voluptates repudiandae sint et molestiae non recusandae. Itaque earum rerum hic tenetur a sapiente delectus, ut aut reiciendis voluptatibus maiores alias consequatur aut perferendis doloribus asperiores repellat.";

// Expected values from outside this code.

/// The text under "The standard Lorem Ipsum passage" on lipsum.com, fetched 2026-12-31.
#[test]
fn one_paragraph_is_the_standard_passage() {
    let expected = concat!(
        "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. ",
        "Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. ",
        "Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. ",
        "Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum."
    );
    assert_eq!(make(1, "paragraphs", "", 7).text, expected);
    assert!(make(3, "paragraphs", "", 7).text.starts_with(&format!("{expected}\n\n")));
}

/// `wc -w -m` on the passage saved from lipsum.com: 69 words, 445 characters.
#[test]
fn passage_counts_match_wc() {
    let c = make(1, "paragraphs", "", 1).counts;
    assert_eq!((c.words, c.characters, c.sentences, c.paragraphs), (69, 445, 4, 1));
    // The same requests by their exact size give the same text, unchanged.
    for (n, unit) in [(69, "words"), (445, "characters"), (4, "sentences")] {
        let g = make(n, unit, "", 1);
        assert_eq!(g.text, PASSAGE, "{n} {unit}");
        assert!(!g.notes.iter().any(|n| n.contains("fitted")));
    }
}

/// `wc -w -m` on section 1.10.33 saved from lipsum.com: 120 words, 844 characters.
#[test]
fn count_matches_wc_on_cicero() {
    let c = count(CICERO_33);
    assert_eq!((c.words, c.characters, c.sentences), (120, 844, 5));
}

/// Python len() and split() on the first sentence of the lipsum.com passage: 123 characters,
/// 19 words. The first two sentences together: 36 words.
#[test]
fn first_sentences_by_size() {
    let first = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.";
    for (n, unit) in [(1, "sentences"), (19, "words"), (123, "characters")] {
        assert_eq!(make(n, unit, "", 3).text, first, "{n} {unit}");
    }
    assert!(make(36, "words", "", 3).text.ends_with("ea commodo consequat."));
}

/// The first sentence of the lipsum.com generator with "Start with 'Lorem ipsum dolor sit
/// amet...'" (its JSON feed, 2026-12-31): 8 words and 56 characters.
#[test]
fn opening_is_the_one_of_lipsum_com() {
    let opening = "Lorem ipsum dolor sit amet, consectetur adipiscing elit.";
    for (n, unit) in [(1, "sentences"), (8, "words"), (56, "characters")] {
        assert_eq!(make(n, unit, "opening", 3).text, opening, "{n} {unit}");
    }
    assert!(make(1, "paragraphs", "opening", 3).text.starts_with(&format!("{opening} ")));
    // Eight words of the passage are the same: the comma becomes a full stop.
    assert_eq!(make(8, "words", "passage", 3).text, opening);
}

/// SplitMix64 test vector for seed 1234567 (Rosetta Code, "Pseudo-random numbers/Splitmix64").
#[test]
fn random_numbers_match_the_published_vector() {
    let mut rng = Rng::new(1234567);
    let got: Vec<u64> = (0..5).map(|_| rng.next()).collect();
    assert_eq!(got, [6457827717110365317, 3203168211198807973, 9817491932198370423, 4593380528125082431, 16408922859458223821]);
}

// Properties and limits.

/// Checks what must hold for every text, without using `count`.
fn check(g: &Generated, what: &str) {
    let mut words = 0;
    let (mut sentences, mut paragraphs) = (0, 0);
    for p in g.text.split("\n\n") {
        paragraphs += 1;
        assert!(p.ends_with('.') && !p.contains("  ") && !p.starts_with(' '), "{what}: {p}");
        let mut starts = true;
        let mut previous = String::new();
        for w in p.split(' ') {
            words += 1;
            let letters = w.trim_end_matches(['.', ',']);
            assert!(!letters.is_empty() && w.len() <= letters.len() + 1, "{what}: {w}");
            assert!(letters.chars().skip(1).all(|c| c.is_ascii_lowercase()), "{what}: {w}");
            assert_eq!(letters.starts_with(|c: char| c.is_ascii_uppercase()), starts, "{what}: {w}");
            assert_ne!(letters.to_lowercase(), previous, "{what}: repeated word");
            previous = letters.to_lowercase();
            starts = w.ends_with('.');
            sentences += usize::from(starts);
        }
    }
    let c = g.counts;
    assert_eq!((c.words, c.sentences, c.paragraphs, c.characters), (words, sentences, paragraphs, g.text.len()), "{what}");
}

fn every_count_is_exact(start: &str) {
    for seed in [0, 1, 2, 99, MAX_SEED] {
        for n in 1..=600 {
            let g = make(n, "words", start, seed);
            check(&g, &format!("{n} words {start} {seed}"));
            assert_eq!((g.counts.words, g.counts.paragraphs), (n as usize, 1));
            if n >= 2 {
                let g = make(n, "characters", start, seed);
                check(&g, &format!("{n} characters {start} {seed}"));
                assert_eq!((g.counts.characters, g.counts.paragraphs), (n as usize, 1));
            }
        }
        for n in 1..=40 {
            let g = make(n, "sentences", start, seed);
            check(&g, "sentences");
            assert_eq!((g.counts.sentences, g.counts.paragraphs), (n as usize, 1));
            let g = make(n, "paragraphs", start, seed);
            check(&g, "paragraphs");
            assert_eq!(g.counts.paragraphs, n as usize);
        }
    }
}

// Three tests, so that they run at the same time.
#[test]
fn counts_are_exact_after_the_passage() {
    every_count_is_exact("passage");
}

#[test]
fn counts_are_exact_after_the_opening() {
    every_count_is_exact("opening");
}

#[test]
fn counts_are_exact_for_random_text() {
    every_count_is_exact("random");
}

#[test]
fn classic_start_is_kept_by_exact_counts() {
    for n in 446..700 {
        // 446 to 449 leave no room for another sentence, so the end of the passage gives way.
        assert_eq!(make(n, "characters", "passage", 1).text.starts_with(PASSAGE), n >= 450, "{n}");
        assert!(make(n - 376, "words", "passage", 1).text.starts_with(PASSAGE));
    }
    for n in 2..446 {
        let g = make(n, "characters", "passage", 1);
        let lorem = n == 6 || n >= 8;
        assert_eq!(g.text.starts_with("Lorem"), lorem, "{n}: {}", g.text);
        assert_eq!(g.notes.iter().any(|n| n.contains("too short")), !lorem, "{n}");
    }
}

/// Written down once: these must never change, or the same seed would stop giving the same text.
/// The Playwright spec checks the same text on the page.
#[test]
fn same_seed_same_text() {
    assert_eq!(make(12, "words", "random", 42).text, "Culpa lorem eu blanditiis quas explicabo nostrum odit maxime soluta tempor adipisci.");
    assert_eq!(make(5, "paragraphs", "random", 42), make(5, "paragraphs", "random", 42));
    assert_ne!(make(5, "paragraphs", "random", 42).text, make(5, "paragraphs", "random", 43).text);
}

#[test]
fn html_and_markdown_have_the_same_words_and_counts() {
    let plain = make(3, "paragraphs", "opening", 5);
    let html = generate(3, "paragraphs", "opening", "html", 5).unwrap();
    let markdown = generate(3, "paragraphs", "opening", "markdown", 5).unwrap();
    assert_eq!((&markdown.text, markdown.counts), (&plain.text, plain.counts));
    assert_eq!(html.counts, plain.counts);
    assert_eq!(html.text, format!("<p>{}</p>", plain.text.replace("\n\n", "</p>\n<p>")));
    assert_eq!(html.characters_with_tags, Some(html.text.len()));
    assert_eq!(html.text.split_whitespace().count(), html.counts.words);
    assert_eq!(plain.characters_with_tags, None);
    // The exact number of characters is without the tags.
    let html = generate(160, "characters", "", "html", 5).unwrap();
    assert_eq!((html.counts.characters, html.text.len()), (160, 167));
}

#[test]
fn limits() {
    for (unit, limit) in UNITS.into_iter().zip(LIMITS) {
        for start in STARTS {
            let g = make(limit, unit, start, 1);
            check(&g, unit);
            assert!(g.text.len() < 120_000, "{unit}: {}", g.text.len());
        }
        let over = generate(limit + 1, unit, "", "", 1).unwrap_err();
        assert!(over.contains(&format!("the limit is {limit} {unit}")), "{over}");
        for n in [0, -5, i64::MIN] {
            let e = generate(n, unit, "", "", 1).unwrap_err();
            assert!(e.contains(&format!("from 1 to {limit} for {unit}")), "{e}");
        }
    }
    assert!(generate(1, "characters", "", "", 1).unwrap_err().contains("2 or more"));
    for seed in [-1, MAX_SEED + 1] {
        assert!(generate(1, "words", "", "", seed).unwrap_err().contains("from 0 to 4294967295"));
    }
    for (unit, start, format) in [("wörter", "", ""), ("words", "classic", ""), ("words", "", "docx")] {
        assert!(generate(1, unit, start, format, 1).unwrap_err().contains("Use one of: "));
    }
}

/// Input that a person could mean in two ways. Listed in the build notes too.
#[test]
fn ambiguous_input() {
    // 1. "5" of what?
    assert!(generate(5, "", "", "", 1).unwrap_err().contains("5 of what?"));
    // 2 and 3. 1,500 and 1.500: 1500 or 1.5?
    for text in ["1,500", "1.500", "1 500", "2k", "1e3", "٣", "3 words", "-", "+5"] {
        assert!(whole_number("count", text).unwrap_err().contains("digits only"), "{text}");
    }
    assert_eq!((whole_number("count", " 1500 "), whole_number("count", "007")), (Ok(1500), Ok(7)));
    assert_eq!(whole_number("count", "99999999999999999999"), Ok(i64::MAX));
    // 4. Characters with or without spaces: with, and both numbers are given.
    let c = make(445, "characters", "", 1).counts;
    assert_eq!((c.characters, c.characters_without_spaces), (445, 377));
    // 5. Characters of HTML with or without the tags: without, and the result says so.
    let g = generate(100, "characters", "", "html", 1).unwrap();
    assert!(g.notes.iter().any(|n| n.contains("without the <p> tags")));
    assert_eq!((g.counts.characters, g.characters_with_tags), (100, Some(107)));
    // 6. A new seed for a text that is all classic: nothing changes, and the result says so.
    for (n, unit, start) in [(1, "paragraphs", ""), (3, "sentences", ""), (5, "words", ""), (1, "sentences", "opening")] {
        let g = make(n, unit, start, 9);
        assert_eq!(g, make(n, unit, start, 10));
        assert!(g.notes.iter().any(|n| n.contains("the same for every seed")), "{n} {unit}");
    }
    assert_eq!(make(2, "paragraphs", "", 9).notes, Vec::<String>::new());
    // 7. Seed 0: a seed like any other, not "random every time".
    assert_eq!(make(50, "words", "random", 0), make(50, "words", "random", 0));
    // 8. An exact count that falls inside a sentence: exact, and the result says so.
    assert_eq!(make(10, "words", "", 1).text, "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do.");
    assert!(make(10, "words", "", 1).notes[0].contains("exactly 10 words"));
    assert!(make(100, "characters", "", 1).notes[0].contains("exactly 100 characters"));
}
