use super::*;

/// Puzzle and solution shown in Wikipedia, "Sudoku".
const WIKI: &str = "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";
const WIKI_SOLVED: &str = "534678912672195348198342567859761423426853791713924856961537284287419635345286179";

/// Puzzles from norvig.com/easy50.txt, top95.txt and hardest.txt. Solutions
/// computed with Peter Norvig's solver (norvig.com/sudoku.py, run 2026-12-22).
/// All 156 puzzles of those files were compared that way once; these are kept.
const NORVIG: [(&str, &str); 16] = [
    ("..3.2.6..9..3.5..1..18.64....81.29..7.......8..67.82....26.95..8..2.3..9..5.1.3..", "483921657967345821251876493548132976729564138136798245372689514814253769695417382"),
    ("2...8.3...6..7..84.3.5..2.9...1.54.8.........4.27.6...3.1..7.4.72..4..6...4.1...3", "245981376169273584837564219976125438513498627482736951391657842728349165654812793"),
    ("4.....8.5.3..........7......2.....6.....8.4......1.......6.3.7.5..2.....1.4......", "417369825632158947958724316825437169791586432346912758289643571573291684164875293"),
    ("52...6.........7.13...........4..8..6......5...........418.........3..2...87.....", "527316489896542731314987562172453896689271354453698217941825673765134928238769145"),
    ("6.....8.3.4.7.................5.4.7.3..2.....1.6.......2.....5.....8.6......1....", "617459823248736915539128467982564371374291586156873294823647159791385642465912738"),
    ("85...24..72......9..4.........1.7..23.5...9...4...........8..7..17..........36.4.", "859612437723854169164379528986147352375268914241593786432981675617425893598736241"),
    ("..53.....8......2..7..1.5..4....53...1..7...6..32...8..6.5....9..4....3......97..", "145327698839654127672918543496185372218473956753296481367542819984761235521839764"),
    ("12..4......5.69.1...9...5.........7.7...52.9..3......2.9.6...5.4..9..8.1..3...9.4", "128547639345869217679213548912486375784352196536791482891624753467935821253178964"),
    ("...57..3.1......2.7...234......8...4..7..4...49....6.5.42...3.....7..9....18.....", "624578139135496827789123456216385794857964213493217685942651378568732941371849562"),
    ("7..1523........92....3.....1....47.8.......6............9...5.6.4.9.7...8....6.1.", "796152384531468927428379651152634798384791265967285143219843576645917832873526419"),
    ("1....7.9..3..2...8..96..5....53..9...1..8...26....4...3......1..4......7..7...3..", "162857493534129678789643521475312986913586742628794135356478219241935867897261354"),
    ("1...34.8....8..5....4.6..21.18......3..1.2..6......81.52..7.9....6..9....9.64...2", "152934687763821549984567321618493275375182496249756813521378964436219758897645132"),
    ("...92......68.3...19..7...623..4.1....1...7....8.3..297...8..91...5.72......64...", "387926415546813972192475836235749168961258743478631529754382691613597284829164357"),
    (".6.5.4.3.1...9...8.........9...5...6.4.6.2.7.7...4...5.........4...8...1.5.2.3.4.", "869574132124396758375128694932857416541632879786941325217469583493785261658213947"),
    ("7.....4...2..7..8...3..8.799..5..3...6..2..9...1.97..6...3..9...3..4..6...9..1.35", "798635421126974583453218679972586314564123897381497256617352948835749162249861735"),
    ("....7..2.8.......6.1.2.5...9.54....8.........3....85.1...3.2.8.4.......9.7..6....", "594876123823914756617235894965421378781653942342798561159342687436587219278169435"),
];

/// "Here is the impossible puzzle", norvig.com/sudoku.html.
const IMPOSSIBLE: &str = ".....5.8....6.1.43..........1.5........1.6...3.......553.....61........4.........";

fn solved(input: &str) -> String {
    match solve(input).unwrap_or_else(|e| panic!("{input}: {e}")).outcome {
        Outcome::One { solution, .. } => one_line(&solution),
        Outcome::Many { count, .. } => panic!("{count} solutions for {input}"),
    }
}

fn error(input: &str) -> String {
    match solve(input) {
        Ok(r) => panic!("no error for {input:?}: {}", r.message()),
        Err(e) => e,
    }
}

fn count(input: &str) -> (usize, bool) {
    match solve(input).unwrap().outcome {
        Outcome::One { .. } => (1, false),
        Outcome::Many { count, at_least, .. } => (count, at_least),
    }
}

fn rows(sep: &str) -> String {
    let chars: Vec<char> = WIKI.chars().collect();
    chars.chunks(9).map(|r| r.iter().collect::<String>()).collect::<Vec<_>>().join(sep)
}

#[test]
fn known_solutions() {
    assert_eq!(solved(WIKI), WIKI_SOLVED);
    for (puzzle, solution) in NORVIG {
        assert_eq!(solved(puzzle), solution);
    }
}

/// Every step must agree with the reference solution: it fills in the right
/// digit, or removes only wrong ones.
#[test]
fn steps_agree_with_known_solutions() {
    for (puzzle, solution) in NORVIG.into_iter().chain([(WIKI, WIKI_SOLVED)]) {
        let answer = parse(solution).unwrap();
        let Outcome::One { logic, .. } = solve(puzzle).unwrap().outcome else { panic!() };
        for step in &logic.steps {
            assert!(step.place.is_some() != !step.removed.is_empty(), "{}", step.text);
            assert!(step.place.map_or(true, |(c, d)| answer[c] == d), "{}", step.text);
            assert!(step.removed.iter().all(|&(c, m)| m & search::bit(answer[c]) == 0), "{}", step.text);
        }
    }
}

/// Counts from Norvig's propagation code (norvig.com/sudoku.py) with search()
/// changed to visit every branch, run 2026-12-22. 600 grids were compared once.
#[test]
fn known_solution_counts() {
    assert_eq!(count("..5.....6.7...9.2.......1.78.415.......8.3.......928.59.7..6....3.4...1.2.....6.."), (2, false));
    assert_eq!(count("2...8.3...6..7...4.3.5..2.9...1.54.8.........4.27.6...3.1..7.4.72..4..6...4.1...3"), (3, false));
    assert_eq!(count("7.....4...2.....8...3..8.799..5..3...6..2..9.....97..6...3..9...3..4..6...9..1.35"), (34, false));
    // The reference counts 138.
    assert_eq!(count("...5...........5.697.....2...48.2...25.1...3..8..3.........4.7..13.5..9..2....1.."), (100, true));
    // norvig.com/sudoku.html found 13 solutions of this one without looking for all.
    assert!(count(".....6....59.....82....8....45........3........6..3.54...325..6..................").0 >= 13);
}

#[test]
fn many_solutions_are_not_presented_as_an_answer() {
    let r = solve("2...8.3...6..7...4.3.5..2.9...1.54.8.........4.27.6...3.1..7.4.72..4..6...4.1...3").unwrap();
    assert!(r.message().starts_with("No single answer: this grid has 3 solutions."), "{}", r.message());
    assert!(r.hint().is_none() && r.steps().is_empty() && r.hardest().is_none());
    let Outcome::Many { examples: [a, b], .. } = &r.outcome else { panic!() };
    assert!(a != b);
    for g in [a, b] {
        assert!(!g.contains(&0) && clashes(g).is_empty());
        assert!(r.puzzle.iter().zip(g).all(|(&p, &d)| p == 0 || p == d));
    }
    // 17 is the minimum: McGuire, Tugemann and Civario, arXiv:1201.0749.
    let r = solve(&(".".repeat(80) + "1")).unwrap();
    assert!(r.message().contains("at least 100 solutions. It has 1 clue, and a puzzle needs at least 17"), "{}", r.message());
    assert_eq!(count(&"0".repeat(81)), (100, true));
}

#[test]
fn no_solution() {
    // Published as having no solution: norvig.com/sudoku.html
    assert!(error(IMPOSSIBLE).starts_with("This Sudoku has no solution"));
    // The Wikipedia puzzle with one wrong entry (r1c3 is 4 in the solution).
    let e = error(&WIKI.replacen("53.", "531", 1));
    assert!(e.contains("exactly one solution: ") && e.contains("1 at r1c3"), "{e}");
}

#[test]
fn clashing_clues() {
    let e = error(&WIKI.replacen("53.", "535", 1));
    assert!(e.contains("5 is in row 1 2 times (r1c1, r1c3); 5 is in box 1 2 times (r1c1, r1c3)."), "{e}");
    let e = error(&"1".repeat(81));
    assert!(e.contains("1 is in row 1 9 times") && e.contains("; and 22 more"), "{e}");
}

#[test]
fn layouts() {
    let zeros = WIKI.replace('.', "0");
    let cells: Vec<char> = zeros.chars().collect();
    let join = |cell: &str, row: &str| {
        cells.chunks(9).map(|r| r.iter().map(char::to_string).collect::<Vec<_>>().join(cell)).collect::<Vec<_>>().join(row)
    };
    let boxed = boxed(&parse(WIKI).unwrap());
    let markdown = format!("|{}|", join(" | ", "|\n|").replace('0', " ")).replacen('\n', "\n|---|---|---|---|---|---|---|---|---|\n", 1);
    let lines81 = join("\n", "\n");
    for text in [
        rows("\n"),
        rows("\r\n"),
        rows("\\n"),
        rows("/"),
        rows(" "),
        zeros.clone(),
        rows("\n").replace('.', "-"),
        WIKI.replace('.', "-"),
        rows("\n").replace('.', "_"),
        rows("\n").replace('.', "x"),
        rows("\n").replace('.', " "),
        WIKI.replace('.', " "),
        boxed.clone(),
        boxed.replace('0', "-"),
        boxed.replace('|', "│").replace("------+-------+------", "──────┼───────┼──────"),
        format!("+-------+-------+-------+\n{}\n+-------+-------+-------+", boxed.replace("\n", " |\n| ")),
        join(" ", "\n"),
        join(",", "\n"),
        join(",", "\n").replace('0', ""),
        join("\t", "\n").replace('0', ""),
        join("\t", "\r\n").replace('0', "") + "\r\n",
        join(";", "\n").replace('0', ""),
        markdown,
        format!("[[{}]]", join(", ", "], [")),
        format!("[[{}]]", join(", ", "],\n [").replace('0', "null")),
        format!("[[\"{}\"]]", join("\", \"", "\"], [\"").replace('0', "")),
        format!("[[\"{}\"]]", join("\",\"", "\"],[\"").replace('0', ".")),
        format!("[\"{}\"]", rows("\", \"")),
        lines81,
        cells.iter().map(|&c| char::from_u32(c as u32 - 0x30 + 0xFF10).unwrap()).collect(),
        format!("\u{feff}\n\n  {}  \n", rows("\n")),
    ] {
        assert_eq!(parse(&text).map(|g| one_line(&g)), Ok(zeros.clone()), "{text}");
    }
    // A row without clues, written with dashes, is not a border.
    let empty_row = "123456789\n---------\n456789123\n".to_string() + &"---------\n".repeat(6);
    assert_eq!(parse(&empty_row).unwrap()[9..18], [0; 9]);
}

#[test]
fn unclear_layouts_are_errors() {
    for (text, expected) in [
        ("".to_string(), "The puzzle is empty."),
        (" \n\t".into(), "The puzzle is empty."),
        ("- | -".into(), "There are no digits"),
        (WIKI[..80].into(), "Found 80 cells, but a 9x9 Sudoku has 81."),
        (WIKI.to_string() + ".", "Found 82 cells"),
        (WIKI.repeat(2), "This looks like 2 puzzles."),
        ("1234/3412/2143/4321".into(), "This is a 4x4 grid."),
        // 81 cells, but one moved to the next row.
        (rows("\n").replacen("53..7....\n6", "53..7...\n.6", 1), "row 1 (\"53..7...\") has 8, row 2 (\".6..195...\") has 10."),
        (rows("\n").replace('.', ""), "the empty cells are not marked"),
        // Spaces lost at the ends of the rows.
        (rows("\n").replace('.', " ").lines().map(str::trim).collect::<Vec<_>>().join("\n"), "the empty cells are not marked"),
        (rows("\n").replacen('.', "é", 1), "Unexpected character \"é\" in line 1."),
        (rows("\n").replacen("6..", "6.😀", 1), "Unexpected character \"😀\" in line 2."),
        ("Puzzle: ".to_string() + WIKI, "Unexpected character \"P\" in line 1."),
        ("5,3,,,7,,,\n6,,,1,9,5,,,".into(), "row 1 (\"5,3,,,7,,,\") has 8."),
        (".".repeat(MAX_CHARS + 1), "The puzzle is 10001 characters long; the limit is 10000."),
        (".".repeat(MAX_CHARS), "Found 10000 cells"),
    ] {
        let e = error(&text);
        assert!(e.contains(expected), "{text:?}\n{e}");
    }
}

#[test]
fn hints_and_texts() {
    let r = solve(WIKI).unwrap();
    let h = r.hint().unwrap();
    assert_eq!(WIKI_SOLVED.as_bytes()[(h.row - 1) * 9 + h.column - 1] - b'0', h.digit);
    let text = r.text(Show::Hint);
    assert!(text.contains("1. r") && !text.contains("One line"), "{text}");
    let text = r.text(Show::Steps);
    assert!(text.contains("5 3 4 | 6 7 8 | 9 1 2\n6 7 2 | 1 9 5 | 3 4 8\n1 9 8 | 3 4 2 | 5 6 7\n------+-------+------\n"), "{text}");
    assert!(text.contains("\n51. ") && !text.contains("\n52. "), "51 empty cells, singles only: {text}");
    assert!(!r.text(Show::Solution).contains("Steps"));

    // The techniques end before the grid is full, and the text says so.
    // From top95.txt, solved as above; not even its first digit can be explained.
    let r = solve("9.4..5...25.6..1..31......8.7...9...4..26......147....7.......2...3..8.6.4.....9.").unwrap();
    let known = "964815237258637149317924658872159364495263781631478925783596412529341876146782593";
    assert_eq!(r.hardest(), Some("search"));
    assert!(r.steps().last().unwrap().contains("found by search"));
    let h = r.hint().unwrap();
    assert!(h.steps.last().unwrap().contains("found by search"));
    assert_eq!(known.as_bytes()[(h.row - 1) * 9 + h.column - 1] - b'0', h.digit);

    let r = solve(WIKI_SOLVED).unwrap();
    assert_eq!(r.text(Show::Hint), "This grid is already complete and correct.");
    assert!(r.hint().is_none() && r.hardest().is_none());
    assert!(Show::parse("all").is_err());
}
