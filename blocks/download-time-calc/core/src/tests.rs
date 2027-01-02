use super::*;

fn ok(size: &str, speed: &str, time: &str) -> Outcome {
    calculate(size, speed, time).unwrap_or_else(|e| panic!("{size} | {speed} | {time}: {e}"))
}

fn err(size: &str, speed: &str, time: &str) -> String {
    match calculate(size, speed, time) {
        Ok(o) => panic!("{size} | {speed} | {time}: {}", o.report()),
        Err(e) => e,
    }
}

fn notes(o: &Outcome) -> String {
    o.notes.join("\n")
}

// Source: the order for this tool (factory backlog)
#[test]
fn order_values() {
    for (size, speed, seconds, answer) in [
        ("50 GB", "100 Mbit/s", 4000.0, "1 h 6 min 40 s"),
        ("50 GiB", "100 Mbit/s", 4294.967296, "about 1 h 11 min 35 s"),
        ("1 GB", "10 MB/s", 100.0, "1 min 40 s"),
        ("1 TB", "1 Gbit/s", 8000.0, "2 h 13 min 20 s"),
    ] {
        let o = ok(size, speed, "");
        assert_eq!((o.seconds, o.answer.as_str()), (seconds, answer), "{size} {speed}");
    }
}

// Source: worked examples on mbpstombs.com/download-time-calculator (read 2027-01-02)
#[test]
fn published_mbpstombs() {
    for (size, speed, answer) in [
        ("1 GB", "100 Mbps", "1 min 20 s"),
        ("10 GB", "100 Mbps", "13 min 20 s"),
        ("2 GB", "50 Mbps", "5 min 20 s"),
        ("6.2 GB", "100 Mbps", "8 min 16 s"),
        ("10 GB", "80 Mbps", "16 min 40 s"),
    ] {
        assert_eq!(ok(size, speed, "").answer, answer);
    }
}

// Source: omnicalculator.com/other/download-time (read 2027-01-02): 640 s, "3.7 hours", "1.5 hours"
#[test]
fn published_omni() {
    assert_eq!(ok("400 MB", "5 Mbps", "").answer, "10 min 40 s");
    assert_eq!(format!("{:.1}", ok("20 GB", "12 Mbps", "").seconds / 3600.0), "3.7");
    assert_eq!(format!("{:.1}", ok("20 GB", "30 Mbps", "").seconds / 3600.0), "1.5");
}

// Source: GNU coreutils, `numfmt --from=iec-i 50Gi 1Ti 700Mi`; SI prefixes from the SI Brochure
#[test]
fn prefixes() {
    for (size, bytes) in [("50 GiB", 53687091200.0), ("1 TiB", 1099511627776.0), ("700 MiB", 734003200.0), ("1 EB", 1e18), ("1 PB", 1e15), ("1 kB", 1e3), ("1 KB", 1e3), ("8 kbit", 1e3)] {
        let o = ok(size, "1 Mbit/s", "");
        assert_eq!((o.size_bytes, o.size_bits), (bytes, bytes * 8.0), "{size}");
    }
}

// Source: 120 random cases from a separate Python script (fractions.Fraction, datetime.timedelta)
#[test]
fn python_reference() {
    let mut count = 0;
    for line in include_str!("python_cases.txt").lines() {
        let f: Vec<&str> = line.split('|').collect();
        let o = ok(f[0], f[1], f[2]);
        let got = match o.solved_for {
            Solved::Time => o.seconds,
            Solved::Speed => o.bits_per_second,
            Solved::Size => o.size_bits,
        };
        let want: f64 = f[3].parse().unwrap();
        assert!((got - want).abs() <= want * 1e-15, "{line}: {got}");
        if f[4] != "-" {
            let parts: Vec<&str> = f[4].split(':').collect();
            let names = [if parts[0] == "1" { "day" } else { "days" }, "h", "min", "s"];
            let text: Vec<String> = parts.iter().zip(names).filter(|(p, _)| **p != "0").map(|(p, n)| format!("{} {n}", gizza_ai_number_text::group(p))).collect();
            assert_eq!(o.answer.trim_start_matches("about "), text.join(" "), "{line}");
        }
        count += 1;
    }
    assert_eq!(count, 120);
}

#[test]
fn report() {
    assert_eq!(
        ok("50 GiB", "100 Mbit/s", "").report(),
        "Transfer time: about 1 h 11 min 35 s\n\nSize: 50 GiB ≈ 53.6871 GB ≈ 429.497 Gbit\nSpeed: 100 Mbit/s = 12.5 MB/s ≈ 11.9209 MiB/s\nTime: about 4,294.97 s ≈ 1 h 11 min 35 s\nCalculation: 429,496,729,600 bits ÷ 100,000,000 bit/s ≈ 4,294.97 s\n\nNotes\n- Real transfers usually take longer: this is the time at full speed, without protocol overhead, slow disks or other traffic."
    );
    assert_eq!(ok("45 GB", "", "1 h").answer, "100 Mbit/s (12.5 MB/s)");
    assert_eq!(ok("", "100 Mbit/s", "1 h").answer, "45 GB (41.9095 GiB)");
    assert!(notes(&ok("", "100 Mbit/s", "1 h")).contains("shows this as about 41.9 GB"));
    assert!(notes(&ok("50 GB", "100 Mbit/s", "")).contains("for a size read in Windows the time is about 1 h 11 min 35 s."));
}

// Ambiguous 1: bits or bytes. The note has the answer for the other reading.
#[test]
fn bits_or_bytes_speed() {
    for speed in ["100 mbps", "100 mb/s", "100mbps", "100 megs", "100 megs/s", "100 mb per second", "100 Mb/s", "100 Mbps", "100 Mbit", "100 megabits per second", "100 MBit/s", "100 MBIT/S", "100 Mbit / sec"] {
        assert_eq!(ok("50 GB", speed, "").seconds, 4000.0, "{speed}");
    }
    for speed in ["100 mbps", "100 mb/s", "100 megs"] {
        assert!(notes(&ok("50 GB", speed, "")).contains("1 byte is 8 bits: for megabytes per second (MB/s) the time is 8 min 20 s."), "{speed}");
    }
    for speed in ["100 MB/s", "100 mB/s", "100 MB per second", "100 megabytes/s", "100 Mbyte/s"] {
        let o = ok("50 GB", speed, "");
        assert_eq!((o.seconds, notes(&o).contains("8 bits")), (500.0, false), "{speed}");
    }
    for speed in ["100 MBPS", "100 MB/S", "100 KB/S", "100 MB PER SECOND"] {
        assert!(err("50 GB", speed, "").contains("all capitals"), "{speed}");
    }
    assert!(err("50 GB", "10 gb/h", "").contains("Write \"10 GB/h\" for bytes or \"10 Gbit/h\" for bits"));
    for speed in ["100 MB", "100 mb", "100 Mb", "100 megabytes"] {
        assert!(err("50 GB", speed, "").contains("is an amount, not a speed. Write \"100 Mbit/s\""), "{speed}");
    }
}

#[test]
fn bits_or_bytes_size() {
    for size in ["50 GB", "50 gb", "50gB", "50 gigs", "50 gigabytes", "50 Gbyte", "50,000 MB", "5e10 B", "50000000000 bytes"] {
        assert_eq!(ok(size, "100 Mbit/s", "").seconds, 4000.0, "{size}");
    }
    for size in ["50 gb", "50 gigs"] {
        assert!(notes(&ok(size, "100 Mbit/s", "")).contains("was read as gigabytes (GB), as file sizes are given. 1 byte is 8 bits: for gigabits (Gbit) the time is 8 min 20 s."), "{size}");
    }
    let o = ok("50 Gb", "100 Mbit/s", "");
    assert_eq!(o.seconds, 500.0);
    assert!(notes(&o).contains("because of the small b. 1 byte is 8 bits: for gigabytes (GB) the time is 1 h 6 min 40 s."));
    assert!(err("500 b", "1 Mbit/s", "").contains("can be bits or bytes"));
    assert!(err("100 Mbit/s", "50 GB", "").contains("is a speed, not a size"));
}

// Ambiguous 2: a plan with two speeds
#[test]
fn two_speeds() {
    for speed in ["100/20", "100/20 Mbit/s", "100 / 20 Mbps"] {
        assert!(err("50 GB", speed, "").contains("100 down and 20 up. Enter the one you need: \"100 Mbit/s\""), "{speed}");
    }
    assert!(err("50 GB", "100Mbps/20Mbps", "").contains("more than one number"));
    for speed in ["100 Mbit/s 20 Mbit/s", "100 20 Mbit/s", "100 down 20 up", "100-200 Mbit/s", "up to 100 Mbit/s", "100 Mbit/s (fiber)", "~100 Mbit/s", "100 Mbit/s/s", "100 Mbps/s", "100 Mbaud", "100 G", "100M", "100 Mbs"] {
        err("50 GB", speed, "");
    }
}

// Ambiguous 3: no unit
#[test]
fn no_unit() {
    assert!(err("50", "100 Mbit/s", "").contains("size: \"50\" has no unit. Write \"50 GB\""));
    assert!(err("50 GB", "100", "").contains("speed: \"100\" has no unit. Write \"100 Mbit/s\""));
    assert!(err("50 GB", "", "90").contains("time: \"90\" has no unit. Write \"90 min\""));
}

// Ambiguous 4: commas, points and spaces
#[test]
fn separators() {
    let seconds = |size: &str| ok(size, "8 Mbit/s", "").seconds;
    assert_eq!((seconds("1,500 MB"), seconds("1.500 MB"), seconds("1,5 MB"), seconds("1.500,5 MB"), seconds("0,125 MB")), (1500.0, 1.5, 1.5, 1500.5, 0.125));
    assert!(notes(&ok("1,500 MB", "8 Mbit/s", "")).contains("was read as 1500, with the comma as a thousands separator"));
    assert!(notes(&ok("1.500 MB", "8 Mbit/s", "")).contains("If you mean 1500"));
    assert!(notes(&ok("200,00 MB", "8 Mbit/s", "")).contains("was read as 200.00, with the comma as the decimal mark"));
    for size in ["2000,000 MB", "1 500 MB", "1\u{a0}500 MB", "1/2 GB", "1_000 MB", "0x10 GB", "1O GB", "50, GB", "1.2.3 GB", "50 GB 20 MB", "50 GB (net)", "about 5 GB", "50 G", "50 GB.", "3 x 50 GB", "5-10 GB", "½ GB", "0 GB", "-5 GB", "50 Mo", "50 GBs", "GB", "1e400 GB", "1e-30 B", "1001 EB"] {
        err(size, "8 Mbit/s", "");
    }
}

// Ambiguous 5: 1:30, 1h30, 1.30 h, 5 m
#[test]
fn times() {
    for (time, seconds) in [
        ("1 h 30 min", 5400.0), ("1h30m", 5400.0), ("1h30", 5400.0), ("1 h 30", 5400.0), ("90 min", 5400.0), ("1.5 h", 5400.0), ("1:30", 5400.0), ("1:30:00", 5400.0),
        ("1:30 h", 5400.0), ("1:30 min", 90.0), ("1 hour, 30 minutes", 5400.0), ("1 hour and 30 minutes", 5400.0), ("5400 s", 5400.0), ("1.30 h", 4680.0),
        ("2 days", 172800.0), ("1 week", 604800.0), ("1 d 4 h", 100800.0), ("500 ms", 0.5), ("5 m", 300.0), ("5min30", 330.0), ("36:00:00", 129600.0), ("1H 30MIN", 5400.0),
    ] {
        assert_eq!(ok("", "1 Mbit/s", time).seconds, seconds, "{time}");
    }
    let note = |time: &str| notes(&ok("", "8 Mbit/s", time));
    assert!(note("1:30").contains("hours and minutes (1 h 30 min). If it is minutes and seconds (1 min 30 s), the amount is 90 MB"));
    assert!(note("1h30").contains("was read as 30 min"));
    assert!(note("1.30 h").contains("If you mean 1 h 30 min, the amount is 5.4 GB"));
    assert!(note("5 m").contains("was read as minutes"));
    for time in ["1:75", "1:5", "1:30:75", "1:2:3:4", "1:30 s", ":30", "1h90", "1h5", "1d12", "1.5 h 30 min", "30 min 1 h", "1 h 2 h", "1 month", "2 years", "5 M", "PT1H30M", "1-2 h", "0 s", "0:00", "-1 h", "overnight", "1 h 30 min 15 x", "0.5 ms", "36501 days", "1 h,", "1 h and"] {
        err("", "1 Mbit/s", time);
    }
}

#[test]
fn which_fields() {
    for (a, b, c) in [("", "", ""), ("", "1 MB/s", ""), ("", " ", "1 h")] {
        assert!(answer_for(a, b, c).unwrap_err().contains("Fill in two"));
        assert!(err(a, b, c).contains("Fill in two"));
    }
}

// 50 GB at 100 Mbit/s takes 4000 s. In 3600 s it needs 4e11 ÷ 3600 = 111.111 Mbit/s.
#[test]
fn all_three() {
    let check = |time: &str| { let o = ok("50 GB", "100 Mbit/s", time); (o.seconds, o.fits, o.check.unwrap()) };
    assert_eq!(check("1 h 30 min"), (4000.0, Some(true), "It fits in 1 h 30 min, with 23 min 20 s to spare.".into()));
    assert_eq!(check("1 h"), (4000.0, Some(false), "It does not fit in 1 h: that needs about 111.111 Mbit/s (13.8889 MB/s).".into()));
    assert_eq!(check("4000 s").2, "It fits in 1 h 6 min 40 s, with no time to spare.");
    assert!(notes(&ok("50 GB", "100 Mbit/s", "1:30")).contains("If it is minutes and seconds (1 min 30 s), it does not fit in 1 min 30 s: that needs about 4.44444 Gbit/s"));
    assert!(err("50 GB", "100 Mbit/s", "90").starts_with("time: "));
}

// mbpstombs.com again: 1 GB at 100 Mbps is 1m 20s
#[test]
fn only_size() {
    let Answer::Table(t) = answer_for("1 gb", "", " ").unwrap() else { panic!() };
    assert_eq!(t.rows[3], ("100 Mbit/s".into(), "1 min 20 s".into(), 80.0));
    assert!(t.notes[0].contains("for gigabits (Gbit) the time at 100 Mbit/s is 10 s."));
    assert!(answer_for("1 gb", "", "").unwrap().report().contains("\n1 Gbit/s: 8 s\n"));
    assert!(answer_for("1", "", "").unwrap_err().starts_with("size: \"1\" has no unit"));
}

// 10 MB/min is 1,333,333.33… bit/s, so the line with the rounded value has no "=".
#[test]
fn rounded_calculation() {
    assert_eq!(ok("", "10 MB/min", "1 day").calculation, "1,333,333.333333 bit/s × 86,400 s ≈ 115,200,000,000 bits");
}

#[test]
fn rounding_and_limits() {
    // Just below a minute must not become "60 s", and 999.9999 not "1000 Mbit/s".
    assert_eq!(ok("59.999 MB", "8 Mbit/s", "").answer, "about 1 min");
    assert_eq!(ok("32.768 MB", "8 Mbit/s", "").answer, "about 32.77 s");
    assert_eq!(ok("3599.7 MB", "8 Mbit/s", "").answer, "about 1 h");
    assert!(ok("1 GB", "999.9999999 Mbit/s", "").speed.starts_with("about 1 Gbit/s"));
    assert_eq!(ok("0.3 MB", "", "1 s").answer, "2.4 Mbit/s (300 kB/s)");
    for (a, b, c) in [("1000 EB", "1 bit/s", ""), ("1 bit", "1000 Pbit/s", ""), ("1 bit", "", "36500 days"), ("1000 EB", "", "1 ms"), ("", "1000 Pbit/s", "36500 days"), ("", "1 bit/s", "1 ms")] {
        let o = ok(a, b, c);
        assert!(!o.report().contains(" 0 ") && o.report().len() < 1500, "{}", o.report());
    }
}

#[test]
fn hostile_text() {
    let long = "9".repeat(200_000);
    for text in ["é😀\u{301}\u{202e}", "５０ GB", "50 ГБ", "50 µB", "50 GB\0", "\u{feff}", "1 İB/s", "1 per ", "1 İ per s", "5 ßps", "1 ébps", "+", "-", ".", ",", "1e", "1e+", "'", ":", long.as_str()] {
        for (a, b, c) in [(text, "1 Mbit/s", ""), ("1 MB", text, ""), ("1 MB", "", text)] {
            assert!(err(a, b, c).chars().count() < 500, "{text}");
        }
    }
    assert_eq!(ok("\u{feff}50 GB ", "100\u{a0}Mbit/s", "").seconds, 4000.0);
}

#[test]
fn megabytes_without_a_slash_get_a_note() {
    let o = ok("1 GB", "100 MBps", "");
    assert_eq!(o.seconds, 10.0);
    assert!(notes(&o).contains("because of the capital B"), "{}", notes(&o));
    assert!(!notes(&ok("1 GB", "100 MB/s", "")).contains("capital B"));
}
