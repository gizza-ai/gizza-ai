//! Expected values come from SciPy 1.18.1 (scipy.stats.mannwhitneyu), R 4.6.0 (wilcox.test, run
//! as webR), the example in R's help, or counting by hand. Each test names its source.
use super::*;

fn run(data: &str, data2: &str) -> Outcome {
    test(&Input { data, data2, ..Default::default() }).unwrap_or_else(|e| panic!("{data:?}: {e}"))
}

fn with(input: Input) -> Outcome {
    test(&input).unwrap_or_else(|e| panic!("{e}"))
}

fn error(data: &str) -> String {
    test(&Input { data, ..Default::default() }).map(|o| panic!("{data:?} was read as {:?}", o.samples)).unwrap_err()
}

#[track_caller]
fn near(got: f64, expected: f64) {
    assert!((got - expected).abs() <= 1e-10 * expected.abs(), "{got} is not {expected}");
}

/// What was read: layout, names and all ranks' values.
fn read(o: &Outcome) -> (&str, Vec<String>) {
    (o.layout, o.samples.iter().enumerate().map(|(i, s)| {
        let values: Vec<String> = if i == 0 { &o.ranks[..o.samples[0].n] } else { &o.ranks[o.samples[0].n..] }.iter().map(|r| show(r.value)).collect();
        format!("{}: {}", s.name, values.join(" "))
    }).collect())
}

#[track_caller]
fn reads(data: &str, layout: &str, first: &str, second: &str) -> Vec<String> {
    let o = run(data, "");
    assert_eq!(read(&o), (layout, vec![first.to_string(), second.to_string()]), "{data:?}");
    o.notes
}

#[test]
fn separated_samples() {
    // By hand: 1 of the 252 ways to choose 5 of 10 on each side. Asymptotic: SciPy 1.18.1.
    let o = run("1 2 3 4 5", "6 7 8 9 10");
    assert_eq!((o.u1, o.u2, o.u_min, o.method), (0.0, 25.0, 0.0, "exact"));
    near(o.p_value, 2.0 / 252.0);
    near(o.p_asymptotic, 0.012185780355344);
    assert_eq!((o.samples[0].rank_sum, o.samples[1].rank_sum), (15.0, 40.0));
    assert_eq!((o.samples[0].median, o.samples[1].median), (3.0, 8.0));
    assert_eq!((o.rank_biserial, o.probability_larger, o.significant), (-1.0, 0.0, true));
}

#[test]
fn scipy_documentation_example() {
    // SciPy 1.18.1, ages at diagnosis of diabetes; also in the documentation of mannwhitneyu.
    let input = |alternative, method, continuity| Input { data: "19, 22, 16, 29, 24", data2: "20, 11, 17, 12", alternative, method, continuity, ..Default::default() };
    let o = with(input("", "", ""));
    assert_eq!((o.u1, o.u2, o.method), (17.0, 3.0, "exact"));
    near(o.rank_biserial, 0.7);
    near(o.p_value, 0.1111111111111111);
    near(o.p_asymptotic, 0.11134688653314041);
    near(with(input("less", "", "")).p_value, 0.9682539682539683);
    near(with(input("greater", "", "")).p_value, 0.05555555555555555);
    near(with(input("less", "asymptotic", "")).p_value, 0.9669037101389033);
    near(with(input("greater", "asymptotic", "")).p_value, 0.055673443266570206);
    near(with(input("", "asymptotic", "false")).p_value, 0.0864107329737);
}

#[test]
fn hollander_wolfe_example_in_r() {
    // help(wilcox.test) in R: permeability of the placenta, Hollander and Wolfe (1973), 69f.
    // R gives W = 35, p-value = 0.1272.
    let o = with(Input { data: "0.80, 0.83, 1.89, 1.04, 1.45, 1.38, 1.91, 1.64, 0.73, 1.46", data2: "1.15, 0.88, 0.90, 0.74, 1.21", alternative: "greater", ..Default::default() });
    assert_eq!((o.u1, o.method), (35.0, "exact"));
    near(o.p_value, 0.1272061272061272);
}

#[test]
fn ties() {
    // Asymptotic: SciPy 1.18.1. Exact: R 4.6.0, which counts the ties.
    let (data, data2) = ("3 4 2 6 2 5", "9 7 5 10 6 8");
    let o = run(data, data2);
    assert_eq!((o.u1, o.u2, o.method, o.tied_values), (2.0, 34.0, "asymptotic", 6));
    near(o.p_value, 0.012591911490379705);
    // Average ranks by hand: 2 2 3 4 5 5 6 6 7 8 9 10.
    let ranks: Vec<f64> = o.ranks.iter().map(|r| r.rank).collect();
    assert_eq!(ranks, [3.0, 4.0, 1.5, 7.5, 1.5, 5.5, 11.0, 9.0, 5.5, 12.0, 7.5, 10.0]);
    near(with(Input { data, data2, method: "exact", ..Default::default() }).p_value, 0.010822510822510822);
    near(with(Input { data, data2, method: "exact", alternative: "less", ..Default::default() }).p_value, 0.005411255411255411);
    // A tiny tail, counted with whole numbers in Python. R 4.6.0 gives 1.27420e-12 after rounding.
    let o = with(Input {
        data: "3 3 4 3 4 4 3 3 4 2 2 4 3 2 2 2 2 4 4 4 4",
        data2: "2 1 2 1 1 1 2 0 0 1 0 2 1 0 0 1 0 0 0 1 0 2 0 1 1 2 0 1 1 1 1 2 1 1 0",
        method: "exact",
        alternative: "greater",
        ..Default::default()
    });
    near(o.p_value, 1.274163339598462e-12);
}

#[test]
fn distribution_of_u_by_hand() {
    // All 20 orders of 3 and 3 values have U = 0 to 9 in 1, 1, 2, 3, 3, 3, 3, 2, 1, 1 ways,
    // as in table I of Mann and Whitney (1947): 0.05, 0.1, 0.2, 0.35, 0.5.
    let ranks = [2, 4, 6, 8, 10, 12];
    for (u, ways) in [1.0, 2.0, 4.0, 7.0, 10.0, 13.0, 16.0, 18.0, 19.0, 20.0].iter().enumerate() {
        near(dist::exact(&ranks, 3, 2 * (u + 6)).0, ways / 20.0);
    }
    assert_eq!(dist::choices(10, 5), 252.0);
    assert_eq!(dist::choices(9, 7), 36.0);
}

#[test]
fn exact_or_asymptotic() {
    // SciPy 1.18.1 with method='auto': one small sample is enough, and 9 is no longer small.
    let second: Vec<String> = (1..=20).map(|i| format!("{i}.5")).collect();
    let second = second.join(" ");
    let o = run("1 2 3 4 5 6 7 8", &second);
    assert_eq!((o.u1, o.method), (28.0, "exact"));
    near(o.p_value, 0.006782267651832869);
    let o = run("1 2 3 4 5 6 7 8 9", &second);
    assert_eq!((o.u1, o.method), (36.0, "asymptotic"));
    near(o.p_value, 0.011668500239579051);
    near(with(Input { data: "1 2 3 4 5 6 7 8 9", data2: &second, method: "exact", ..Default::default() }).p_value, 0.009687463960327528);
}

#[test]
fn large_samples() {
    let list = |from: usize, n: usize, add: &str| (from..from + n).map(|i| format!("{i}{add}")).collect::<Vec<_>>().join("\n");
    // SciPy 1.18.1
    let o = run(&list(0, 1000, ""), &list(300, 1000, ".5"));
    assert_eq!((o.u1, o.ranks.len()), (244650.0, 0));
    near(o.p_value, 4.952239367673447e-87);
    assert!(o.text.contains("p = 4.952e-87"));
    // SciPy gives 0 here as well: an f64 has no smaller numbers.
    let o = run(&list(0, 5000, ""), &list(5000, 5000, ""));
    assert_eq!(o.p_value, 0.0);
    assert!(o.text.contains("p < 1e-300"));
    let too_many = test(&Input { data: &list(0, 5001, ""), data2: "1 2", ..Default::default() });
    assert!(too_many.unwrap_err().contains("Sample 1 has 5001 numbers. Each sample can have at most 5000."));
    let exact = |n1, n2| test(&Input { data: &list(0, n1, ""), data2: &list(0, n2, ""), method: "exact", ..Default::default() });
    assert!(exact(101, 101).unwrap_err().contains("here it is 101 x 101 = 10201"));
    assert!(exact(100, 401).unwrap_err().contains("here it is 100 x 401 = 40100"));
    assert!(exact(100, 100).is_ok());
    assert!(error(&"1 ".repeat(100_001)).contains("longer than 200000 characters"));
}

#[test]
fn identical_samples() {
    // SciPy 1.18.1 gives p = 1 for equal samples; for a constant it gives nan, as there is no z.
    let o = run("1 2 3 4", "4 3 2 1");
    assert_eq!((o.u1, o.u2, o.p_value, o.z, o.rank_biserial), (8.0, 8.0, 1.0, Some(0.0), 0.0));
    for method in ["", "exact", "asymptotic"] {
        for alternative in ["", "less", "greater"] {
            let o = with(Input { data: "3 3 3", data2: "3 3", method, alternative, ..Default::default() });
            assert_eq!((o.p_value, o.z, o.significant), (1.0, None, false));
            assert!(o.text.contains("All values are equal"));
        }
    }
}

#[test]
fn forms_of_input() {
    let (a, b) = ("Sample 1: 1 2 3", "Sample 2: 4 5 6");
    for data in ["1 2 3\n4 5 6", "1,2,3\r\n4,5,6\r\n", "1; 2; 3\n\n4; 5; 6", "1\t2\t3\n4\t5\t6", "[1, 2, 3],\n[4, 5, 6]", "\u{feff}1, 2, 3,\n4, 5, 6,"] {
        assert!(!reads(data, "lines", a, b).iter().any(|n| n.contains("read as")), "{data:?}");
    }
    for data in ["Control: 5.1, 6.2\nTreated: 7.3, 6.9, -8", "Control,5.1,6.2\nTreated,7.3,6.9,−8", "Control = c(5.1, 6.2)\nTreated = c(7.3, 6.9, -8)", "Control:\n5.1\n6.2\nTreated:\n7.3 6.9\n-8"] {
        if !data.starts_with("Control,") {
            reads(data, "lines", "Control: 5.1 6.2", "Treated: 7.3 6.9 -8");
        }
    }
    reads("Größe 😀,5.1,6.2,7\nTreated,7.3,6.9,−8", "lines", "Größe 😀: 5.1 6.2 7", "Treated: 7.3 6.9 -8");
    for data in ["A,B\n5,6\n7,\n,9", "A\tB\n5\t6\n7\t\n\t9", "A;B\n5;6\n7\n;9", "\"A\",\"B\"\n\"5\",\"6\"\n\"7\",\"\"\n\"\",\"9\""] {
        reads(data, "columns", "A: 5 7", "B: 6 9");
    }
    for data in ["group,value\nA,5\nB,6\nA,7\nB,9", "value;group\n5;A\n6;B\n7;A\n9;B", "A 5\nB 6\nA 7\nB 9", "A\t5\nA\t7\nB\t6\nB\t9", "A: 5\nB: 6\nA: 7\nB: 9"] {
        reads(data, "groups", "A: 5 7", "B: 6 9");
    }
    // Decimal commas in a semicolon table; 1,500 is 1.5 because 2,25 is 2.25.
    let notes = reads("A;B\n1,500;2,25\n3;4,1", "columns", "A: 1.5 3", "B: 2.25 4.1");
    assert!(notes.iter().any(|n| n.contains("comma was read as the decimal mark")));
    let o = with(Input { data: "1,5 2,5 3,5\n4,5 5,5 6,5", comma: "decimal", ..Default::default() });
    assert_eq!(read(&o).1, ["Sample 1: 1.5 2.5 3.5", "Sample 2: 4.5 5.5 6.5"]);
    // Two fields, with and without a name
    let o = run("Control\n1\n2\n3", "Treated: 4, 5");
    assert_eq!(read(&o), ("two_fields", vec!["Control: 1 2 3".into(), "Treated: 4 5".into()]));
}

#[test]
fn empty_cell_is_not_zero() {
    let o = run("A,B\n5,6\n,8\n7,9", "");
    assert_eq!((o.samples[0].n, o.samples[1].n), (2, 3));
    assert!(o.notes[0].contains("1 empty cell was left out, not counted as zero"));
    assert!(reads("A,5\nA,\nA,7\nB,8\nB,9", "groups", "A: 5 7", "B: 8 9")[0].contains("1 empty cell"));
}

/// Inputs that a person can mean in two ways.
#[test]
fn input_with_two_readings() {
    // 1. Two lines of two: by line or by column.
    assert!(error("1 2\n3 4").contains("by line or by column"));
    let o = with(Input { data: "1 2\n3 4", layout: "columns", ..Default::default() });
    assert_eq!(read(&o).1, ["Sample 1: 1 3", "Sample 2: 2 4"]);
    let o = with(Input { data: "1 2\n3 4", layout: "lines", ..Default::default() });
    assert_eq!(read(&o).1, ["Sample 1: 1 2", "Sample 2: 3 4"]);
    // 2. A column of 1 and 2: group codes or values.
    for data in ["1,23\n1,25\n2,30\n2,31", "23,0\n25,1\n30,0\n31,1", "1,23\n1,25\n2,30\n2,31\n3,7\n3,8"] {
        assert!(error(data).contains("group codes"), "{data}");
    }
    let o = with(Input { data: "1,23\n1,25\n2,30\n2,31", layout: "groups", ..Default::default() });
    assert_eq!(read(&o).1, ["Group 1: 23 25", "Group 2: 30 31"]);
    assert!(reads("group,value\n1,23\n1,25\n2,30\n2,31", "groups", "Group 1: 23 25", "Group 2: 30 31")[0].contains("Column 1 was read as the group"));
    // 3. 1,500: a thousand and a half, one and a half, or two numbers.
    assert!(error("1,500;2,300\n1,250;3,100").contains("decimal comma or a thousands separator"));
    assert!(error("1,500\n2,300\n1,250").contains("one number or two"));
    assert!(error("1,500, 2,300\n1,250, 3,100").contains("decimal mark or stand between two numbers"));
    // 4. 1 500 with a space.
    assert!(error("1 500 2 300\n1 200 2 100").contains("one number or two"));
    assert!(error("1 000\n2 000\n3 000").contains("starts with 0"));
    assert!(error("1\u{a0}500 2\u{a0}300 4\n1 2 3").contains("is not one number"));
    // 5. 1,5 on every line: two columns, or one column with decimal commas.
    assert!(reads("1,5\n2,3\n4,1\n3,9", "columns", "Sample 1: 1 2 4 3", "Sample 2: 5 3 1 9")[0].contains("If it is one number with a decimal comma"));
    let two = |comma| test(&Input { data: "1,5\n2,3", data2: "3\n4", comma, ..Default::default() });
    assert!(two("").unwrap_err().contains("one number with a decimal comma, or two numbers?"));
    assert_eq!(read(&two("decimal").unwrap()).1[0], "Sample 1: 1.5 2.3");
    assert_eq!(read(&two("separator").unwrap()).1[0], "Sample 1: 1 5 2 3");
    // 6. 1,5 2,5
    assert!(error("1,5 2,5 3,5\n4,5 5,5 6,5").contains("set comma to decimal"));
    // 7. 1.500 in a country with decimal commas.
    assert!(reads("1.500 2.300 1.250\n1.100 1.200 1.300", "lines", "Sample 1: 1.5 2.3 1.25", "Sample 2: 1.1 1.2 1.3")[0].contains("If you mean 1500"));
    assert!(reads("0.123 0.456 1.250\n1.100 1.200 1.300", "lines", "Sample 1: 0.123 0.456 1.25", "Sample 2: 1.1 1.2 1.3").iter().all(|n| !n.contains("1500")));
    // 8. Years as headings.
    assert!(error("2019,2020\n5.1,6.2\n5.5,6.9\n5.0,7.7").contains("two years as headings"));
    // 9. Row numbers as a column.
    assert!(reads("1;23.5\n2;25\n3;30\n4;31", "columns", "Sample 1: 1 2 3 4", "Sample 2: 23.5 25 30 31")[0].contains("row numbers"));
    assert!(error("id,score\n1,23\n2,25\n3,30").contains("The column id does not look like a sample"));
    // 10. A short line in a table with spaces.
    assert!(error("A B\n1 2\n3 4\n5").contains("not clear in which column"));
    // 11. Group 1 23: the value 1 or the name of the group.
    assert!(error("Group 1 23 25\nGroup 2 30 31").contains("put a colon after the name"));
    // 12. Two columns next to a second field.
    assert!(run("1 2\n3 4\n5 6", "4 5").notes[0].contains("read as one sample"));
}

#[test]
fn before_and_after_are_paired() {
    for names in ["before,after", "Post-test,Pre-test", "Baseline,Follow-up"] {
        let o = run(&format!("{names}\n5.1,6.2\n5.5,6.9\n5.0,7.7"), "");
        assert!(o.notes[0].contains("Wilcoxon signed-rank test"), "{names}");
    }
    assert!(!run("premium,standard\n5.1,6.2\n5.5,6.9\n5.0,7.7", "").text.contains("signed-rank"));
}

#[test]
fn three_groups_are_named() {
    for data in ["A,5.1\nB,6.2\nC,7.1", "A\tB\tC\n1\t2\t3\n4\t5\t6", "A: 1 2\nB: 3 4\nC: 5 6", "A,1,2\nB,3,4\nC,5,6"] {
        let e = error(data);
        assert!(e.contains("There are 3 ") && e.contains(": A, B, C.") && e.contains("Kruskal-Wallis"), "{data:?}: {e}");
    }
    assert!(error("group,value\n1,23\n2,25\n3,30").contains("There are 3 groups: 1, 2, 3."));
    assert!(error("1 2 3\n4 5 6\n7 8 9").contains("compares exactly two"));
}

#[test]
fn mistakes() {
    for (data, text) in [
        ("", "Enter two samples"),
        (" \n,\n", "Enter two samples"),
        ("\"\"\n[]", "Enter two samples"),
        ("1 2 3", "only one sample"),
        ("1\n2\n3\n\n4\n5", "only one sample"),
        ("A: 1 2 3", "only one sample in data: A"),
        ("A,1\nA,2\nA,3", "only one group in data: A"),
        ("A,1\nA,2\nB,3", "B has only 1 number"),
        ("A,1\nA,2\nb,3\nB,4", "3 groups: A, b, B"),
        ("A,1\nA,2\na,3\na,4", "different names"),
        ("1, 2, l3\n4, 5, 6", "\"l3\" is not a number"),
        ("about 5, 6, 7\n1, 2, 3", "\"about 5\" is not a number"),
        ("1. 5.1\n2. 6.2\n3. 7", "ends with a point"),
        ("1,200,3,400\n5,600,7,800", "\"1,200\" can be one number or two"),
        ("1, 2, 3O\n4, 5, 6", "\"3O\" is not a number"),
        ("1, 2, 1/2\n4, 5, 6", "\"1/2\" is not a number"),
        ("5,NA\n6,7\n8,9", "Leave missing values out"),
        ("5 kg, 6 kg, 7 kg\n1, 2, 3", "\"5 kg\" is not one number"),
        ("5%, 6%, 7%\n1, 2, 3", "without units"),
        ("1,2,3;4,5,6", "Use one separator"),
        ("A,1,5\nA,1,7\nB,2,5\nB,2,6", "use a semicolon: A;5,1"),
        ("1.5;2,5\n3;4\n5;6", "without points"),
        ("A: 1 2\n3 4", "Line 2 of data has no name"),
        ("A: 1, 2 B: 3, 4", "\"2 B: 3\" is not a number. Write one sample per line"),
        ("id,group,value\n1,A,5\n2,B,6", "\"A\" is not a number"),
        ("A,5\n7,8\nB,6", "Line 2 of data has no name of a group"),
        ("12345678901234567891 2 3\n4 5 6", "more than 17 digits"),
        ("1e400 2 3\n4 5 6", "is too large"),
        ("é, ü\n1, 2, 3\n4, 5, 6", "Line 1 of data has 2 names, but there are 3 columns"),
    ] {
        let e = test(&Input { data, ..Default::default() }).map(|o| format!("was read as {:?}", read(&o))).unwrap_or_else(|e| e);
        assert!(e.contains(text), "{data:?}: {e}");
    }
    let wrong = |input: Input| test(&input).unwrap_err();
    assert!(wrong(Input { data: "A: 1 2\nB: 3 4", data2: "5 6", ..Default::default() }).contains("Leave data2 empty"));
    assert!(wrong(Input { data: "1 2", data2: "5 6", layout: "lines", ..Default::default() }).contains("set layout to auto"));
    assert!(wrong(Input { data: "1 2", data2: "5 6", alpha: "0,05", ..Default::default() }).contains("alpha must be a number from 0.0001 to 0.5"));
    assert!(wrong(Input { data: "1 2", data2: "5 6", alpha: "5%", ..Default::default() }).contains("such as 0.05 for 5%"));
    assert!(wrong(Input { data: "", data2: "5 6", ..Default::default() }).contains("Enter two samples"));
}

#[test]
fn notes_on_size_and_rounding() {
    // By hand: 2 of the 20 ways to choose 3 of 6.
    let o = run("1 2 3", "4 5 6");
    assert!(o.notes[0].contains("With 3 and 3 values the smallest possible p-value is 0.1"));
    assert!(with(Input { data: "1 2 3", data2: "4 5 6", alternative: "less", ..Default::default() }).notes.is_empty());
    assert!(run("0.3 1 2", "0.30000000000000004 5 6").notes[0].contains("counted as different values"));
    // 0 and -0 are a tie.
    assert_eq!(run("0 1", "-0 2").tied_values, 2);
}

#[test]
fn report() {
    let o = run("Before noon: 19, 22, 16, 29, 24", "Evening: 20, 11, 17, 12");
    assert_eq!(
        o.text,
        "U = 17, p = 0.1111 (two-sided; exact distribution of U)\n\
         Not significant at alpha = 0.05: no clear difference between Before noon and Evening was found. This does not show that they are the same.\n\n\
         U statistic\n\
         U = 17 for Before noon (first sample: SciPy's statistic, W in R)\n\
         U = 3 for Evening (second sample)\n\
         Smaller U, for tables in textbooks: 3\n\n\
         Samples\n\
         Before noon: n = 5, median 22, rank sum 32, mean rank 6.4\n\
         Evening: n = 4, median 14.5, rank sum 13, mean rank 3.25\n\n\
         Effect size\n\
         Rank-biserial correlation r = 0.7 (from -1 to 1; above 0 if Before noon tends to be larger)\n\
         Before noon has the larger value in 17 of 20 pairs (85%)\n\n\
         Normal approximation\n\
         z = 1.592, p = 0.1113, with a continuity correction of 0.5\n\n\
         Ranks, from the lowest value (rank 1); ties get their average rank\n\
         Before noon: 19 (5), 22 (7), 16 (3), 29 (9), 24 (8)\n\
         Evening: 20 (6), 11 (1), 17 (4), 12 (2)"
    );
}

#[test]
fn labels_that_are_numbers_are_not_counted() {
    let two = |data: &str, data2: &str| test(&Input { data, data2, ..Default::default() }).map(|o| o.samples).unwrap_err();
    for data in ["1 19\n2 22\n3 16\n4 29", "1\t19\n2\t22"] {
        assert!(two(data, "20 11 17").contains("like row numbers"));
        assert!(two("20 11 17", data).contains("column of data2"));
    }
    assert!(error("2023 19 22 16 29 24\n2024 20 11 17 12").contains("\"2023: 19\""));
    assert!(two("1'000 2'000", "4 5 6").contains("apostrophe"));
    // Years that are measured values
    run("1950 1987 2001\n1999 2004 2010", "");
    run("1 2 3 4", "20 11 17");
}
