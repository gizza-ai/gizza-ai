use crate::*;

fn run(range: &str, versions: &str, dialect: &str, pre: bool) -> Result<Analysis, String> {
    analyze(&Input { range, versions, dialect, include_prerelease: pre })
}

fn npm(range: &str, versions: &str) -> Analysis {
    run(range, versions, "npm", false).unwrap_or_else(|e| panic!("{range}: {e}"))
}

fn cargo(range: &str, versions: &str) -> Analysis {
    run(range, versions, "cargo", false).unwrap_or_else(|e| panic!("{range}: {e}"))
}

fn error(range: &str, dialect: &str) -> String {
    run(range, "", dialect, false).map(|a| panic!("{range} was accepted: {}", a.normalized)).unwrap_err()
}

fn bits(pool: &[&str], a: &Analysis) -> String {
    let matching: std::collections::HashSet<&str> = a.versions.iter().filter(|v| v.satisfies).map(|v| v.version.as_str()).collect();
    let bit = |i: usize| pool.get(i).is_some_and(|v| matching.contains(v));
    (0..30).map(|i| char::from_digit((0..4).fold(0, |d, j| d * 2 + u32::from(bit(i * 4 + j))), 16).unwrap()).collect()
}

/// The recorded cases, or a larger file of the same form named by an environment variable.
fn cases(name: &str, recorded: &str) -> String {
    std::env::var(name).map_or(recorded.to_string(), |path| std::fs::read_to_string(path).unwrap())
}

/// node-semver 7.8.6: validRange, satisfies, minVersion, maxSatisfying, minSatisfying.
#[test]
fn node_semver_generated() {
    let text = cases("NODE_SEMVER_CASES", include_str!("reference/node_semver.txt"));
    let mut lines = text.lines().skip(1);
    let list = lines.next().unwrap();
    let pool: Vec<&str> = list.split(' ').collect();
    let (mut count, mut valid) = (0, 0);
    for line in lines {
        let f: Vec<&str> = line.split("|@|").collect();
        let range: String = serde_json::from_str(f[0]).unwrap();
        let pre = f[1] == "1";
        let got = run(&range, list, "npm", pre);
        count += 1;
        if f[2] == "invalid" {
            assert!(got.is_err(), "{line}: {:?}", got.map(|a| a.normalized));
            continue;
        }
        valid += 1;
        let a = got.unwrap_or_else(|e| panic!("{line}: {e}"));
        assert_eq!(a.normalized, f[2], "{line}");
        assert_eq!(bits(&pool, &a), f[4], "{line}");
        assert_eq!((a.highest_satisfying.as_deref().unwrap_or(""), a.lowest_satisfying.as_deref().unwrap_or("")), (f[5], f[6]), "{line}");
        // minVersion gives up if a part that can match nothing comes first, tries 0.0.0 before
        // its prereleases, and with includePrerelease skips some prereleases: those results are
        // checked as bounds.
        if !f[3].is_empty() && f[3] != "0.0.0" && !pre {
            assert_eq!(a.lowest_possible.as_deref(), Some(f[3]), "{line}");
        } else if !f[3].is_empty() {
            let mine = parse_version(a.lowest_possible.as_deref().unwrap(), Dialect::Npm).unwrap();
            assert!(mine <= parse_version(f[3], Dialect::Npm).unwrap(), "{line}: {mine}");
        }
        if let Some(low) = &a.lowest_possible {
            assert!(run(&range, low, "npm", pre).unwrap().versions[0].satisfies, "{line}: {low}");
        } else {
            assert_eq!(a.satisfying_count, 0, "{line}");
        }
        limits_hold(&a, Dialect::Npm, line);
    }
    assert!(count >= 1300 && valid >= 1100, "{count} {valid}");
}

/// No match is outside the limits that are shown, and every other version has a reason.
fn limits_hold(a: &Analysis, dialect: Dialect, line: &str) {
    let low = a.lowest_possible.as_deref().map(|l| parse_version(l, dialect).unwrap());
    for v in &a.versions {
        assert!(v.satisfies != v.reason.as_deref().is_some_and(|r| !r.is_empty()), "{line}: {v:?}");
        if v.satisfies {
            let version = parse_version(&v.version, dialect).unwrap();
            assert!(low.as_ref().is_some_and(|l| version >= *l), "{line}: {v:?}");
            if let Some(limit) = &a.upper_limit {
                let (inclusive, end) = limit.strip_prefix("<=").map_or((false, &limit[1..]), |end| (true, end));
                let end = parse_version(end, dialect).unwrap();
                assert!(version < end || inclusive && version == end, "{line}: {v:?} {limit}");
            }
        }
    }
}

/// The Rust crate semver 1.0.28, which Cargo uses: VersionReq::parse and matches.
#[test]
fn rust_semver_generated() {
    let text = cases("RUST_SEMVER_CASES", include_str!("reference/rust_semver.txt"));
    let mut lines = text.lines().skip(1);
    let list = lines.next().unwrap();
    let pool: Vec<&str> = list.split(' ').collect();
    let mut count = 0;
    for line in lines {
        let (range, expected) = line.split_once("|@|").unwrap();
        let got = run(range, list, "cargo", false);
        count += 1;
        if expected == "invalid" {
            assert!(got.is_err(), "{line}");
            continue;
        }
        let a = got.unwrap_or_else(|e| panic!("{line}: {e}"));
        assert_eq!(bits(&pool, &a), expected, "{line}: {}", a.normalized);
        if let Some(low) = &a.lowest_possible {
            assert!(cargo(range, low).versions[0].satisfies, "{line}: {low}");
        } else {
            assert_eq!(a.satisfying_count, 0, "{line}");
        }
        limits_hold(&a, Dialect::Cargo, line);
    }
    assert!(count >= 500, "{count}");
}

/// The README of node-semver, sections Hyphen, X-, Tilde and Caret Ranges.
#[test]
fn node_semver_readme() {
    for (range, expected) in [
        ("1.2.3 - 2.3.4", ">=1.2.3 <=2.3.4"),
        ("1.2 - 2.3.4", ">=1.2.0 <=2.3.4"),
        ("1.2.3 - 2.3", ">=1.2.3 <2.4.0-0"),
        ("1.2.3 - 2", ">=1.2.3 <3.0.0-0"),
        ("*", "*"),
        ("", "*"),
        ("1.x", ">=1.0.0 <2.0.0-0"),
        ("1.2.x", ">=1.2.0 <1.3.0-0"),
        ("1", ">=1.0.0 <2.0.0-0"),
        ("~1.2.3", ">=1.2.3 <1.3.0-0"),
        ("~1.2", ">=1.2.0 <1.3.0-0"),
        ("~1", ">=1.0.0 <2.0.0-0"),
        ("~0.2.3", ">=0.2.3 <0.3.0-0"),
        ("~0", ">=0.0.0 <1.0.0-0"),
        ("~1.2.3-beta.2", ">=1.2.3-beta.2 <1.3.0-0"),
        ("^1.2.3", ">=1.2.3 <2.0.0-0"),
        ("^0.2.3", ">=0.2.3 <0.3.0-0"),
        ("^0.0.3", ">=0.0.3 <0.0.4-0"),
        ("^0.0.3-beta", ">=0.0.3-beta <0.0.4-0"),
        ("^1.2.x", ">=1.2.0 <2.0.0-0"),
        ("^0.0.x", ">=0.0.0 <0.1.0-0"),
        ("^0.x", ">=0.0.0 <1.0.0-0"),
    ] {
        // The README writes >=0.0.0 <1.0.0-0; validRange drops >=0.0.0, and so does this tool.
        let expected = expected.strip_prefix(">=0.0.0 ").unwrap_or(expected);
        assert_eq!(npm(range, "").normalized, expected, "{range}");
    }
    // README, section Prerelease Tags.
    let a = npm(">1.2.3-alpha.3", "1.2.3-alpha.7 3.4.5-alpha.9 3.4.5");
    assert_eq!(a.versions.iter().map(|v| v.satisfies).collect::<Vec<_>>(), [true, false, true]);
    assert!(a.notes.iter().any(|n| n.contains("include_prerelease")));
    assert_eq!(run(">1.2.3-alpha.3", "3.4.5-alpha.9", "npm", true).unwrap().satisfying_count, 1);
}

/// The Cargo Book, chapter Specifying Dependencies: the tables of caret, tilde, wildcard and
/// comparison requirements.
#[test]
fn cargo_book() {
    for (range, expected) in [
        ("1.2.3", ">=1.2.3, <2.0.0"),
        ("1.2", ">=1.2.0, <2.0.0"),
        ("1", ">=1.0.0, <2.0.0"),
        ("0.2.3", ">=0.2.3, <0.3.0"),
        ("0.2", ">=0.2.0, <0.3.0"),
        ("0.0.3", ">=0.0.3, <0.0.4"),
        ("0.0", "<0.1.0"), // The book also writes >=0.0.0, which is always true.
        ("0", "<1.0.0"),
        ("~1.2.3", ">=1.2.3, <1.3.0"),
        ("~1.2", ">=1.2.0, <1.3.0"),
        ("~1", ">=1.0.0, <2.0.0"),
        ("*", "*"),
        ("1.*", ">=1.0.0, <2.0.0"),
        ("1.2.*", ">=1.2.0, <1.3.0"),
        ("= 1.2.3", "=1.2.3"),
        (">= 1.2, < 1.5", ">=1.2.0, <1.5.0"),
    ] {
        assert_eq!(cargo(range, "").normalized.replace("-0", ""), expected, "{range}");
    }
}

/// semver.org 2.0.0, section 11, items 2 and 4, and section 10 for build metadata.
#[test]
fn precedence() {
    let order = ["1.0.0-alpha", "1.0.0-alpha.1", "1.0.0-alpha.beta", "1.0.0-beta", "1.0.0-beta.2", "1.0.0-beta.11", "1.0.0-rc.1", "1.0.0", "2.0.0", "2.1.0", "2.1.1"];
    let mut mixed = order;
    mixed.reverse();
    mixed.swap(2, 7);
    for dialect in DIALECTS {
        let a = run("*", &mixed.join("\n"), dialect, false).unwrap();
        assert_eq!(a.versions.iter().map(|v| v.version.as_str()).collect::<Vec<_>>(), order, "{dialect}");
    }
    let a = npm("^1.0.0", "1.0.0+20130313144700 1.0.0+21AF26D3");
    assert_eq!(a.highest_satisfying.as_deref(), Some("1.0.0+20130313144700"));
    assert!(a.notes.iter().any(|n| n.contains("same precedence")), "{:?}", a.notes);
}

fn noted(a: &Analysis, text: &str) {
    assert!(a.notes.iter().any(|n| n.contains(text)), "{text}: {:?}", a.notes);
}

/// Input that a person could mean in two ways. See the notes file of this tool.
#[test]
fn two_readings() {
    // 1. Exactly 1.2.3, or ^1.2.3.
    let (n, c) = (npm("1.2.3", "1.3.0"), cargo("1.2.3", "1.3.0"));
    assert_eq!((n.satisfying_count, c.satisfying_count), (0, 1));
    noted(&n, "In Cargo it means ^1.2.3");
    noted(&c, "means ^1.2.3 in Cargo. In npm it means exactly that version");
    // 2. 1.2.x, or ^1.2.
    noted(&npm("1.2", ""), "1.2 without an operator means 1.2.x in npm");
    noted(&cargo("1.2", ""), "In npm it means 1.2.x");
    // 3. A range, or one prerelease.
    noted(&npm("1.2.3-2.0.0", ""), "put spaces around the hyphen: 1.2.3 - 2.0.0");
    assert!(error("1.2-2.3", "npm").contains("1.2 - 2.3"));
    // 4. A space as OR.
    let a = npm("1.2.3 2.0.0", "1.2.3 2.0.0");
    assert!(!a.can_match && a.satisfying_count == 0 && a.summary.contains("can match no version at all"));
    noted(&a, "Write || if you meant OR");
    assert_eq!(a.notes.iter().filter(|n| n.contains("without an operator")).count(), 1);
    // 5. A comma as AND or OR.
    assert!(error(">=1.2.0, <2.0.0", "npm").contains("choose the cargo dialect"));
    assert_eq!(cargo(">=1.2.0, <2.0.0", "").normalized, ">=1.2.0, <2.0.0");
    assert!(error(">=1.2.0 <2.0.0", "cargo").contains("put a comma"));
    // 6. Operators of Ruby and Python.
    noted(&npm("~>1.2", ""), "Ruby differs");
    noted(&npm("~> 1.2", ""), "Ruby differs");
    noted(&npm("~=1.4", ""), "Python differs");
    // 7. Nothing next to a ||.
    noted(&npm("1.2.3 || ", "9.0.0"), "matches any version");
    // 8. A partial version after > and <=.
    noted(&npm(">1.2", ""), ">1.2 starts at 1.3.0");
    noted(&npm("<=1.2", ""), "<=1.2 includes every 1.2.x");
    noted(&cargo(">1.2", ""), ">1.2 starts at 1.3.0");
    // 9. A star after a whole version.
    noted(&npm("1.2.3*", ""), "npm drops the * in 1.2.3* and reads 1.2.3.");
    // 10. Text after an x.
    noted(&npm("1.2.x-beta", ""), "npm ignores what follows the x");
    // 11. A list entry with two numbers.
    let a = npm("^1", "1.2 1.2.0");
    assert_eq!((a.satisfying_count, a.invalid_versions[0].reason.as_str()), (1, "a version needs three numbers, such as 1.2.0"));
    // 12. One part is *.
    noted(&npm("* || >=1.2.3-a", "1.2.3-b"), "reduces the whole range to *");
}

#[test]
fn words_and_limits() {
    let a = npm(">=1.2.0 <2.0.0 || 3.x", "0.9.0 1.5.0 2.5.0 3.1.0 4.0.0 4.0.0-rc.1 3.1.0-rc.1");
    assert_eq!((a.lowest_possible.as_deref(), a.upper_limit.as_deref()), (Some("1.2.0"), Some("<4.0.0-0")));
    let got: Vec<(Option<usize>, Option<&str>)> = a.versions.iter().map(|v| (v.set, v.reason.as_deref())).collect();
    assert_eq!(got, [
        (None, Some("too low for >=1.2.0 (set 1)")),
        (Some(1), None),
        (None, Some("too high for <2.0.0 (set 1) and too low for >=3.0.0 (set 2)")),
        (None, Some("a prerelease, and no comparator names a prerelease of 3.1.0")),
        (Some(2), None),
        (None, Some("too high for <4.0.0-0 (set 2)")),
        (None, Some("too high for <4.0.0-0 (set 2)")),
    ]);
    for (range, words) in [
        ("^1.2.3", "at least 1.2.3 and below 2.0.0, without prereleases"),
        ("*", "any version, without prereleases"),
        ("=1.2.3", "exactly 1.2.3"),
        (">1.2.3 <=2.0.0", "higher than 1.2.3 and at most 2.0.0, without prereleases"),
        (">=1.2.3-rc.1", "at least 1.2.3-rc.1; of the prereleases, only those of 1.2.3"),
        ("<1.0.0-a-0", "below 1.0.0-a-0; of the prereleases, only those of 1.0.0"),
        (">1.2.3 <1.2.4", "nothing: no version can pass all of these comparators"),
    ] {
        assert_eq!(npm(range, "").sets[0].in_words, words, "{range}");
    }
    assert_eq!(run("^1", "", "npm", true).unwrap().sets[0].in_words, "at least 1.0.0-0 and below 2.0.0 (and below its prereleases), including prereleases");
    assert_eq!((npm(">=1", "").upper_limit, npm("1.2.3", "").upper_limit.as_deref()), (None, Some("<=1.2.3")));
    // A part that matches nothing does not hide the lowest version of the others.
    assert_eq!(npm(">2 <1 || >=5", "").lowest_possible.as_deref(), Some("5.0.0"));
}

#[test]
fn errors_say_what_to_do() {
    for (range, dialect, message) in [
        ("latest", "npm", "is a tag of a package"),
        ("01.2.3", "npm", "leading zeros"),
        ("1.2.3.4", "npm", "three numbers, not 4"),
        ("[1.0,2.0)", "npm", "Maven or NuGet"),
        ("!=1.2.3", "npm", "no != operator"),
        ("==1.2.3", "npm", "no == operator"),
        ("1.x | 2.x", "npm", "write || for OR"),
        ("1.x or 2.x", "npm", "write || for OR"),
        ("≥1.2", "npm", "use plain characters"),
        ("1.2-beta", "npm", "1.2.0-beta"),
        ("1.x.3", "npm", "no number can follow an x"),
        (">=", "npm", "needs a version after it"),
        ("lodash@^4", "npm", "without a package name"),
        ("workspace:^1.2.3", "npm", "package source"),
        ("99999999999999999999.0.0", "npm", "the largest for npm is 9007199254740991"),
        (">=1.2.3 - 2", "npm", "a hyphen range"),
        ("^1.2.3-01", "npm", "leading zeros"),
        ("1 || 2", "cargo", "Cargo has no ||"),
        ("1.2.3 - 2.3.4", "cargo", "no hyphen ranges"),
        ("v1.2.3", "cargo", "write 1.2.3"),
        ("", "cargo", "write * for any version"),
        ("1.2, *", "cargo", "the only comparator"),
        ("1.2,", "cargo", "comma without a comparator"),
        ("~>1.2", "cargo", "only the operators"),
        ("1.2-beta", "cargo", "1.2.0"),
        ("1.*.3", "cargo", "must come last"),
        ("1", "composer", "no tool here reads them"),
    ] {
        let e = error(range, dialect);
        assert!(e.contains(message), "{range}: {e}");
    }
    assert!(run("1", "", "cargo", true).unwrap_err().contains("only npm has this option"));
    let bad = npm("*", "=1.2.3 v1.2.3 1.2 1.02.3 1.2.3.4 ^1.0.0 1.2.x lodash@1.2.3 1.0.0-01 1.0.0+ é 1.0.0-é V1.0.0");
    let reasons: Vec<&str> = bad.invalid_versions.iter().map(|i| i.reason.as_str()).collect();
    assert_eq!((bad.versions.len(), reasons.len()), (1, 12), "{reasons:?}");
    assert!(reasons[0].contains("does not accept the \"=\" in front; write 1.2.3"), "{}", reasons[0]);
    assert!(run("*", "v1.0.0", "cargo", false).unwrap().invalid_versions[0].reason.contains("write 1.0.0"));
}

#[test]
fn pasted_lists_and_caps() {
    // The output of `npm view <package> versions --json`.
    let a = npm("\"^1.0.0\",", "[\n  \"1.0.0\",\n  \"1.0.1\",\n  \"2.0.0\"\n]");
    assert_eq!((a.satisfying_count, a.versions.len(), a.range.as_str()), (2, 3, "^1.0.0"));
    assert_eq!(npm("^1", "").versions.len(), 0);
    let list = vec!["1.0.0"; MAX_VERSIONS];
    assert_eq!(npm("^1", &list.join(" ")).satisfying_count, MAX_VERSIONS);
    assert!(run("^1", &format!("{} 1.0.0", list.join(" ")), "npm", false).unwrap_err().contains("more than 2000 versions"));
    assert!(run("^1", &"1".repeat(MAX_LIST + 1), "npm", false).unwrap_err().contains("longer than 200000"));
    assert!(run(&"1".repeat(MAX_RANGE + 1), "", "npm", false).unwrap_err().contains("longer than 2000"));
    assert!(npm(&format!("{}1", "1||".repeat(666)), "1.0.0").can_match);
    let many = vec!["1"; 32].join(",");
    assert!(cargo(&many, "").can_match);
    assert!(error(&format!("{many},1"), "cargo").contains("at most 32"));
    for text in ["é😀\u{301}\u{202e}\u{feff}", "^é", "1.2.3-é", "😀 - 😀", "v", "=", "🇳🇿||", "+", "1.2.3+", "^", "\u{85}"] {
        for dialect in DIALECTS {
            let _ = run(text, text, dialect, false);
        }
    }
    // 256 characters is the limit of npm.
    let long = format!("1.0.0-{}", "a".repeat(250));
    assert_eq!(npm(&format!(">={long}"), &format!("{long} {long}a")).invalid_versions.len(), 1);
    // node-semver 7.8.6: satisfies('0.0.0-20240101120000123', '<0.0.0-20240101120000124') is
    // false, because both numbers are the same as a float.
    let a = npm("<0.0.0-20240101120000124", "0.0.0-20240101120000123");
    assert_eq!(a.satisfying_count, 0);
    noted(&a, "rounded numbers");
}

#[test]
fn report_text() {
    let a = npm("^1.2.3", "1.2.2 1.9.0 2.0.0 1.2");
    assert_eq!(a.report(), "^1.2.3 in npm means >=1.2.3 <2.0.0-0: at least 1.2.3 and below 2.0.0, without prereleases. 1 of 3 versions matches; the highest is 1.9.0. 1.2 was skipped, because it is not a valid version.

Comparators: >=1.2.3 <2.0.0-0
Lowest possible version: 1.2.3
Upper limit: <2.0.0-0
Highest match in your list: 1.9.0
Lowest match in your list: 1.9.0

Your versions, lowest first:
✗ 1.2.2 does not match: too low for >=1.2.3
✓ 1.9.0 matches
✗ 2.0.0 does not match: too high for <2.0.0-0

Not valid versions, skipped:
- 1.2: a version needs three numbers, such as 1.2.0");
}

#[test]
fn notes_are_true_for_the_input() {
    let a = npm("<0.0.0-0", "");
    assert!(a.notes.iter().any(|n| n == "No version can match <0.0.0-0."), "{:?}", a.notes);
    // PEP 440: ~=1.4.2 is >=1.4.2, ==1.4.*, as here. Only ~=1.4 differs.
    let a = npm("~=1.4.2", "");
    assert!(a.notes.iter().any(|n| n.contains("Python differs for two numbers")), "{:?}", a.notes);
}
