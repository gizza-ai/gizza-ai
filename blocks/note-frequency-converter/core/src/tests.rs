use super::*;

fn run(input: &str) -> Output {
    run_with(input, Options::default())
}

fn run_with(input: &str, options: Options) -> Output {
    convert(input, &options).unwrap_or_else(|e| panic!("{input}: {e}"))
}

fn error(input: &str) -> String {
    match convert(input, &Options::default()) {
        Ok(o) => panic!("{input} was accepted: {o:?}"),
        Err(e) => e,
    }
}

fn a4(a4: f64) -> Options {
    Options { a4, ..Options::default() }
}

fn close(got: f64, expected: f64, within: f64, what: &str) {
    assert!((got - expected).abs() <= within, "{what}: {got}, expected {expected}");
}

/// Lines of a reference file without its comments.
fn lines(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| l.split('\t').collect())
}

// ---- Expected values from outside this code ----

/// Source: Wikipedia, "Scientific pitch notation", table of note frequencies: 12 pitch classes in
/// octaves -1 to 10, with MIDI numbers. Every name, in both spellings, and back from the Hz.
#[test]
fn wikipedia_table() {
    let mut cells = 0;
    for row in lines(include_str!("reference/wikipedia_spn.txt")) {
        for (i, cell) in row[1..].iter().enumerate() {
            let octave = i as i32 - 1;
            let (hz, midi) = match cell.split_once(" (") {
                Some((hz, midi)) => (hz, Some(midi.trim_end_matches(')').parse::<i32>().unwrap())),
                None => (*cell, None),
            };
            let expected: f64 = hz.parse().unwrap();
            // Half a unit of the last printed digit.
            let unit = 0.5 * 10f64.powi(-(hz.split_once('.').unwrap().1.len() as i32));
            for name in row[0].split('/') {
                let r = run(&format!("{name}{octave}")).results.remove(0);
                close(r.frequency_hz, expected, unit * 1.001, name);
                assert_eq!((r.midi, r.cents), (midi, 0.0), "{name}{octave}");
                let plain = format!("{name}{octave}").replace('♯', "#").replace('♭', "b");
                assert_eq!(r.note, plain);
                let flats = plain.contains('b');
                let back = run_with(&format!("{hz} Hz"), Options { flats, ..Options::default() }).results.remove(0);
                assert_eq!((back.midi, back.note, back.cents), (midi, plain, 0.0), "{hz}");
            }
            if let Some(midi) = midi {
                close(run(&format!("MIDI {midi}")).results[0].frequency_hz, expected, unit * 1.001, "midi");
            }
            cells += 1;
        }
    }
    assert_eq!(cells, 144);
}

/// Source: tonal 6.20.1 and teoria 2.5.0, two JavaScript libraries, run on 70 random frequencies
/// with 7 tunings. teoria gives the nearest note and cents for the tuning; tonal's freqToMidi
/// always uses 440 Hz, so it is compared at 440.
#[test]
fn hz_to_note_like_tonal_and_teoria() {
    let mut count = 0;
    for l in lines(include_str!("reference/tonal_teoria_hz.txt")) {
        let options = a4(l[1].parse().unwrap());
        let r = run_with(&format!("{} Hz", l[0]), options).results.remove(0);
        let teoria = run_with(l[3], options).results.remove(0);
        close(r.cents, l[4].parse().unwrap(), 0.0101, l[0]);
        assert_eq!((r.note_frequency_hz, r.midi), (teoria.frequency_hz, teoria.midi), "{}", l[0]);
        let r = run(&format!("{} Hz", l[0])).results.remove(0);
        if let Some(midi) = r.midi {
            close(f64::from(midi) + r.cents / 100.0, l[2].parse().unwrap(), 0.0101, l[0]);
        }
        count += 1;
    }
    assert_eq!(count, 70);
}

/// Source: tonal 6.20.1, for names whose octave is easy to get wrong (E#, Cb, B#, double signs),
/// at A4 = 440 and 442.
#[test]
fn names_like_tonal() {
    let mut count = 0;
    for l in lines(include_str!("reference/tonal_names.txt")) {
        for (options, hz) in [(a4(440.0), l[2]), (a4(442.0), l[3])] {
            let r = run_with(l[0], options).results.remove(0);
            close(r.frequency_hz, hz.parse().unwrap(), 1e-6, l[0]);
            assert_eq!((r.midi, r.note.as_str()), (Some(l[1].parse().unwrap()), l[0]));
        }
        count += 1;
    }
    assert_eq!(count, 23);
}

/// Source: Wikipedia, "Scientific pitch notation": "C4 is one note above B3", "In equal
/// temperament Cb4 is the same frequency as B3", "middle C is always C4".
#[test]
fn octave_changes_at_c() {
    let o = run("B3 Cb4 C4 B#3");
    assert_eq!(o.results.iter().map(|r| r.midi.unwrap()).collect::<Vec<_>>(), [59, 59, 60, 60]);
    assert_eq!(o.results.iter().map(|r| r.same_as.as_deref()).collect::<Vec<_>>(), [None, Some("B3"), None, Some("C4")]);
}

/// Source: cmuse.org, "Frequency to Note Converter with Cents Error", table of reference
/// pitches: cents of each against A440. Its -203.91 for 392 Hz is left out: that is the ratio
/// 9/8, while 1200 * log2(392 / 440) is -199.98.
#[test]
fn reference_pitches_in_cents() {
    for (hz, note, cents) in [
        ("442", "A4", 7.85),
        ("443", "A4", 11.76),
        ("438", "A4", -7.89),
        ("435", "A4", -19.79),
        ("432", "A4", -31.77),
        ("415", "G#4", -101.27 + 100.0),
    ] {
        let r = run(hz).results.remove(0);
        assert_eq!(r.note, note);
        close(r.cents, cents, 0.0051, hz);
    }
}

/// Source: sengpielaudio.com, "Note names of musical notes keyboard piano frequencies": key 1 is
/// A0 with 27.5000 Hz, B0 30.8677 Hz, G1 48.99 Hz, A#1 58.27 Hz.
#[test]
fn sengpiel_table() {
    let o = run("A0, B0, G1, A#1");
    for (r, (hz, within)) in o.results.iter().zip([(27.5, 1e-9), (30.8677, 5e-5), (48.99, 0.0099), (58.27, 0.005)]) {
        close(r.frequency_hz, hz, within, &r.input);
    }
}

// ---- Behaviour ----

#[test]
fn middle_c_by_maker() {
    for (middle_c, name, a) in [(3, "C3", "A3"), (4, "C4", "A4"), (5, "C5", "A5")] {
        let options = Options { middle_c, ..Options::default() };
        let o = run_with(&format!("{name}, 440, MIDI 60, MIDI 0"), options);
        assert_eq!(o.middle_c, name);
        assert_eq!(o.results[0].midi, Some(60));
        close(o.results[0].frequency_hz, 261.6256, 0.00005, name); // Wikipedia table
        assert_eq!((o.results[1].note.as_str(), o.results[2].note.as_str()), (a, name));
        assert_eq!(o.results[3].note, format!("C{}", middle_c - 5));
        // What comes out can go in again.
        assert_eq!(run_with(&o.results[3].note, options).results[0].midi, Some(0));
    }
}

#[test]
fn accepted_forms() {
    for (input, midi, cents) in [
        ("a4", 69, 0.0),
        ("  A4  ", 69, 0.0),
        ("bb3", 58, 0.0),
        ("B♭3", 58, 0.0),
        ("Bbb3", 57, 0.0),
        ("B𝄫3", 57, 0.0),
        ("C♮4", 60, 0.0),
        ("Fx4", 67, 0.0),
        ("C#4/Db4", 61, 0.0),
        ("C♯4 / D♭4", 61, 0.0),
        ("C#/Db4", 61, 0.0),
        ("B#4/C5", 72, 0.0),
        ("C−1", 0, 0.0),
        ("A4 +20 cents", 69, 20.0),
        ("A4+20cents", 69, 20.0),
        ("A4 + 20 cents", 69, 20.0),
        ("A4 −20.5 ct", 69, -20.5),
        ("A4 -20c", 69, -20.0),
        ("A4 +70 cents", 70, -30.0),
        ("A4 +1200 cents", 81, 0.0),
        ("440", 69, 0.0),
        ("440Hz", 69, 0.0),
        ("440 hertz", 69, 0.0),
        (".44 kHz", 69, 0.0),
        ("0.44k", 69, 0.0),
        ("440 Hz +20 cents", 69, 20.0),
        ("midi69", 69, 0.0),
        ("MIDI: 69", 69, 0.0),
        ("MIDI note number 69", 69, 0.0),
        ("MIDI #69", 69, 0.0),
        ("MIDI 69.25", 69, 25.0),
    ] {
        let o = run(input);
        assert_eq!(o.results.len(), 1, "{input}");
        assert_eq!((o.results[0].midi, o.results[0].cents), (Some(midi), cents), "{input}");
    }
}

/// Inputs that a person could mean in two ways: refused with both spellings, or read one way
/// with a note that says so.
#[test]
fn two_readings() {
    for (input, message) in [
        ("1,500", "can be read in more than one way"),
        ("442,5", "Use a point for decimals (442.5)"),
        ("440,880", "a space after the comma"),
        ("1 500", "could be 1500 or 2 entries"),
        ("2 093.5 Hz", "could be 2093"),
        ("82 110", "commas between the entries: 82, 110"),
        ("1\u{202f}500 Hz", "could be 1500"),
        ("MIDI 60 64", "could be MIDI 64 or 64 Hz"),
        ("A", "has no octave, so its frequency is unknown: write A4"),
        ("Bb", "write Bb4"),
        ("C 4", "write C4 without a space"),
        ("BB3", "a flat is a small b (Ab3)"),
        ("A4 +20", "a number without a unit"),
        ("C4-5", "a number without a unit"),
        ("A4 50 cents", "needs a note and a sign: A4 +50 cents or A4 -50 cents"),
        ("A4=432", "looks like a tuning"),
        ("A4 = 432 Hz", "looks like a tuning"),
        ("A432", "432 is no octave"),
        ("C-4", "C4 if the dash only separates"),
        ("C4-E4", "Ranges are not supported"),
        ("C4 – E4", "Ranges are not supported"),
        ("440 mHz", "megahertz or millihertz"),
        ("H4", "write B for H"),
        ("La4", "write A and the octave"),
        ("Do4", "write C and the octave"),
        ("c'", "Helmholtz"),
        ("C#4/D4", "two different notes"),
    ] {
        let e = error(input);
        assert!(e.contains(message), "{input}: {e}");
    }
    for (input, readings, note) in [
        ("60", 1, "60 was read as Hz. For the MIDI note number, write \"MIDI 60\" (C4, 261.6256 Hz)."),
        ("60, 64, 67", 3, "60, 64 and 67 were read as Hz."),
        ("A4 432", 2, "was read as two entries, the note A4 and 432 Hz"),
        ("1.500", 1, "1.500 was read as 1.5 Hz, with a decimal point. For 1500 Hz write 1500."),
        ("A-1", 1, "A-1 was read as octave -1. If the dash only separates, write A1."),
        ("A4 +50 cents", 1, "A4 +50 cents lies halfway between two notes"),
    ] {
        let o = run(input);
        assert_eq!(o.results.len(), readings, "{input}");
        assert!(o.notes.iter().any(|n| n.contains(note)), "{input}: {:?}", o.notes);
    }
    // Clear input gets no note, and a list of frequencies stays a list.
    for input in ["60 Hz", "MIDI 60", "261.626", "220 440 880", "440", "A4, C5"] {
        assert_eq!(run(input).notes, [""; 0], "{input}");
    }
    assert_eq!(run("82 110 147 196 247 330").results.len(), 6);
    assert_eq!(run("A4,442").results.len(), 2);
}

#[test]
fn invalid() {
    for (input, message) in [
        ("", "The input is empty. Write a note with its octave"),
        (" ,;\n", "empty"),
        ("0", "write \"MIDI 0\""),
        ("0 Hz", "outside the range of 1 to 100000 Hz"),
        ("-440", "must be positive"),
        ("+", "has a sign"),
        ("C4 +", "Could not read"),
        ("0.5", "outside the range"),
        ("100000.1", "outside the range"),
        ("C14", "outside the range"),
        ("MIDI 128", "from 0 to 127"),
        ("MIDI -1", "needs a number"),
        ("MIDI", "needs a number"),
        ("MIDI C4", "needs a number"),
        ("MIDI 60 MIDI", "needs a number"),
        ("1.2.3", "more than one decimal point"),
        ("1e3", "Could not read"),
        ("5 bananas", "Could not read"),
        (".", "Could not read"),
        ("C###4", "accidentals"),
        ("C#b4", "accidentals"),
        ("A4#", "before the octave"),
        ("C4E4G4", "Put a comma or a space"),
        ("X4", "Could not read"),
        ("A4 +1201 cents", "at most 1200 cents"),
        ("é😀", "Could not read \"é😀\""),
        ("A😀", "Could not read"),
        ("\u{202e}4A", "Could not read \"4A\""),
        ("4😀", "Could not read"),
        ("A4+😀", "Could not read"),
        ("A4/", "Could not read"),
        ("/", "Could not read"),
        ("/A4", "Could not read"),
        ("mıdi 4", "Could not read"),
    ] {
        let e = error(input);
        assert!(e.contains(message), "{input}: {e}");
    }
    for a in [0.0, -440.0, 299.9, 600.1, f64::NAN, f64::INFINITY] {
        assert!(convert("A4", &a4(a)).unwrap_err().starts_with("a4 must be from 300 to 600 Hz"));
    }
    assert!(run_with("A4", a4(300.0)).results[0].frequency_hz == 300.0);
    assert!(run_with("A4", a4(600.0)).results[0].frequency_hz == 600.0);
}

#[test]
fn limits() {
    assert_eq!(run(&"A4 ".repeat(500)).results.len(), 500);
    assert!(error(&"A4 ".repeat(501)).contains("at most 500"));
    let exact = format!("A4{}", " ".repeat(MAX_CHARS - 2));
    assert_eq!(run(&exact).results.len(), 1);
    assert!(error(&(exact + " ")).contains("at most 10000 characters"));
    assert!(error(&"4".repeat(9000)).contains("too long"));
    assert!(error(&"x".repeat(9000)).len() < 200);
    assert_eq!(run("1 Hz, 100 kHz").results.iter().map(|r| r.midi).collect::<Vec<_>>(), [None, None]);
}

/// 440.12344996 has 440.12345 as its 6-decimal form, which would round up to 440.1235.
#[test]
fn rounds_once() {
    assert!(run("440.12344996").report(&Options::default()).starts_with("440.1234 Hz"));
}

#[test]
fn reports() {
    let report = |input: &str, options: Options| run_with(input, options).report(&options);
    assert_eq!(
        report("450 Hz", a4(440.0)),
        "450 Hz is nearest to A4, 38.91 cents sharp\n\nA4 itself: 440 Hz\nMIDI note number: 69\nTuning: A4 = 440 Hz and middle C = C4"
    );
    assert_eq!(
        report("C#4", a4(442.0)),
        "C#4 / Db4 is 278.4426 Hz\n\nMIDI note number: 61\nTuning: A4 = 442 Hz and middle C = C4"
    );
    let options = Options { middle_c: 3, flats: true, ..a4(432.0) };
    assert_eq!(
        report("C3, 450 Hz, MIDI 61, 17000 Hz", options),
        [
            "4 entries converted with A3 = 432 Hz and middle C = C3.",
            "",
            "Input             Hz  Note        Cents  MIDI",
            "C3          256.8687  C3              0    60",
            "450 Hz      450.0000  Bb3 / A#3  -29.33    70",
            "MIDI 61     272.1429  Db3 / C#3       0    61",
            "17000 Hz  17000.0000  Db9 / C#9  -41.97     -",
        ]
        .join("\n")
    );
}
