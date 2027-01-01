//! Expected values come from scipy.optimize.linprog (HiGHS, SciPy 1.18.1), run outside
//! this repository, and from the published examples named at each test.
use crate::{report, solve, Answer, Check, Solved, Value, MAX_CHARS};

fn ok(problem: &str) -> Solved {
    solve(problem, "").unwrap_or_else(|e| panic!("{problem}: {e}"))
}

fn err(problem: &str) -> String {
    solve(problem, "").err().unwrap_or_else(|| panic!("{problem}: no error"))
}

fn text(values: &[Value]) -> String {
    values.iter().map(|v| format!("{}={}", v.name, v.amount.exact.as_deref().unwrap_or("?"))).collect::<Vec<_>>().join(" ")
}

/// The optimum, the point and the shadow prices ("-" if left out).
fn optimal(problem: &str) -> (String, String, String) {
    let s = ok(problem);
    let Answer::Optimal { optimum, solution, constraints, .. } = &s.answer else { panic!("{problem}: {}", report(&s)) };
    let price = |c: &Check| c.shadow_price.as_ref().map_or("-".into(), |p| p.exact.clone().unwrap_or_default());
    (optimum.exact.clone().unwrap_or_default(), text(solution), constraints.iter().map(price).collect::<Vec<_>>().join(" "))
}

fn is(problem: &str, optimum: &str, point: &str, prices: &str) {
    assert_eq!(optimal(problem), (optimum.into(), point.into(), prices.into()), "{problem}");
}

fn note(problem: &str, part: &str) {
    let s = ok(problem);
    assert!(s.notes.iter().any(|n| n.contains(part)), "{problem}: {:?}", s.notes);
}

fn fails(problem: &str, part: &str) {
    let e = err(problem);
    assert!(e.contains(part), "{problem}: {e}");
}

#[test]
fn published_examples() {
    // Hillier and Lieberman, Introduction to Operations Research: Wyndor Glass Co.,
    // Z = 36 at (2, 6), shadow prices 0, 3/2, 1.
    is("max 3x1 + 5x2; x1 <= 4; 2x2 <= 12; 3x1 + 2x2 <= 18", "36", "x1=2 x2=6", "0 3/2 1");
    // Cormen et al., Introduction to Algorithms, section 29.3: 28 at (8, 4, 0).
    is("max 3x1 + x2 + 2x3; x1 + x2 + 3x3 <= 30; 2x1 + 2x2 + 5x3 <= 24; 4x1 + x2 + 2x3 <= 36", "28", "x1=8 x2=4 x3=0", "0 1/6 2/3");
    // Example in the documentation of scipy.optimize.linprog: -22 at (10, -3).
    is("min -x0 + 4x1; -3x0 + x1 <= 6; x0 + 2x1 <= 4; x1 >= -3; x0 free", "-22", "x0=10 x1=-3", "0 -1 6");
}

#[test]
fn cycling_and_klee_minty() {
    // Beale's example (1955), on which the plain simplex method cycles: -1/20.
    is("min -3/4*x4 + 150x5 - 1/50*x6 + 6x7; 1/4*x4 - 60x5 - 1/25*x6 + 9x7 <= 0; 1/2*x4 - 90x5 - 1/50*x6 + 3x7 <= 0; x6 <= 1", "-1/20", "x4=1/25 x5=0 x6=1 x7=0", "0 -3/2 -1/20");
    // Klee and Minty (1972), in Chvatal's form: the optimum is 100^(n-1).
    let klee_minty = |n: u32| {
        let sum = |k: u32| (1..k).map(|j| format!("{}*x{j} + ", 2 * 10u64.pow(k - j))).collect::<String>();
        let rows: String = (1..=n).map(|i| format!("; {}x{i} <= {}", sum(i), 100u64.pow(i - 1))).collect();
        format!("max {}{rows}", (1..=n).map(|j| format!("{}*x{j}", 10u64.pow(n - j))).collect::<Vec<_>>().join(" + "))
    };
    assert_eq!(optimal(&klee_minty(5)).0, "100000000");
    assert_eq!(optimal(&klee_minty(9)).0, "10000000000000000");
}

#[test]
fn compared_with_highs() {
    is("max 3x + 5y; x + 2y <= 14; 3x - y >= 0; x - y <= 2", "38", "x=6 y=4", "8/3 0 1/3");
    is("max 45 tables + 80 chairs; 5 tables + 20 chairs <= 400; 10 tables + 15 chairs <= 450", "2200", "tables=24 chairs=14", "1 4");
    is("min 0.6 oats + 0.9 milk; 110 oats + 160 milk >= 2000; 4 oats + 8 milk >= 55; oats <= 12", "441/40", "oats=12 milk=17/4", "9/1600 0 -3/160");
    is("min 2x + 3y + z; x + y <= 5; y + 2z >= 3; x + 2y + 3z = 10", "10/3", "x=0 y=0 z=10/3", "0 0 1/3");
    is("max x + y; x + 2y <= 2; 3x + y <= 2", "6/5", "x=2/5 y=4/5", "2/5 1/5");
    is("max 7x - 3y + 2.5z; x + 2y - z <= 8.5; -2x + y + z <= 4; x + y + z = 6.25", "175/4", "x=25/4 y=0 z=0", "0 0 7");
    // A transportation problem: 870.
    let plants = [[8, 6, 10], [9, 12, 13], [14, 9, 16]];
    let costs: Vec<String> = (0..9).map(|k| format!("{}*x{}{}", plants[k / 3][k % 3], k / 3 + 1, k % 3 + 1)).collect();
    let supply = "x11 + x12 + x13 <= 35; x21 + x22 + x23 <= 50; x31 + x32 + x33 <= 40";
    let demand = "x11 + x21 + x31 = 45; x12 + x22 + x32 = 20; x13 + x23 + x33 = 30";
    assert_eq!(optimal(&format!("min {}; {supply}; {demand}", costs.join(" + "))).0, "870");
}

#[test]
fn free_variables() {
    // HiGHS with bounds=(None, None): -6.5 at (0.5, -3.5); with the default bounds: 0.
    let problem = "min x + 2y; x + y >= -3; x - y <= 4";
    let s = solve(problem, "free").unwrap();
    let Answer::Optimal { optimum, solution, .. } = &s.answer else { panic!() };
    assert_eq!((optimum.decimal.as_str(), text(solution).as_str()), ("-6.5", "x=1/2 y=-7/2"));
    assert_eq!(s.free, ["x", "y"]);
    let s = ok(problem);
    assert_eq!(s.assumed, ["x", "y"]);
    assert!(report(&s).contains("Assumed: x, y >= 0."));
    assert_eq!(optimal(problem).0, "0");
    for way in ["x, y free", "x free; y free", "free x, y", "free: x, y", "x and y are free", "x, y unrestricted in sign", "x free, y urs"] {
        assert_eq!(optimal(&format!("{problem}; {way}")).0, "-13/2", "{way}");
    }
    // A limit in the problem holds in both modes.
    assert_eq!(text(&match solve("min x + y; x, y >= 0", "free").unwrap().answer { Answer::Optimal { solution, .. } => solution, _ => panic!() }), "x=0 y=0");
    note("min x; x free; x >= 0", "x >= 0 still holds");
    fails("min x; x free; x nonnegative", "both free and nonnegative");
    fails("min x; x >= 1; y free", "\"y\" is declared, but");
    assert!(solve("min x", "all").err().unwrap().contains("nonnegative or free"));
}

#[test]
fn infeasible_and_unbounded() {
    let conflict = |p: &str| match ok(p).answer {
        Answer::Infeasible { conflict } => conflict.join("; "),
        _ => panic!("{p}"),
    };
    assert_eq!(conflict("max x + y; x + y <= 4; x >= 3; y >= 2; x <= 100"), "x + y <= 4; x >= 3; y >= 2");
    assert_eq!(conflict("max x; x + y <= -1; x <= 9"), "x + y <= -1; x >= 0 (assumed); y >= 0 (assumed)");
    note("max x; x + y <= -1", "add \"x, y free\"");
    assert_eq!(conflict("max x; 2x + 2y = 3; x + y = 2"), "2x + 2y = 3; x + y = 2");
    assert_eq!(conflict("max x; 0 >= 2"), "0 >= 2");
    let ray = |p: &str| match ok(p).answer {
        Answer::Unbounded { start, direction } => format!("{} / {}", text(&start), text(&direction)),
        _ => panic!("{p}"),
    };
    assert_eq!(ray("max x + 2y; x - y <= 1"), "x=0 y=0 / x=0 y=1");
    assert_eq!(ray("min x; x + 2y = 3; x, y free"), "x=3 y=0 / x=-2 y=1");
    assert_eq!(ray("max x"), "x=0 / x=1");
    assert_eq!(optimal("min x").0, "0");
}

#[test]
fn several_optima() {
    let other = |p: &str| match ok(p).answer {
        Answer::Optimal { solution, other, .. } => (text(&solution), other.map(|o| text(&o))),
        _ => panic!("{p}"),
    };
    // Every point of the edge from (0, 6) to (4, 2) has the value 12.
    assert_eq!(other("max 2x + 2y; x + y <= 6; x <= 4"), ("x=0 y=6".into(), Some("x=4 y=2".into())));
    // A free variable that the constraints do not limit.
    assert_eq!(other("max x; x + y - z <= 3; x <= 1; y, z free").1.is_some(), true);
    // A zero reduced cost alone does not mean that there is another optimum: here
    // x <= 0 and y <= 0 leave only one point.
    assert_eq!(other("max x; x + y <= 0; x - y <= 0"), ("x=0 y=0".into(), None));
}

/// Inputs that a person could mean in two ways.
#[test]
fn input_with_two_readings() {
    // 1: 1500, 1.5, or the end of a constraint
    fails("max x; x <= 1,500", "could be a decimal comma, a thousands separator");
    fails("max x + y; x <= 8,2y <= 3", "could be a decimal comma, a thousands separator");
    fails("max x; x <= 1, 500", "A comma separates constraints");
    fails("max x; x <= 1 500", "two numbers without a sign");
    note("max x; x <= 1.500", "read as 1.5,");
    // 2: one variable or a product
    fails("max xy; x <= 3; y <= 2", "the product x*y");
    fails("max x1x2; x1 <= 3; x2 <= 2", "a product or a sum with a missing sign");
    note("max 2xy; xy <= 3", "name of one variable");
    // 3: a variable x2 or x squared
    note("max x + x2; x + x2 <= 3", "two different variables");
    note("max x2; x2 <= 3", "not as a power of x");
    fails("max x^2; x <= 3", "no powers");
    // 4: (1/2)x or 1/(2x)
    note("max 1/2x; x <= 3", "a fraction times the variable");
    // 5: a limit below 0, although variables are >= 0
    note("min x; x >= -5", "replaces the usual x >= 0");
    is("min x; x >= -5; x >= 0", "0", "x=0", "0 1");
    is("min x; -x <= 5", "-5", "x=-5", "-1");
    fails("max x; x <= -5", "Add \"x free\"");
    fails("max x; 2x = -6", "equal to -3");
    assert!(matches!(ok("max x; x <= -5; x >= 0").answer, Answer::Infeasible { .. }));
    // 6: strict limits
    note("max x; x < 5", "read as <=");
    note("max x; x < 5", "approached, not reached");
    // 7: number of the constraint or a factor
    fails("max x; 2. x + y <= 4", "the number of the constraint or a factor");
    fails("max x; (2) x + y <= 4", "the number of the constraint or a factor");
    is("max x; 2) x + y <= 4", "4", "x=4 y=0", "1");
    is("max x; (2)x + y <= 4", "2", "x=2 y=0", "1/2");
    // 8: the same variable or two
    fails("max X + x; x <= 3", "Both \"X\" and \"x\"");
    fails("max x1 + x_1; x1 <= 3", "Both \"x1\" and \"x_1\"");
    // 9: the objective's name or a variable
    fails("max z = 3x; x + z <= 4", "name of the objective and also a variable");
    // 10: scientific notation or a variable e
    note("max 2e3x; x <= 1", "scientific notation");
    fails("max 2e3 + e; e <= 1", "scientific notation or contain the variable e");
    // 11: every variable or one with this name
    note("max x1 + x2; x1 + x2 <= 4; x_i >= 0", "\"x_i\" is left out");
    assert!(solve("min x1 + x2; x1 + x2 <= 4; x_i >= 0", "free").err().unwrap().contains("write out every name"));
}

#[test]
fn ways_to_write_it() {
    let same = [
        "maximize z = 3x + 5y subject to x + 2y <= 14, 3x - y >= 0, x - y <= 2, x, y >= 0",
        "Maximise: 3 x + 5*y\nSubject to:\n  c1: x + 2y ≤ 14\n  c2: 3x − y ≥ 0\n  c3: x - y =< 2\nEnd",
        "MAX\n3x+5y\ns.t.\nx+2y<=14\n0<=3x-y\n2>=x-y",
        "max f(x, y) = 3x + 5y; x <= 14 - 2y and y <= 3x and x <= y + 2",
        "max profit: 5y + 2(x + y) + x - 2y; (x + 2y)/2 <= 7; 3x - y => 0; x - y < = 2;;",
        "x + 2y <= 14\\n3x - y \\geq 0\\nx - y \\le 2\\nmax 3x + 5y",
        "max 3·x + 5×y st x + y*2 <= 14; 3x - y >= 0; x - y - 2 <= 0; x, y non-negative",
    ];
    for p in same {
        let Answer::Optimal { optimum, .. } = ok(p).answer else { panic!("{p}") };
        assert_eq!(optimum.decimal, "38", "{p}");
    }
    is("max é + 2ß₁; é + ß₁ <= 3; ß₁ <= 1", "4", "é=2 ß1=1", "1 1");
    is("min x + y + 10; 1 <= x <= 5; 9 >= y >= 2", "13", "x=1 y=2", "1 0 0 1");
    note("max x; x - x <= 2; x <= 1", "\"0 <= 2\" has no variables left. It always holds");
    note("max 5; x <= 1", "objective has no variables");
    assert_eq!(ok("max x; labor cost: x <= 1").constraints, ["x <= 1"]);
}

#[test]
fn constraints_read_back_the_same() {
    let problem = "min 2*e3 + 1/3*x - 0.25 oak_tables - e + 7; 1.5x - 2*e3 + e >= 1/7 - oak_tables; 3 >= 2 oak_tables; e = 2; x + e3 <= 100000000000000000000";
    let s = ok(problem);
    let again = ok(&format!("min {}; {}", s.objective, s.constraints.join("; ")));
    assert_eq!((&again.objective, &again.constraints), (&s.objective, &s.constraints));
    assert_eq!(s.objective, "2*e3 + (1/3)x - 0.25 oak_tables - e + 7");
}

#[test]
fn wrong_input() {
    for (problem, part) in [
        ("", "Enter a linear program"),
        (" ;\n; ", "Enter a linear program"),
        ("test 123", "this is not a constraint"),
        ("x + y <= 3", "There is no objective"),
        ("max", "nothing after max or min"),
        ("max; x <= 1; y <= 2", "there is a relation"),
        ("max 3", "no variables"),
        ("max x; max y", "second objective"),
        ("max 3x x <= 2", "there is a relation"),
        ("max x y; x <= 1", "no sign between the names"),
        ("max x*y; x <= 1", "a product of variables is not linear"),
        ("max x/y; x <= 1", "division by a variable"),
        ("max x; x <= 1/0", "division by zero"),
        ("max x; x + 1", "no <=, >= or ="),
        ("max x; x", "\"x\" has no <=, >= or ="),
        ("max x; x <=", "one side is empty"),
        ("max x; (x <= 2", "not closed"),
        ("max x; x) <= 2", "no opening bracket"),
        ("max x; x = y = 2", "do not fit together"),
        ("max x; 1 <= x >= 2", "do not fit together"),
        ("max x; x != 2", "Not equal"),
        ("max x; |x| <= 2", "Absolute values"),
        ("max sin(x); x <= 2", "looks like a function"),
        ("max x; x <= 5; x integer", "integer programming"),
        ("max x; x <= 5; int x", "integer programming"),
        ("max x; x <= 10%", "0.1 for 10%"),
        ("max x; x <= inf", "infinite"),
        ("max x1 + ... + x9; x1 <= 1", "without dots"),
        ("max x; x <= 1e31", "too large or too small"),
        ("max x; x <= 123456789012345678901", "more than 20 significant digits"),
        ("max 😀; x <= 1", "is not supported"),
        ("max x; x <= \u{0}", "is not supported"),
    ] {
        fails(problem, part);
    }
}

#[test]
fn limits() {
    let sum = |n: usize| (1..=n).map(|j| format!("x{j}")).collect::<Vec<_>>().join(" + ");
    let rows = |m: usize| (1..=m).map(|i| format!("; x1 <= {i}")).collect::<String>();
    let signs = (1..=20).map(|j| format!("x{j}")).collect::<Vec<_>>().join(", ") + " >= 0";
    assert_eq!(optimal(&format!("max {}; {} <= 7{}; {signs}", sum(20), sum(20), rows(29))).0, "7");
    fails(&format!("max {}; x1 <= 1", sum(21)), "There are 21 variables. At most 20");
    fails(&format!("max x1{}", rows(31)), "There are 31 constraints. At most 30");
    let long = format!("max x; x <= 1{}", " ".repeat(MAX_CHARS - 13));
    assert_eq!(optimal(&long).0, "1");
    fails(&(long + " "), "longer than 20000 characters");
    fails(&"A".repeat(200_000), "longer than 20000 characters");
    fails(&format!("max x; {}x <= 1", "(".repeat(30)), "levels of brackets");
    // Long names and numbers must not break the table.
    let name = "é".repeat(30);
    assert!(report(&ok(&format!("max {name}; 0.12345678901234567891 {name} <= 1e29"))).contains(&name));
}

#[test]
fn page_report() {
    assert_eq!(
        report(&ok("max 3x + 5y\nlabor: x + 2y <= 14\n3x - y >= 0\nx - y <= 2")),
        "Optimal solution found.\n\nMaximum = 38\n\nx = 6\ny = 4\n\nThis is the only optimal solution.\n\n\
         Constraint           Left side  Slack        Shadow price\n\
         labor: x + 2y <= 14  14         0 (binding)  8/3\n\
         3x - y >= 0          14         14           0\n\
         x - y <= 2           2          0 (binding)  1/3\n\n\
         Your problem, as it was read\nmaximize 3x + 5y\nAssumed: x, y >= 0. Add for example \"x free\" if it can be negative."
    );
}

#[test]
fn words_after_a_limit_are_not_variables() {
    fails("max 3x+2y\n2x + y <= 100 hours\nx + y <= 80", "\"hours\" is nowhere else");
    fails("max 3x+2y; 2x + y <= 100 (labor); x + y <= 80 (material)", "labor: 2x + y <= 100");
    note("max 3x+2y; 2x + y <= 100kg; x + y <= 80", "\"kg\" in \"100kg\" was read as a variable");
    fails("max 3x+2y\n2x + y <= 100 x + y <= 80", "line break or a semicolon");
    note("max 3x+2y\n- 2x + y <= 100\n- x - y >= -80", "dashes of a list");
    is("max 3x+2y; labor: 2x + y <= 100; x + y <= 80", "180", "x=20 y=60", "1 1");
    // Real variables there are fine, and so is a real minus.
    for problem in ["max x; x <= 100*z; z <= 2", "max x; x <= 100 z; z <= 2", "max x + z; x <= 2z; z <= 5", "max y; 1 <= x <= 5; y <= 2 x", "max y; 0 <= y <= 2 x; x <= 3", "max x; -x + y <= 3; - x - y >= -9", "Max P = 5 z; w <= 3; w >= 1", "maximize\nP = 5 z\nw <= 3"] {
        let s = ok(problem);
        assert!(!s.notes.iter().any(|n| n.contains("nowhere") || n.contains("dashes")), "{problem}: {:?}", s.notes);
    }
}
