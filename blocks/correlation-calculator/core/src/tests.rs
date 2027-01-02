//! Expected values come from outside this code, and each test names the source.
use super::*;

fn run(data: &str, x: &str, y: &str) -> Result<Solution, String> {
    solve(&Input { data, x, y, confidence: 95.0 })
}

fn table(data: &str) -> String {
    run(data, "", "").unwrap_or_else(|e| panic!("{data:?}: {e}")).report
}

fn lists(x: &str, y: &str) -> String {
    run("", x, y).unwrap_or_else(|e| panic!("{x:?} {y:?}: {e}")).report
}

fn refused(data: &str) -> String {
    run(data, "", "").map(|s| s.report).expect_err(data)
}

fn has(report: &str, parts: &[&str]) {
    for p in parts {
        assert!(report.contains(p), "{p:?} is not in\n{report}");
    }
}

const X1: &str = "10 8 13 9 11 14 6 4 12 7 5";

/// scipy 1.18.1: pearsonr, spearmanr, kendalltau. The exact p for Spearman is the part of all
/// 8! orders with a rho of at least this size, counted with itertools.permutations.
#[test]
fn eight_pairs_like_scipy() {
    let r = table("1,2\n2,1\n3,4\n4,3\n5,7\n6,8\n7,6\n8,9");
    has(&r, &[
        "Pearson's r = 0.896421\n  r² = 0.803571\n  two-sided p = 0.00256677 (t = 4.95434, 6 degrees of freedom)\n  95% confidence interval = 0.520609 to 0.981253 (Fisher z)\n",
        "Spearman's rho = 0.880952\n  two-sided p = 0.00385032 (t approximation)\n  two-sided p = 0.00724206 (exact",
        "Kendall's tau-b = 0.714286\n  two-sided p = 0.0141369 (exact)\nPairs (n) = 8\n",
    ]);
    let r = solve(&Input { data: "", x: "1 2 3 4 5 6 7 8", y: "2 1 4 3 7 8 6 9", confidence: 90.0 }).unwrap().report;
    has(&r, &["90% confidence interval = 0.615729 to 0.975225"]);
}

/// The data of Anscombe, "Graphs in Statistical Analysis" (1973), which gives r = 0.816 for all
/// four; more digits from scipy 1.18.1. r without the point (13, 12.74) from scipy too.
#[test]
fn anscombe() {
    let one = lists(X1, "8.04 6.95 7.58 8.81 8.33 9.96 7.24 4.26 10.84 4.82 5.68");
    has(&one, &["r = 0.816421\n", "p = 0.00216963 ", "0.424391 to 0.950693", "rho = 0.818182\n  two-sided p = 0.00208314 (t", "tau-b = 0.636364\n  two-sided p = 0.00570717 (exact)"]);
    assert!(!one.contains("One point") && !one.contains("fewer than 10") && !one.contains("ties"));
    let two = lists(X1, "9.14 8.14 8.74 8.77 9.26 8.10 6.13 3.10 9.13 7.26 4.74");
    has(&two, &["r = 0.816237\n", "rho = 0.690909\n  two-sided p = 0.018565 ", "tau-b = 0.563636\n  two-sided p = 0.0165405 "]);
    let three = lists(X1, "7.46 6.77 12.74 7.11 7.81 8.84 6.08 5.39 8.15 6.42 5.73");
    has(&three, &["r = 0.816287\n", "rho = 0.990909\n  two-sided p = 3.76257e-9 ", "tau-b = 0.963636\n  two-sided p = 5.51146e-7 ", "without x = 13, y = 12.74 (pair 3), r = 0.999997 instead of 0.816287."]);
    let four = lists("8 8 8 8 8 8 8 19 8 8 8", "6.58 5.76 7.71 8.84 8.47 7.04 5.25 12.50 5.56 7.91 6.89");
    has(&four, &["r = 0.816521\n", "rho = 0.5\n  two-sided p = 0.117307 ", "tau-b = 0.426401\n  two-sided p = 0.113846 (normal approximation with tie correction)", "whole correlation comes from one point: without x = 19, y = 12.5 (pair 8)"]);
}

/// The example on the page; scipy 1.18.1.
#[test]
fn page_example() {
    let r = table("Hours, Score\n1, 52\n2, 50\n3, 61\n4, 58\n5, 70\n6, 74\n7, 69\n8, 81");
    for part in ["r = 0.932439", "p = 0.000732425", "0.664165 to 0.987959", "rho = 0.880952", "p = 0.00724206", "tau-b = 0.714286", "p = 0.0141369"] {
        has(&r, &[part]);
        has(include_str!("../../page/content.md"), &[part]);
    }
}

/// The example in the documentation of scipy.stats.kendalltau: -0.47140452079103173 and
/// 0.2827454599327748. The rest from scipy 1.18.1, the exact p counted over all 5! orders.
#[test]
fn ties() {
    has(&lists("12 2 1 12 2", "1 4 7 1 0"), &["tau-b = -0.471405\n  two-sided p = 0.282745 (normal approximation with tie", "r = -0.55664\n", "p = 0.329788 ", "-0.964994 to 0.639869", "rho = -0.540738\n  two-sided p = 0.346715 (t approximation)\n  two-sided p = 0.366667 (exact", "average ranks"]);
}

/// The mtcars data of R (Motor Trend, 1974): mpg against wt. R's documentation examples give
/// r = -0.8676594 and p = 1.294e-10; all values here from scipy 1.18.1.
#[test]
fn mtcars() {
    let r = lists(
        "21 21 22.8 21.4 18.7 18.1 14.3 24.4 22.8 19.2 17.8 16.4 17.3 15.2 10.4 10.4 14.7 32.4 30.4 33.9 21.5 15.5 15.2 13.3 19.2 27.3 26 30.4 15.8 19.7 15 21.4",
        "2.62 2.875 2.32 3.215 3.44 3.46 3.57 3.19 3.15 3.44 3.44 4.07 3.73 3.78 5.25 5.424 5.345 2.2 1.615 1.835 2.465 3.52 3.435 3.84 3.845 1.935 2.14 1.513 3.17 2.77 3.57 2.78",
    );
    has(&r, &["r = -0.867659\n", "p = 1.29396e-10 (t", "-0.933826 to -0.744087", "rho = -0.886422\n  two-sided p = 1.48759e-11 ", "tau-b = -0.727832\n  two-sided p = 6.70577e-9 "]);
}

/// scipy 1.18.1, 40 pairs without ties: there Kendall's p is the normal approximation.
#[test]
fn forty_pairs() {
    let y = (1..=40).map(|i| (7 * i % 41).to_string()).collect::<Vec<_>>().join("\n");
    let x = (1..=40).map(|i| i.to_string()).collect::<Vec<_>>().join("\n");
    has(&lists(&x, &y), &["r = 0.192308\n", "p = 0.234507 ", "-0.126798 to 0.475341", "tau-b = 0.192308\n  two-sided p = 0.0805238 (normal approximation)\n"]);
}

/// By counting: 2 of 3! orders, 2 of 10!, and with one value apart 1 of 10 places.
#[test]
fn perfect_correlation() {
    let r = lists("0.1 0.2 0.3", "0.3 0.5 0.7");
    has(&r, &["r = 1\n  r² = 1\n  two-sided p = 0 (all points", "needs at least 4 pairs", "rho = 1\n  two-sided p = 0.333333 (exact", "tau-b = 1\n  two-sided p = 0.333333 (exact)"]);
    has(&lists("1 2 3 4 5 6 7 8 9 10", "-1 -2 -3 -4 -5 -6 -7 -8 -9 -11"), &["rho = -1\n  two-sided p = 5.51146e-7 (exact", "tau-b = -1\n  two-sided p = 5.51146e-7 (exact)"]);
    has(&lists("0 0 0 0 0 0 0 0 0 1", "2 2 2 2 2 2 2 2 2 9"), &["rho = 1\n  two-sided p = 0.1 (exact"]);
    // Symmetric: 0 and not 1e-17
    has(&lists("-2 -1 0 1 2", "4 1 0 1 4"), &["Pearson's r = 0\n  r² = 0\n  two-sided p = 1 "]);
    let y = (1..=400).map(|i| (i + i % 2).to_string()).collect::<Vec<_>>().join(" ");
    let x = (1..=400).map(|i| i.to_string()).collect::<Vec<_>>().join(" ");
    has(&lists(&x, &y), &["two-sided p below 1e-300 (t"]);
    // Almost on a line is not shown as 1
    has(&lists("1 2 3 4", "1 2 3 4.0001"), &["Pearson's r = 0.9999999"]);
}

/// z from printed tables: 1.95996, 2.57583; p of z = 6 is 1.9732e-9.
#[test]
fn normal_distribution() {
    for (c, z) in [(0.95, 1.959_964), (0.99, 2.575_829), (0.5, 0.674_490)] {
        assert!((special::z_for(c) - z).abs() < 1e-6);
    }
    assert!((special::p_of_z(6.0) / 1.973_175_29e-9 - 1.0).abs() < 1e-8);
    assert!((special::p_of_z(3.535) / special::p_of_z(3.536) - 1.0).abs() < 0.01);
}

// From here on the expected reading was decided by hand; the correlations are not the point.

#[test]
fn two_meanings() {
    // 1: a decimal comma or a separator
    has(&table("1,5\n2,7\n3,6"), &["separated by a comma; first pair x = 1, y = 5;"]);
    has(&table("1,5 2,5\n2,5 1,5\n3,5 4,25"), &["first pair x = 1.5, y = 2.5;", "“1,5” was read as 1.5, not as two values"]);
    has(&table("1,5;2,5\n2,5;1,5\n3,5;4,25"), &["separated by a semicolon; first pair x = 1.5, y = 2.5;"]);
    has(&lists("1,5 2,5 3,75", "1 2 3"), &["first pair x = 1.5", "not as two values"]);
    has(&lists("1,5,2", "1;2;4"), &["first pair x = 1, y = 1; last pair x = 2, y = 4"]);
    has(&refused("1,5 200\n2,5 300\n3,5 250"), &["Write a semicolon between x and y"]);
    has(&refused("1,5,2,5\n2,5,3,5\n3,5,1,5"), &["line 1 has 4", "put a semicolon or tab"]);
    has(&refused("1,5, 2,5\n2,5, 3,5\n3,5, 1,5"), &["with and without a space"]);
    // 2: 1,500 as a number, a decimal or a pair
    has(&table("1,500\t900\n2,300\t1,100\n3,100\t1,250"), &["last pair x = 3100, y = 1250.", "“1,500” was read as 1500"]);
    has(&table("1,500;0,9\n2,300;1\n3,100;1,25"), &["first pair x = 1.5, y = 0.9", "shows that the comma is the decimal mark"]);
    has(&table("1,500\n2,300\n3,100"), &["“1,500” is x = 1 and y = 500"]);
    has(&refused("1,034\t2\n2\t3\n3,876\t4"), &["can mean 1.034 or 1034"]);
    has(&refused("1,000\n2,050\n3,100"), &["Write 1000 without the comma"]);
    has(&refused("2000,000;1\n3000,000;2\n1000,000;3"), &["can mean 2000.000 or 2000000"]);
    // 3: 1.500 as a decimal or as thousands
    has(&table("1.500;3\n900;4\n1.200;1"), &["first pair x = 1.5,", "If you mean 1500"]);
    has(&table("1.500,25;3\n1.200;4\n900,5;1"), &["“1.200” was read as 1200"]);
    assert!(!table("0.512 1\n1.034 2\n2.5 4").contains("was read as"));
    has(&refused("1.500.000;1\n1.5;2\n1.200;3"), &["can mean 1.200 or 1200"]);
    // 4: 1,500,2,300 as four values or two
    has(&run("", "1,500,2,300", "1,200,3,400").unwrap_err(), &["the number 1500"]);
    has(&run("", "1,500, 2,300, 3,100", "1 2 3").unwrap_err(), &["with and without a space"]);
    has(&run("", "1 500\n2 300\n3 100", "1 2 3").unwrap_err(), &["can be one number or several"]);
    has(&lists("98,100,105,110", "1,2,3,5"), &["Pairs (n) = 4", "x = 98"]);
    // 5: two columns or two rows
    has(&table("x: 1, 2, 3, 4\ny: 2, 1, 4, 3"), &["two rows", "Pairs (n) = 4", "last pair x = 4, y = 3"]);
    has(&table("Height\t1\t2\t3\nWeight\t3\t2\t5"), &["x is “Height”, y is “Weight”"]);
    // 6: a heading or a value
    has(&table("2nd test\t3rd test\n1\t2\n2\t4\n3\t3"), &["Pairs (n) = 3", "x is “2nd test”", "as a heading"]);
    has(&lists("abc 1 2 3", "4 1 2 5"), &["1 of 4 rows was left out", "“abc” is not a plain number"]);
    has(&lists("Height\n1\n2\n3", "1\n2\n5"), &["x is “Height”", "Pairs (n) = 3"]);
    // 7: an empty line in a list as a missing value
    has(&lists("1\n\n3\n4\n5", "2\n3\n4\n6\n5"), &["Pairs (n) = 4", "pair 2 (x: empty)"]);
    has(&lists("\n1\n2\n3", "1\n2\n4"), &["first pair x = 1, y = 1"]);
}

#[test]
fn missing_and_wrong_cells() {
    let r = table("a;b\n1;2\n;3\n3;\n4;5\nNA;3\n6;7.5\n7;8x");
    has(&r, &["Pairs (n) = 3", "4 of 7 rows were left out", "line 3 (x: empty); line 4 (y: empty); line 6 (x: “NA”); line 8 (y: “8x” is not a plain number)"]);
    has(&refused("1;2\n2;l\n3;4"), &["at least 3 pairs", "there are 2", "line 2 (y: “l”"]);
    has(&refused("5,1\n5,2\n5,3"), &["All values of x are 5", "decimal commas, put a semicolon"]);
    has(&refused("2024-01-01;3\n2024-01-02;4\n2024-01-03;5"), &["x has no plain numbers", "count of days"]);
    has(&refused("1;2\n2;3k\n3;4M\n4;5M"), &["y has values with different units"]);
    has(&table("170 cm, 65 kg\n180 cm, 80 kg\n175 cm, 70 kg"), &["first pair x = 170, y = 65", "“cm” stands at every number of x"]);
    has(&refused("1 2 3\n2 3 4\n3 4 5"), &["more than two columns: line 1 has 3"]);
    has(&refused("1,2\n2,3,4\n3,1"), &["line 2 has 3"]);
    has(&refused("1\n2\n3"), &["only one column", "fields x and y"]);
    has(&refused("1 2 3 4"), &["on one line"]);
    has(&refused("a b"), &["no numbers"]);
    has(&refused("1e200;1\n2;2\n3;4"), &["outside the range"]);
    has(&run("", "1 2 3 4", "1 2 3").unwrap_err(), &["x has 4 values and y has 3", "Write NA"]);
    has(&run("", "1 2 3", "").unwrap_err(), &["y is empty"]);
    has(&run("1,2", "1 2 3", "").unwrap_err(), &["not both"]);
    has(&run(" ", "", "").unwrap_err(), &["Enter two columns"]);
    for confidence in [0.95, 100.0, f64::NAN] {
        has(&solve(&Input { data: "1,2", x: "", y: "", confidence }).unwrap_err(), &["Write 95 for 95%"]);
    }
}

#[test]
fn other_forms() {
    for data in ["(1, 2), (2, 3), (3, 1)", "[[1,2],[2,3],[3,1]]", "| a | b |\n|---|---|\n| 1 | 2 |\n| 2 | 3 |\n| 3 | 1 |", "1\t\t2\n2\t\t3\n3\t\t1", "1;2;\n2;3;\n3;1;", "1,2\\n2,3\\n3,1", "１；2\r\n2；3\r\n3；1", "\u{feff}größe,高さ\n1,2\n2,3\n3,1"] {
        has(&table(data), &["r = -0.5\n", "first pair x = 1, y = 2; last pair x = 3, y = 1."]);
    }
    for x in ["x <- c(1,2,3)", "x = [1, 2, 3]", "1; 2; 3;", "1\t2\t3", "x: 1 2 3"] {
        has(&lists(x, "2 3 1"), &["r = -0.5\n"]);
    }
    has(&table("\"1,500\",\"2,300\"\n\"900\",\"1,100\"\n\"1,800\",\"2,000\""), &["first pair x = 1500, y = 2300"]);
    has(&table("−1,-2\n-2,−3\n-3,-1"), &["first pair x = -1, y = -2"]);
}

/// More digits than an f64 has: as f64 all x would be the same. r by hand: sqrt(3) / 2.
#[test]
fn long_numbers() {
    has(&table("100000000000000000001 1\n100000000000000000002 2\n100000000000000000003 2"), &["r = 0.866025\n"]);
    // 1/10 is the same value however it is written
    has(&table("0.1 1\n0.10 2\n1e-1 3\n0.2 4"), &["There are equal values"]);
}

/// A label, a remark or a unit at the end of a list must not cost a pair. Expected values from
/// scipy 1.18.1 with all pairs: pearsonr gives 0.9831137184790659 for the heights and
/// 0.7745966692414834 for the five pairs.
#[test]
fn words_at_the_ends_of_a_list() {
    let weights = "50,58,65,80";
    for x in ["Heights in 2020: 150, 160, 170, 180", "Heights in 2020:150,160,170,180", "Heights (2020) = 150 160 170 180", "Heights 2020 <- c(150, 160, 170, 180)", "Heights in 2020:\n150\n160\n170\n180"] {
        has(&lists(x, weights), &["r = 0.983114\n", "Pairs (n) = 4", "first pair x = 150, y = 50", "x is “Heights"]);
    }
    has(&table("Heights in 2020: 150, 160, 170, 180\nWeights in 2020: 50, 58, 65, 80"), &["r = 0.983114\n", "x is “Heights in 2020”, y is “Weights in 2020”"]);
    has(&table("Heights in 2020: 150, 160, 170, 180\n50, 58, 65, 80"), &["r = 0.983114\n"]);
    has(&table("Sizes in 2020: 150, 50\n160, 58\n170, 65\n180, 80"), &["r = 0.983114\n", "as a heading and not as a value: “Sizes in 2020”"]);
    has(&lists("1,2,3,4,5", "2,4,5,4,5 # second run"), &["r = 0.774597\n", "Pairs (n) = 5", "as a remark and not as a value: “# second run”"]);
    has(&table("1,2 # first\n2,4\n3,5\n4,4\n5,5 # last"), &["r = 0.774597\n", "Pairs (n) = 5", "“# first”, …"]);
    // Not clear: refused instead of a result without that value
    for x in ["about 1, 2, 3, 4, 5", "1, 2, 3, 4, and 5", "1, 2, 3, 4, 5 cm", "$1, 2, 3, 4, 5", "1, 2, 3, 4, 5 (second run)", "1, 2, 3, 4, 5 #second run", "2nd test: 1, 2, 3, 4, 5", "12:30, 2, 3, 4, 5", "at 12:30, 2, 3, 4, 5", "Group 1:50, 2, 3, 4, 5"] {
        has(&run("", x, "2,4,5,4,5").map(|s| s.report).expect_err(x), &["x: “", "it is not clear if the rest belongs to this value", "Write only the number"]);
        has(&run("", "2,4,5,4,5", x).map(|s| s.report).expect_err(x), &["y: “"]);
    }
    has(&run("", "about 1, 2, 3, 4", "about 2, 4, 5, 4").unwrap_err(), &["x: “about 1”"]);
    // Still missing values or names
    has(&lists("about 1\n2\n3\n4\n5 cm", "2,4,5,4,5"), &["Pairs (n) = 3", "“about 1” is not a plain number", "“5 cm” is not a plain number"]);
    has(&lists("<5, 2, 3, 4, 5", "2,4,5,4,5"), &["Pairs (n) = 4", "“<5” is not a plain number"]);
    has(&lists("1 2 #N/A 4 5", "2,4,5,4,5"), &["Pairs (n) = 4", "pair 3 (x: “#N/A”)"]);
    has(&lists("Group 1, 2, 3, 4", "Group 2, 4, 5, 4"), &["Pairs (n) = 3", "x is “Group 1”, y is “Group 2”"]);
}

/// The message says what most lines have; the counts are known from how the text is made.
#[test]
fn uneven_lines() {
    let long = format!("{}{}", "1\n".repeat(15_000), vec!["1"; 15_000].join(" "));
    let e = refused(&long);
    has(&e, &["Most lines have only one value, but not all: line 15001 has 15000.", "one pair per line"]);
    assert!(!e.contains("two values"));
    has(&refused("1,2\n2,3\n3,4,5"), &["Most lines have two values, but not all: line 3 has 3."]);
    has(&refused("5,1\n5,33\n33,33\n1,5 200 3\n1 500\n2 300\n3,5 1"), &["split at the spaces, with each comma as a part of a number"]);
    has(&refused("1,2,3\n4,5,6\n7,8"), &["more than two columns: line 1 has 3."]);
    has(&refused("1,2,3\n4\n5,6\n1\n2,3"), &["The lines have different numbers of values: line 1 has 3."]);
}

/// 1,000,000 characters take well under a second in a linear program. The long column and
/// wide row took 83 s, as rows times columns. This limit leaves room for a slow debug build.
#[test]
fn large_ragged_input_is_quick() {
    let wide = |n: usize, by: &str| vec!["1"; n].join(by);
    for data in [
        format!("{}{}", "1\n".repeat(249_999), wide(249_999, " ")),
        format!("{}\n{}", wide(249_999, " "), "1\n".repeat(249_999)),
        format!("{}{}", "1,2\n".repeat(124_999), wide(249_999, ",")),
        format!("{}{}", "1;2\n".repeat(19_999), ";".repeat(900_000)),
    ] {
        assert!(data.len() <= MAX_CHARS);
        let start = std::time::Instant::now();
        refused(&data);
        assert!(start.elapsed().as_secs() < 10, "{:?} for {}", start.elapsed(), &data[..20]);
    }
}

#[test]
fn limits_and_picture() {
    let rows = |n: usize| (0..n).map(|i| format!("{i},{}", (i * 7919) % 10_007)).collect::<Vec<_>>().join("\n");
    let s = run(&rows(MAX_PAIRS), "", "").unwrap();
    has(&s.report, &["Pairs (n) = 20,000"]);
    assert!(s.svg.len() < 400_000);
    has(&refused(&rows(MAX_PAIRS + 1)), &["20,001 rows; at most 20,000"]);
    has(&refused(&"é".repeat(MAX_CHARS + 1)), &["longer than 1,000,000 characters"]);
    let s = run("<b>&\tö\n1\t1\n2\t2\n3\t1\n40\t40", "", "").unwrap();
    has(&s.svg, &["&lt;b&gt;&amp;", "ö against", "without it: r = 0<"]);
    assert!(!s.svg.contains("<b>") && !s.svg.contains("NaN"));
    for data in ["1e100 1\n-1e100 2\n3 4", "1e-100 1\n2e-100 2\n0 3"] {
        let s = run(data, "", "").unwrap();
        assert!(!s.svg.contains("NaN") && !s.svg.contains("inf") && !s.report.contains("NaN"), "{}", s.report);
    }
}
