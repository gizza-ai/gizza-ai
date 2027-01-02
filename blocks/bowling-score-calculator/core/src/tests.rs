use super::*;

fn sheet(text: &str) -> Sheet {
    score(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn one(text: &str) -> Game {
    sheet(text).games.remove(0)
}

fn totals(text: &str) -> Vec<Option<u32>> {
    one(text).frames.iter().map(|f| f.total).collect()
}

fn full(text: &str) -> Vec<u32> {
    totals(text).into_iter().map(Option::unwrap).collect()
}

#[track_caller]
fn error(text: &str, part: &str) {
    match score(text) {
        Ok(s) => panic!("{text} was read as:\n{}", s.report()),
        Err(e) => assert!(e.contains(part), "{text}: {e}"),
    }
}

#[track_caller]
fn note(text: &str, part: &str) {
    let notes = sheet(text).notes;
    assert!(notes.iter().any(|n| n.contains(part)), "{text}: {notes:?}");
}

// Source: the sample score sheet in "USBC Playing Rules and Commonly Asked Questions", chapter 2,
// rule 3b (bookofthrees.com/media/Rules_USBC.pdf): running totals 30 to 180, with a foul.
#[test]
fn usbc_rulebook_sheet() {
    assert_eq!(full("X X X 72 8/ F9 X 7/ 9- XX8"), [30, 57, 76, 85, 95, 104, 124, 143, 152, 180]);
}

// Source: bowl.com/keeping-score (USBC), the walk-through from start to finish.
#[test]
fn usbc_walk_through() {
    let expected = [8, 21, 29, 38, 46, 66, 86, 114, 134, 150];
    assert_eq!(full("8- 5/ 35 81 71 X 9/ X X 8/6"), expected);
    assert_eq!(full("8 0 5 5 3 5 8 1 7 1 10 9 1 10 10 8 2 6"), expected);
}

// Source: miniwebtool.com/bowling-score-calculator, the table with example games.
#[test]
fn published_games() {
    assert_eq!(one("X X X X X X X X X X X X").score, 300);
    assert_eq!(one("X 9/ X 9/ X 9/ X 9/ X 9/X").score, 200);
    assert_eq!(one("9/ 9/ 9/ 9/ 9/ 9/ 9/ 9/ 9/ 9/9").score, 190);
    assert_eq!(one("-- -- -- -- -- -- -- -- -- --").score, 0);
}

// Source: the values in the task; the running totals come from the Python scorer.
#[test]
fn known_games() {
    assert_eq!(full("X 7/ 9- X -8 8/ -6 X X X81"), [20, 39, 48, 66, 74, 84, 90, 120, 148, 167]);
    assert_eq!(full("14 45 6/ 5/ X -1 7/ 6/ X 2/6"), [5, 14, 29, 49, 60, 61, 77, 97, 117, 133]);
    assert_eq!(one("5/5/5/5/5/5/5/5/5/5/5").score, 150);
    assert_eq!(one(&"5 ".repeat(21)).score, 150);
    assert_eq!(one("9- 9- 9- 9- 9- 9- 9- 9- 9- 9-").score, 90);
    assert_eq!(one("XXXXXXXXXXX9").score, 299);
    assert_eq!(one("-/ -/ -/ -/ -/ -/ -/ -/ -/ -/-").score, 100);
}

// Source: an independent Python scorer (each ball times the open bonuses; the highest and lowest
// score by trying every pin count for every ball that is left), 400 random games.
#[test]
fn python_cases() {
    let mut n = 0;
    for case in include_str!("python_cases.txt").lines() {
        let parts: Vec<&str> = case.split(';').collect();
        let [text, frames, so_far, waiting, highest, lowest] = parts[..] else { panic!("{case}") };
        let game = one(text);
        let show = |t: Option<u32>| t.map_or("?".to_string(), |t| t.to_string());
        assert_eq!(game.frames.iter().map(|f| show(f.total)).collect::<Vec<_>>().join(" "), frames, "{case}");
        assert_eq!(game.score.to_string(), so_far, "{case}");
        assert_eq!(game.waiting().iter().map(|(f, r)| format!("{f}:{r}")).collect::<Vec<_>>().join(" "), waiting, "{case}");
        let open = game.open.as_ref();
        assert_eq!((open.map_or("-".into(), |o| o.highest.to_string()), open.map_or("-".into(), |o| o.lowest.to_string())), (highest.to_string(), lowest.to_string()), "{case}");
        // The game as shown can be entered again.
        assert_eq!(one(&game.rolls).frames, game.frames, "{case}");
        n += 1;
    }
    assert_eq!(n, 400);
}

#[test]
fn unfinished() {
    // By hand: 10 + 7 + 3 = 20, 10 + 9 = 19. Highest: 20 + 19 + (10 + 10) + 7 × 30.
    let game = one("X 7/ 9");
    let open = game.open.clone().unwrap();
    assert_eq!((game.score, open.highest, open.lowest), (39, 269, 48));
    assert_eq!((open.next_frame, open.next_roll, open.standing), (3, 2, 1));
    assert!(game.waiting().is_empty());
    let game = one("X X");
    assert_eq!((game.score, game.waiting()), (0, vec![(1, 1), (2, 2)]));
    assert_eq!(game.open.unwrap().highest, 300);
    // In the tenth frame.
    let game = one("-- -- -- -- -- -- -- -- -- X9");
    let open = game.open.clone().unwrap();
    assert_eq!((open.highest, open.lowest, open.next_roll, open.standing), (20, 19, 3, 1));
    assert_eq!(game.waiting(), [(10, 1)]);
    assert_eq!(one("-- -- -- -- -- -- -- -- -- 9/").open.unwrap().standing, 10);
}

#[test]
fn tenth_frame() {
    const NINE: &str = "-- -- -- -- -- -- -- -- -- ";
    for (last, expected) in [("X9/", 20), ("X 9 /", 20), ("X 9/", 20), ("XX9", 29), ("XX 9", 29), ("X X 9", 29), ("X81", 19), ("X -/", 20), ("9/X", 20), ("9/ X", 20), ("X--", 10), ("XF/", 20), ("F/X", 20), ("81", 9)] {
        let game = one(&format!("{NINE}{last}"));
        assert_eq!((game.score, game.open), (expected, None), "{last}");
    }
    for (last, part) in [
        ("X95", "Frame 10: 5 pins after 9 is too many: only 1 pin is standing"),
        ("X 9 5", "Frame 10: 5 pins"),
        ("X/", "Frame 10: / cannot be the first roll after X"),
        ("XX/", "after XX"),
        ("9/ /", "after 9/"),
        ("X-X", "Frame 10: X cannot come right after -"),
        ("81 5", "Frame 10: the game is over after 81, but 1 more roll comes"),
        ("XXX 7/", "over after XXX, but 2 more rolls come"),
        ("9/9 1", "over after 9/9"),
    ] {
        error(&format!("{NINE}{last}"), part);
    }
    error("10 10 10 10 10 10 10 10 10 10 0 10 5", "Frame 10: the game is over after X-/");
}

#[test]
fn notations() {
    let expected = full("X 7/ 9- X -8 8/ -6 X X X81");
    for text in [
        "x 7/ 9- x -8 8/ -6 x x x81",
        "X7/9-X-88/-6XXX81",
        "X,7/,9-,X,-8,8/,-6,X,X,X81",
        "X | 7/ | 9- | X | -8 | 8/ | -6 | X | X | X81",
        "| X | 7 / | 9 - | X | - 8 | 8 / | - 6 | X | X | X 8 1 |",
        "X 7 / 9 - X - 8 8 / - 6 X X X 8 1",
        "X,,7,/,9,-,X,,-,8,8,/,-,6,X,,X,,X,8,1",
        "\tX\t7\t/\t9\t-\tX\t\t-\t8\t8\t/\t-\t6\tX\t\tX\t\tX\t8\t1",
        "X 7/ 9– X —8 8/ −6 X X X81",
        "× 7/ 9G × G8 8/ F6 XXX81",
        "\"X 7/ 9- X -8 8/ -6 X X X81\".",
        "Rolls: X 7/ 9- X -8 8/ -6 X X X81",
        "X 73 90 X 08 82 06 X X X81",
        "10 7 3 9 0 10 0 8 8 2 0 6 10 10 10 8 1",
        "10, 7, 3, 9, 0, 10, 0, 8, 8, 2, 0, 6, 10, 10, 10, 8, 1",
        "10 | 7 3 | 9 0 | 10 | 0 8 | 8 2 | 0 6 | 10 | 10 | 10 8 1",
    ] {
        assert_eq!(full(text), expected, "{text}");
    }
}

// Inputs that a person can mean in two ways: refused, or read with a note.
#[test]
fn two_meanings() {
    error("X 10 7/", "\"10\" is unclear");
    error("10 7/ 9-", "Write X for a strike, or 1- for 1 pin");
    error("X 7/ 9- 1081", "\"10\" in \"1081\" is unclear");
    error("10 45 63", "put a space between all of them: 10 7 3 9 0");
    error("7-2 8-1 X", "Frame 1: \"7-2\" is unclear. Write 7- 2 for a miss");
    error("X 7/2", "Frame 2: \"7/2\" is unclear. Write 7/ 2 for a spare");
    error("3 45 X", "Frame 1: there is only one roll, 3, before \"45\"");
    error("72 3 45", "Frame 2: there is only one roll, 3");
    error("10 0 | 7 3", "Frame 1: \"10 0\" has a second roll after a strike");
    error("X- 7/ 9-", "write only X");
    error("X\n7/\n9-", "can be one game or several games");
    error("3,,4,5", "empty place between two separators after \"3\"");
    error("X,,,7/", "empty place");
    error("1: X 7/", "could be rolls or a name");
    error("Frame 1: X\nFrame 2: 7/", "numbers one frame");
    error("Roll 1: 10 Roll 2: 7", "more than one colon");
    error("1 2 3 4 5 6 7 8 9 10", "numbers of the frames");
    note("10 10 10", "not as 1 pin and then none");
    note("10 0 3 4", "only fills the second box");
    note("0 10 3 4", "Frame 1: 0 and then 10 is a spare, not a strike");
    note("X 73 9-", "Frame 2: 7 and 3 are all ten pins, so this is a spare, 7/");
    error("167", "can be a total score or three rolls");
    error("167", "after the first frame: 16 7.");
    error("300", "can be a total score");
    error("Score: 90", "announces a total");
    note("90", "the rolls 9 and 0, not as a total score");
    note("X X X X X\n9- 9-", "put it on one line");
    assert_eq!(full("0 10 3 4"), [13, 20]);
    assert!(sheet("X 7/ 9- X -8 8/ -6 X X X81").notes.is_empty());
}

#[test]
fn errors() {
    error("", "no game to score");
    error(" \n\t\n", "no game to score");
    error("Anna:", "There are no rolls");
    error(": X", "no name before the colon");
    error("X 7/ 95", "Frame 3: 5 pins after 9 is too many: only 1 pin is standing");
    error("9 5", "Frame 1: 5 pins");
    error("/ 9-", "Frame 1: / cannot be the first roll");
    error("X // 9-", "Frame 2: / cannot be the first roll");
    error("7X", "Frame 1: X cannot come right after 7");
    error("-X 9-", "Write -/ if this roll took all");
    error("X 7/ 9O", "letter O");
    error("X 7/; 9-", "\";\" is not used here");
    error("Anna X 7/", "needs a colon");
    error("X 7/ (8)1", "is not a roll");
    error("X 7/ = 20", "\"=\" is not a roll");
    error("X7 2 81", "Frame 2: \"X7\" ends with the first roll");
    error("7.5 2", "\"7.5\" is not a roll");
    error("X 7/ 9é", "is not a roll");
    error("日本 X", "\"日本\" is not a roll");
    error("Anna: X 7/ 9-\nBen: 9 5", "Line 2 (Ben): Frame 1");
    error("X 7/ 9- 9-\nZ", "Line 2: \"Z\"");
    error(&format!("{}: X", "é".repeat(41)), "longer than 40");
    error(&"X ".repeat(5_001), "longer than 10000");
    error(&"A: X\n".repeat(51), "There are 51 lines");
    assert_eq!(sheet(&"A: X\n".repeat(50)).games.len(), 50);
    error(&"X".repeat(10_000), "over after XXX, but 9988 more rolls");
}

#[test]
fn several_games() {
    let s = sheet("Anna: X 7/ 9- X -8 8/ -6 X X X81\r\n\r\nJosé: X X\n9- 9- 9- 9- 9- 9- 9- 9- 9- 9-");
    assert_eq!(s.summary(), "Anna: Final score 167\nJosé: Not finished: 0 so far, highest possible 300\nLine 4: Final score 90");
    assert!(s.notes.is_empty());
}

#[test]
fn text() {
    assert_eq!(
        sheet("X 7/ 9- X").report(),
        "Not finished: 48 so far, highest possible 258

Frame  Rolls  Points             Total
    1  X      10 + 7 + 3 = 20       20
    2  7/     10 + 9 = 19           39
    3  9-     9 + 0 = 9             48
    4  X      10 + ? + ?             ?

Score so far       48 (3 complete frames)
Waiting for bonus  frame 4 (2 more rolls)
Highest possible   258, if every roll from here takes all the pins
Lowest possible    58, if every roll from here takes none
Next roll          frame 5, roll 1, 10 pins standing"
    );
}
