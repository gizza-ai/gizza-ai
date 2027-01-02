use super::*;

fn one(level: &str, disks: &str, groups: Option<i64>) -> Layout {
    match calculate(level, disks, groups).unwrap_or_else(|e| panic!("{level} {disks}: {e}")).outcome {
        Outcome::One(l) => l,
        Outcome::All(_) => panic!("{level} gave all"),
    }
}

fn error(level: &str, disks: &str, groups: Option<i64>) -> String {
    match calculate(level, disks, groups) {
        Ok(a) => panic!("{level} {disks} was accepted: {}", a.report()),
        Err(e) => e,
    }
}

fn text(level: &str, disks: &str, groups: Option<i64>) -> String {
    calculate(level, disks, groups).unwrap().report()
}

/// Number of disks and the smallest size in bytes.
fn read(disks: &str) -> (u64, u128) {
    let a = calculate("all", disks, None).unwrap_or_else(|e| panic!("{disks}: {e}")).array;
    (a.disks, a.smallest)
}

const TB: u128 = 1_000_000_000_000;

// Values given in the order for this tool
#[test]
fn order_values() {
    for (level, disks, groups, usable, shown, sure, best) in [
        ("6", "6x4TB", None, 16, "16 TB = 14.55 TiB", 2, 2),
        ("10", "6x4TB", None, 12, "12 TB = 10.91 TiB", 1, 3),
        ("50", "8x4TB", Some(2), 24, "24 TB = 21.83 TiB", 1, 2),
        ("60", "8x4TB", Some(2), 16, "16 TB = 14.55 TiB", 2, 4),
        ("5", "4, 4, 8 TB", None, 8, "8 TB = 7.28 TiB", 1, 1),
    ] {
        let l = one(level, disks, groups);
        assert_eq!((l.usable, l.guaranteed, l.best_case), (usable * TB, sure, best), "{level} {disks}");
        assert!(text(level, disks, groups).starts_with(&format!("Usable capacity: {shown}\n")), "{level} {disks}");
    }
}

// Table "4 drives of 4 TB" on zap-hosting.com/en/tools/server-tools/raid-calculator (read 2027-01-02)
#[test]
fn published_table() {
    for (level, shown, efficiency, sure, best) in [
        ("0", "16 TB = 14.55 TiB", 100.0, 0, 0),
        ("1", "4 TB = 3.64 TiB", 25.0, 3, 3),
        ("5", "12 TB = 10.91 TiB", 75.0, 1, 1),
        ("6", "8 TB = 7.28 TiB", 50.0, 2, 2),
        ("10", "8 TB = 7.28 TiB", 50.0, 1, 2),
    ] {
        let l = one(level, "4 x 4 TB", None);
        assert_eq!((capacity(l.usable).as_str(), l.efficiency, l.guaranteed, l.best_case), (shown, efficiency, sure, best));
    }
}

#[test]
fn published_examples() {
    // omnicalculator.com/other/raid: RAID 6 of 5 disks of 1 TB is 3 TB, 60%
    let l = one("6", "5x1TB", None);
    assert_eq!((l.usable, l.efficiency), (3 * TB, 60.0));
    // en.wikipedia.org/wiki/Nested_RAID_levels: three RAID 5 sets of 3 × 120 GB give 720 GB, and at most three disks may fail
    let l = one("50", "9x120GB", Some(3));
    assert_eq!((l.usable, l.best_case), (720_000_000_000, 3));
    // en.wikipedia.org/wiki/Standard_RAID_levels: RAID 0 of 120 GB and 320 GB is 240 GB
    assert_eq!(one("0", "120 GB, 320 GB", None).usable, 240_000_000_000);
    // SNIA DDF v1.2, 4.2.3: a multi mirror has the same data on three extents
    let l = one("1", "3x4TB", None);
    assert_eq!((l.usable, l.guaranteed), (4 * TB, 2));
}

// python_cases.txt: a separate Python script lays the strips out by the equations of SNIA DDF v1.2
// (Eq. 1, 10 and 11), counts the data strips, and tries every set of failed disks.
#[test]
fn reference_cases() {
    let mut count = 0;
    for line in include_str!("python_cases.txt").lines() {
        let f: Vec<&str> = line.split('|').collect();
        let groups = (f[1] != "1").then(|| f[1].parse().unwrap());
        let a = calculate(f[0], f[2], groups).unwrap_or_else(|e| panic!("{line}: {e}"));
        let Outcome::One(l) = &a.outcome else { panic!() };
        assert_eq!(l.usable.to_string(), f[3], "{line}");
        assert!((tb(l.usable) - f[4].parse::<f64>().unwrap()).abs() < 6e-5, "{line}");
        assert!((tib(l.usable) - f[5].parse::<f64>().unwrap()).abs() < 6e-5, "{line}");
        assert_eq!(a.array.raw.to_string(), f[6], "{line}");
        assert_eq!([l.guaranteed, l.best_case].map(|n| n.to_string()), [f[7], f[8]], "{line}");
        assert_eq!(l.usable + l.redundancy + a.array.unused, a.array.raw, "{line}");
        count += 1;
    }
    assert_eq!(count, 100);
}

#[test]
fn report() {
    let all = text("RAID 50", "12 x 4 TB", None);
    let lines: Vec<&str> = all.lines().collect();
    assert_eq!(
        lines[..9],
        [
            "Usable capacity: 40 TB = 36.38 TiB",
            "",
            "Layout: RAID 50 with 12 disks of 4 TB, in 2 groups of 6 (valid)",
            "Disks that may fail: any 1 disk, and at best 2 (one in each group)",
            "Raw capacity: 48 TB = 43.66 TiB",
            "Parity: 8 TB = 7.28 TiB",
            "Usable part: 83.3% of raw",
            "Calculation: (12 − 2) × 4 TB = 40 TB = 36.38 TiB",
            "",
        ]
    );
    assert!(all.contains("fewest possible was used: 2 groups of 6 disks. Others: 3 groups of 4: 36 TB = 32.74 TiB; 4 groups of 3: 32 TB = 29.1 TiB."), "{all}");
    let mixed = text("5", "4, 4, 8 TB", None);
    assert!(mixed.contains("2 disks of 4 TB and 1 disk of 8 TB (valid)"), "{mixed}");
    assert!(mixed.contains("Not used on larger disks: 4 TB = 3.64 TiB"), "{mixed}");
    assert!(mixed.contains("counts as the smallest, 4 TB"), "{mixed}");
    assert!(text("1", "2x480 GB", None).starts_with("Usable capacity: 0.48 TB (480 GB) = 0.4366 TiB (447.03 GiB)\n"));
    for level in Level::KEYS {
        assert!(text(level, "12x4TB", None).contains("Synology SHR, ZFS RAID-Z and Unraid"));
    }
}

#[test]
fn comparison() {
    let all = text("", "6x4TB", None);
    for part in [
        "RAID levels for 6 disks of 4 TB\nRaw capacity: 24 TB = 21.83 TiB\n\nRAID 0: 24 TB = 21.83 TiB\n  May fail: none",
        "RAID 6: 16 TB = 14.55 TiB\n  May fail: any 2 disks",
        "RAID 50 (2 groups of 3): 16 TB",
        "RAID 60: not possible, needs at least 8 disks (2 groups of 4); there are 6.",
    ] {
        assert!(all.contains(part), "{part}\n{all}");
    }
    let all = text("all", "12x4TB", Some(4));
    assert!(all.contains("RAID 50 (4 groups of 3)") && all.contains("RAID 60: not possible, needs at least 4 disks in each group: 16 for 4 groups"), "{all}");
}

#[test]
fn invalid_layouts() {
    for (level, disks, groups, message) in [
        ("0", "4 TB", None, "RAID 0 needs at least 2 disks; there is 1."),
        ("1", "4 TB", None, "RAID 1 needs at least 2 disks"),
        ("5", "2x4TB", None, "RAID 5 needs at least 3 disks; there are 2"),
        ("6", "3x4TB", None, "RAID 6 needs at least 4"),
        ("10", "2x4TB", None, "RAID 10 needs at least 4"),
        ("10", "5x4TB", None, "RAID 10 needs an even number of disks for its mirrored pairs; there are 5. Use 4 or 6"),
        ("50", "5x4TB", None, "RAID 50 needs at least 6 disks"),
        ("60", "7x4TB", None, "RAID 60 needs at least 8 disks"),
        ("50", "7x4TB", None, "Use 6 or 8 disks"),
        ("60", "11x4TB", None, "Use 10 or 12 disks"),
        ("50", "10x4TB", Some(3), "10 disks cannot be divided into 3 groups. Possible with 10 disks: 2 groups"),
        ("60", "12x4TB", Some(4), "at least 4 disks in each group: 16 for 4 groups; there are 12. Possible with 12 disks: 2, 3 groups"),
        ("50", "6x4TB", Some(1), "with one group it is RAID 5"),
        ("50", "6x4TB", Some(0), "groups: 0 is not possible"),
        ("50", "6x4TB", Some(-2), "groups: -2 is not possible"),
    ] {
        let e = error(level, disks, groups);
        assert!(e.contains(message), "{level} {disks}: {e}");
    }
    // The advice works: with the neighbours that an error names, the level is possible.
    for n in 6..=1000u64 {
        for level in ["50", "60"] {
            let Err(e) = calculate(level, &format!("{n}x4TB"), None) else { continue };
            let Some((_, advice)) = e.split_once("Use ") else { continue };
            for m in advice.trim_end_matches(" disks.").split(" or ") {
                one(level, &format!("{m}x4TB"), None);
            }
        }
    }
}

#[test]
fn levels() {
    for (name, key) in [("6", "RAID 6"), ("RAID 6", "RAID 6"), ("raid6", "RAID 6"), ("RAID-10", "RAID 10"), ("1+0", "RAID 10"), ("RAID 5+0", "RAID 50"), ("6+0", "RAID 60")] {
        assert_eq!(one(name, "12x4TB", None).level.name(), key);
    }
    assert!(error("0+1", "4x4TB", None).contains("mirror of two stripe sets"));
    for level in ["RAID 01", "1E", "SHR", "RAID-Z1", "JBOD", "RAID", "5 6", "-5", "é", "RAID 1 0"] {
        assert!(error(level, "4x4TB", None).starts_with("level: "), "{level}");
    }
}

#[test]
fn accepted_forms() {
    for (disks, count, smallest) in [
        ("6x4TB", 6, 4 * TB),
        (" 6 x 4 TB ", 6, 4 * TB),
        ("6X4tb", 6, 4 * TB),
        ("6 × 4\u{a0}TB", 6, 4 * TB),
        ("6*4TB", 6, 4 * TB),
        ("4TB x 6", 6, 4 * TB),
        ("4TBx6", 6, 4 * TB),
        ("4, 4, 8 TB", 3, 4 * TB),
        ("4 TB, 4 TB, 8 TB", 3, 4 * TB),
        ("4TB,4TB,8TB", 3, 4 * TB),
        ("4 TB; 4 TB; 8 TB", 3, 4 * TB),
        ("4 TB\n4 TB\r\n\n8 TB\n", 3, 4 * TB),
        ("4 TB,\n4 TB,\n8 TB,", 3, 4 * TB),
        ("2x4TB, 1x8TB", 3, 4 * TB),
        ("2x4TB + 8TB", 3, 4 * TB),
        ("2x4, 8 TB", 3, 4 * TB),
        ("500 GB, 1 TB", 2, TB / 2),
        ("2x3.84 TB", 2, 3_840_000_000_000),
        ("2x1 TiB", 2, 1 << 40),
        ("2x931 GiB", 2, 999_653_638_144),
        ("2x0.5 TB", 2, TB / 2),
        ("1000x500TB", 1000, 500 * TB),
        ("2x1MB", 2, 1_000_000),
    ] {
        assert_eq!(read(disks), (count, smallest), "{disks}");
    }
}

// Ambiguous input 1: the comma
#[test]
fn commas() {
    for disks in ["3,84 TB", "6x3,84TB", "4,8 TB", "1,920 GB", "6x1,920 GB", "3,84, 3,84 TB", "3,84,3,84 TB", "4 TB, 4,4 TB", "4,0,8 TB", "1,920,1,920 GB"] {
        assert!(error("all", disks, None).contains("can be part of a number or stand between two disks"), "{disks}");
    }
    assert!(error("all", "6x1,920 GB", None).contains("like 1920 GB without a separator"));
    let a = calculate("5", "4,4,8 TB", None).unwrap();
    assert_eq!((a.array.disks, a.array.smallest), (3, 4 * TB));
    assert!(a.notes[0].contains("was read as a list of 3 disks"));
}

// Ambiguous input 2: the point, as a decimal mark or between thousands
#[test]
fn points() {
    assert!(error("1", "2x1.920 GB", None).contains("can be 1.92 GB or 1920 GB"));
    assert_eq!(read("2x1.920 TB"), (2, 1_920_000_000_000));
    assert!(error("1", "2x1.9.2 TB", None).contains("is not a disk size"));
}

// Ambiguous input 3: a unit that is missing, for some disks or for all
#[test]
fn missing_units() {
    for disks in ["6x4", "4", "6", "4, 4, 8", "4x6"] {
        assert!(error("all", disks, None).contains("has no unit"), "{disks}");
    }
    for disks in ["4 TB, 4, 8", "4, 4 TB, 8 TB", "4, 4 TB, 8", "4 x 6 TB, 8", "4, 8 TB x 2"] {
        assert!(error("all", disks, None).contains("has no unit. Give every disk a unit"), "{disks}");
    }
    // 500 GB was meant
    assert!(error("all", "500, 1 TB", None).contains("very different for one shared unit"));
    assert!(error("all", "500, 2 TB", None).contains("very different"));
}

// Ambiguous input 4: T in lsblk is TiB, on a box it is TB. Input 5: Tb is terabits by the letter.
#[test]
fn unit_letters() {
    for disks in ["6x4T", "2x3.6T", "2x465.8G", "2x4Ti"] {
        assert!(error("all", disks, None).contains("can mean"), "{disks}");
    }
    let a = calculate("5", "3x4Tb", None).unwrap();
    assert_eq!(a.array.smallest, 4 * TB);
    assert!(a.notes[0].contains("\"Tb\" was read as TB, in bytes"));
    assert!(!text("5", "3x4tb", None).contains("was read as"));
}

// Ambiguous input 6: a size that was read in Windows
#[test]
fn windows_sizes() {
    for (size, sold) in [("3.64 TB", "4 TB"), ("3.63 TB", "4 TB"), ("931 GB", "1 TB"), ("465.66 GB", "500 GB"), ("7.27 TB", "8 TB"), ("14.5 TB", "16 TB"), ("18.19 TB", "20 TB")] {
        assert!(text("1", &format!("2x{size}"), None).contains(&format!("for a disk sold as {sold}")), "{size}");
    }
    for size in ["3.84 TB", "1.92 TB", "7.68 TB", "15.36 TB", "30.72 TB", "61.44 TB", "960 GB", "480 GB", "240 GB", "512 GB", "256 GB", "250 GB", "500 GB", "4000 GB", "4 TB", "4.00 TB", "3.64 TiB", "12.8 TB", "1.8 TB", "600 GB", "900 GB", "800 GB", "400 GB", "20.0 TB"] {
        assert!(!text("1", &format!("2x{size}"), None).contains("sold as"), "{size}");
    }
}

// Ambiguous input 7: RAID 1 with many disks; 8: no number of groups; 9: groups for a level without them
#[test]
fn notes_on_choices() {
    assert!(text("1", "4x4TB", None).contains("For mirrored pairs, choose RAID 10: 8 TB = 7.28 TiB."));
    assert!(!text("1", "3x4TB", None).contains("RAID 10"));
    assert!(text("50", "9x4TB", None).contains("fewest possible was used: 3 groups of 3 disks."));
    assert!(!text("50", "9x4TB", Some(3)).contains("fewest"));
    assert!(text("6", "6x4TB", Some(2)).contains("groups = 2 was not used"));
    let r0 = text("0", "4, 4, 8 TB", None);
    assert!(r0.contains("Linux software RAID 0 (md) also uses the rest of the larger disks, and gives up to 16 TB"), "{r0}");
    assert!(text("10", "4, 4, 8, 8 TB", None).contains("in each pair or group"));
}

#[test]
fn refused_text() {
    for disks in [
        "", " ", "abc", "disks", "4 TB and 8 TB", "about 6x4TB", "6x4TB (WD)", "6x4TB RAID", "4 TB 4 TB", "4 4 8 TB",
        "1 920 GB", "4 TB 6", "6 4TB", "4TB x 6TB", "2x6x4TB", "x4TB", "6x", "6xTB", "1.5x4TB", "-6x4TB", "6x-4TB", "-4 TB", "0x4TB", "6x0TB",
        "1001x4TB", "600x4TB, 600x4TB", "99999999999999999999999x4TB", "2x501TB", "2x99999999999999999999999TB", "2x0.5MB", "4 TB,, 8 TB",
        "+4 TB", "4 TB + ", "size\n4 TB\n4 TB", "disk,size\n1,4 TB\n2,4 TB", "4 PB", "2x4e3GB", "4 TB\t4 TB", "ééé", "6×４TB", "4,4,8", "4/8 TB", "2x1/2TB", "4_0 TB", "2x1O TB",
        "4 TB, 4 TB, 8 TX", "4 TB, 4TB, x8TB", "3:4TB", "2x4TB/disk",
    ] {
        let e = error("all", disks, None);
        assert!(e.starts_with("disks: "), "{disks}: {e}");
        assert!(e.ends_with(['.']), "{disks}: {e}");
    }
    assert!(error("all", "about 6x4TB", None).contains("has text that is not read"));
    assert!(error("all", "-6x4TB", None).contains("is negative"));
    assert!(error("all", "4 TB", None).contains("is one disk, and every RAID level needs at least 2. Write for example \"6x4 TB\""));
    assert!(error("all", &"é".repeat(10_001), None).contains("longer than 10000"));
}

#[test]
fn groups_as_text() {
    assert_eq!(read_groups(" "), Ok(None));
    assert_eq!(read_groups(" 2 "), Ok(Some(2)));
    for text in ["2.5", "two", "2 groups", "2,000", "-", "é", "99999999999999999999"] {
        assert!(read_groups(text).unwrap_err().contains("is not a whole number"), "{text}");
    }
}

// The result never depends on how long the list is; the widest list that is allowed
#[test]
fn large_input() {
    let list = vec!["4 TB"; 1000].join(", ");
    assert_eq!(read(&list).0, 1000);
    let many: Vec<String> = (100..900).map(|g| format!("{g} GB")).collect();
    let report = text("all", &many.join(","), None);
    assert!(report.contains("1 disk of 107 GB and 792 other disks"), "{report}");
    assert_eq!(one("50", "999x4TB", Some(333)).best_case, 333);
}

#[test]
fn lists_in_words() {
    for (text, disks, smallest) in [
        ("6 disks of 4TB", 6, 4 * TB), ("6 drives 4 TB", 6, 4 * TB), ("4 HDDs of 8 TB", 4, 8 * TB), ("4TB 4TB 4TB 4TB", 4, 4 * TB), ("2x4TB 2x8TB", 4, 4 * TB),
        ("2x4TB and 2x8TB", 4, 4 * TB), ("2 disks of 4TB, 2 disks of 8TB", 4, 4 * TB),
    ] {
        assert_eq!(read(text), (disks, smallest), "{text}");
    }
    for text in ["6 disks", "six disks of 4TB", "6 cables of 4TB", "4 TB 4 TB", "6x4TB 8", "2 disks of 3x4TB", "4TB and"] {
        error("5", text, None);
    }
}
