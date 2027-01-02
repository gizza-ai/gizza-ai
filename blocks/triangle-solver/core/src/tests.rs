use super::*;
use crate::solve::solve;

fn input(known: &str) -> Input<'_> {
    Input { known, right_triangle: false, angle_unit: "degrees", decimals: 4.0 }
}

fn ok(known: &str) -> Outcome {
    calculate(&input(known)).unwrap_or_else(|e| panic!("{known}: {e}"))
}

fn err(known: &str) -> String {
    match calculate(&input(known)) {
        Ok(o) => panic!("{known} gave {}", o.result()),
        Err(e) => e,
    }
}

/// a, b, c, A, B, C, area, perimeter, heights on a, b and c
fn all(t: &Triangle) -> [f64; 11] {
    let ([a, b, c], [d, e, f], [x, y, z]) = (t.sides, t.angles, t.heights());
    [a, b, c, d, e, f, t.area, t.perimeter(), x, y, z]
}

fn near(got: f64, want: f64, tolerance: f64) -> bool {
    (got - want).abs() <= tolerance * want.abs()
}

fn shown(t: &Triangle, digits: usize) -> Vec<String> {
    all(t)[..6].iter().map(|v| gizza_ai_number_text::fixed(*v, digits)).collect()
}

/// The 13-14-15 triangle has area 84 (a Heronian triangle, Wikipedia). The other values are
/// from the task: law of cosines, law of sines and Heron's formula, calculated by hand.
#[test]
fn known_triangles() {
    let t = &ok("a=13, b=14, c=15").triangles[0];
    assert!(near(t.area, 84.0, 1e-14));
    assert_eq!(shown(t, 4)[3..], ["53.1301", "59.4898", "67.3801"]);
    let o = ok("a=5, b=7, C=60°");
    assert_eq!((o.case.name(), o.style.number(o.triangles[0].sides[2]), o.style.number(o.triangles[0].area)), ("SAS", "6.245".into(), "15.1554".into()));
    let o = ok("A=30, a=6, b=10");
    let [one, two] = o.triangles.as_slice() else { panic!("two") };
    assert_eq!((&shown(one, 4)[4], &shown(one, 4)[2]), (&"56.4427".to_string(), &"11.9769".to_string()));
    assert_eq!((&shown(two, 4)[4], &shown(two, 4)[2]), (&"123.5573".to_string(), &"5.3436".to_string()));
    let o = ok("A=30, a=5, b=10");
    assert_eq!((o.triangles.len(), o.triangles[0].angles[1]), (1, 90.0));
    assert!(near(o.triangles[0].angles[2], 60.0, 1e-14));
    assert!(err("A=30, a=4, b=10").contains("a = 4 is too short"));
}

/// Worked examples with the rounded results that are printed on mathsisfun.com ("Solving SSA
/// Triangles", "Solving AAS Triangles", "Solving SAS Triangles") and calculator.net
/// ("Triangle Calculator"). M, L, N and P, Q, R there are A, B, C here.
#[test]
fn published_examples() {
    for (known, n, want) in [
        ("B=31°, b=8, c=13", 0, "15.52 - - 92.2 - 56.8"),
        ("B=31°, b=8, c=13", 1, "6.76 - - 25.8 - 123.2"),
        ("A=125°, a=12.4, b=7.6", 0, "- - 6.36 - 30.1 24.9"),
        ("A=35°, C=62°, c=7", 0, "4.55 7.87 - - 83.0 -"),
        ("C=41°, B=105°, b=12.6", 0, "7.29 - 8.56 34.0 - -"),
        ("A=49°, b=5, c=7", 0, "5.30 - - - 45.4 85.6"),
        ("a=6.9, b=2.6, C=117°", 0, "- - 8.41 47.0 16.0 -"),
        ("a=8, b=6, c=10", 0, "- - - - 36.9 90.0"),
    ] {
        let o = ok(known);
        assert_eq!(o.triangles.len(), if known.starts_with("B=31") { 2 } else { 1 }, "{known}");
        let values = all(&o.triangles[n]);
        for (i, want) in want.split(' ').enumerate().filter(|(_, w)| *w != "-") {
            assert_eq!(gizza_ai_number_text::fixed(values[i], if i < 3 { 2 } else { 1 }), want, "{known} {i}");
        }
    }
    assert!(err("A=35°, a=4, c=9").contains("too short"));
    // a = 9, b = 7, C = 30°: area 15.75; b = 2, B = 90°, C = 45°: c = √2
    assert!(near(ok("a=9, b=7, C=30°").triangles[0].area, 15.75, 1e-14));
    assert!(near(ok("b=2, B=90°, C=45°").triangles[0].sides[2], 2f64.sqrt(), 1e-14));
}

/// From a Python script with mpmath (50 digits): corners in the plane, distances, angles from
/// the scalar product and the area from the cross product, so none of the formulas used here.
#[test]
fn reference_values() {
    for (known, want) in [
        ("a=7.3, b=11.9, c=5.25", [7.3, 11.9, 5.25, 21.96217261702, 142.4349282148, 15.60289916821, 11.68264924404, 24.45, 3.200725820286, 1.963470461184, 4.45053304535]),
        ("a=100000, b=99999.99999, c=0.0001", [100000.0, 99999.99999, 0.0001, 95.73917044876, 84.26082949423, 5.70085808176e-8, 4.974937185284, 200000.00009, 9.949874370569e-5, 9.949874371564e-5, 99498.74370569]),
        ("a=5, b=7, C=60", [5.0, 7.0, 6.244997998398, 43.89788624801, 76.10211375199, 60.0, 15.15544456623, 18.2449979984, 6.062177826491, 4.330127018922, 4.853626716971]),
        ("a=123.4, b=0.56, C=157.25", [123.4, 0.56, 123.916621774, 22.64986917417, 0.1001308258286, 157.25, 13.36163714648, 247.876621774, 0.2165581385166, 47.72013266598, 0.2156552842578]),
        ("a=1000, b=1000.001, C=0.002", [1000.0, 1000.001, 0.03492092349141, 88.35804645827, 91.63995354173, 0.002, 17.45330996969, 2000.035920923, 0.03490661993938, 0.0349065850328, 999.5904016677]),
        ("a=2.5, b=2.5, C=90", [2.5, 2.5, 3.535533905933, 45.0, 45.0, 90.0, 3.125, 8.535533905933, 2.5, 2.5, 1.767766952966]),
        ("A=41.5, B=73.25, c=12", [8.755712543758, 12.65313296499, 12.0, 41.5, 73.25, 65.25, 50.30531745206, 33.40884550875, 11.49085632966, 7.951440578589, 8.384219575343]),
        ("A=0.01, B=179, c=3", [0.03030453805793, 3.030299968684, 3.0, 0.01, 179.0, 0.99, 0.0007933306726216, 6.060604506742, 0.05235721931185, 0.00052359877294, 0.000528887115081]),
        ("A=30, a=6, b=10", [6.0, 10.0, 11.9768788282, 30.0, 56.44269023808, 93.55730976192, 29.9421970705, 27.9768788282, 9.980732356833, 5.9884394141, 5.0]),
        ("A=30, a=6, b=10", [6.0, 10.0, 5.343629247489, 30.0, 123.5573097619, 26.44269023808, 13.35907311872, 21.34362924749, 4.453024372907, 2.671814623744, 5.0]),
        ("A=33.3, a=8.8, b=9.9", [8.8, 9.9, 15.19527551974, 33.3, 38.14477620546, 108.5552237945, 41.29563728124, 33.89527551974, 9.385372109372, 8.342552986108, 5.435325898182]),
        ("A=33.3, a=8.8, b=9.9", [8.8, 9.9, 1.353710235347, 33.3, 141.8552237945, 4.844776205463, 3.678928150408, 20.05371023535, 0.8361200341837, 0.7432178081633, 5.435325898182]),
        ("A=110, a=20, b=7", [20.0, 7.0, 16.49320690858, 110.0, 19.20156351857, 50.79843648143, 54.2449068878, 43.49320690858, 5.42449068878, 15.49854482509, 6.577848345501]),
        ("A=12, a=2.0792, b=10", [2.0792, 10.0, 9.800064232914, 12.0, 89.48776401419, 78.51223598581, 10.18773962394, 21.87926423291, 9.799672589398, 2.037547924788, 2.079116908178]),
        ("A=12, a=2.0792, b=10", [2.0792, 10.0, 9.762887781763, 12.0, 90.51223598581, 77.48776401419, 10.14909252985, 21.84208778176, 9.762497623943, 2.02981850597, 2.079116908178]),
    ] {
        let o = ok(known);
        let best = o.triangles.iter().map(all).find(|got| got.iter().zip(want).all(|(g, w)| near(*g, w, if known.contains("0.0001") { 1e-6 } else { 1e-10 })));
        assert!(best.is_some(), "{known}: {:?}", o.triangles);
    }
}

/// 100,000 random triangles from corners in the plane. Each set of three parts that fixes a
/// triangle must give the original back.
#[test]
fn random_triangles_come_back() {
    let workers: Vec<_> = (1..=4).map(|seed| std::thread::spawn(move || come_back(seed, 25_000))).collect();
    let pairs: usize = workers.into_iter().map(|w| w.join().unwrap()).sum();
    assert!(pairs > 50_000, "{pairs}");
}

/// Returns how often there were two solutions.
fn come_back(seed: u64, triangles: usize) -> usize {
    let mut state = seed * 0x2027_0101;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    let style = Style { decimals: 4, radians: false, unit: "" };
    let mut pairs = 0;
    for n in 0..triangles {
        let scale = 10f64.powf(random() * 8.0 - 4.0);
        let p: [(f64, f64); 3] = std::array::from_fn(|_| (random() * scale, random() * scale));
        let to = |i: usize, j: usize| (p[j].0 - p[i].0, p[j].1 - p[i].1);
        let sides: [f64; 3] = std::array::from_fn(|i| { let d = to((i + 1) % 3, (i + 2) % 3); d.0.hypot(d.1) });
        let angles: [f64; 3] = std::array::from_fn(|i| {
            let (u, v) = (to(i, (i + 1) % 3), to(i, (i + 2) % 3));
            (u.0 * v.1 - u.1 * v.0).abs().atan2(u.0 * v.0 + u.1 * v.1).to_degrees()
        });
        if angles.iter().any(|a| *a < 0.5) {
            continue;
        }
        for mask in 0u32..64 {
            let s: [Option<f64>; 3] = std::array::from_fn(|i| (mask >> i & 1 == 1).then_some(sides[i]));
            let a: [Option<f64>; 3] = std::array::from_fn(|i| (mask >> (i + 3) & 1 == 1).then_some(angles[i]));
            if mask.count_ones() != 3 || mask == 56 {
                continue;
            }
            // Two sides and the angle opposite one: near a right angle the answer is very
            // sensitive to the last digit.
            let solved = solve(s, a, style).unwrap_or_else(|e| panic!("{n} {sides:?} {angles:?} {mask}: {e}"));
            pairs += usize::from(solved.triangles.len() == 2);
            let sharp = (0..3).map(|i| (angles[i] - 90.0).abs()).fold(90.0, f64::min);
            let tolerance = if solved.case.name() == "SSA" { 1e-9 + 1e-10 / sharp.max(1e-5) } else { 1e-9 };
            let good = solved.triangles.iter().any(|t| (0..3).all(|i| near(t.sides[i], sides[i], tolerance) && near(t.angles[i], angles[i], tolerance)));
            assert!(good, "{n} {mask} {sides:?} {angles:?}: {:?}", solved.triangles);
            // Each triangle has the given parts and closes.
            for t in &solved.triangles {
                assert!((t.angles.iter().sum::<f64>() - 180.0).abs() < 1e-7 && (0..3).all(|i| s[i].is_none_or(|v| v == t.sides[i]) && a[i].is_none_or(|v| near(t.angles[i], v, 1e-9))));
            }
        }
    }
    pairs
}

/// A person could mean each of these in two ways: refused, or the result says how it was read.
#[test]
fn two_readings_are_named_or_refused() {
    for (known, given, note) in [
        ("3-4-5", "a = 3, b = 4, c = 5", "no names"),
        ("13 14 15", "a = 13, b = 14, c = 15", "no names"),
        ("3,5 4,5 5,5", "a = 3.5, b = 4.5, c = 5.5", "a = 3,5, b = 4,5"),
        ("50 60 70", "a = 50, b = 60, c = 70", "add up to 180"),
        ("a=1,500, b=1400, C=60", "a = 1500, b = 1400, C = 60°", "If you mean 1.5,"),
        ("a=1 500, b=1400, C=60", "a = 1500, b = 1400, C = 60°", "the one number 1500"),
        ("a=5, b=7, C=60,125", "a = 5, b = 7, C = 60.125°", "decimal comma"),
        ("a=5, b=7, C=1.05", "a = 5, b = 7, C = 1.05°", "For radians write C = 1.05 rad"),
        ("side A=5, b=7, angle c=60", "a = 5, b = 7, C = 60°", "\"side A\" was read as side a"),
        ("AB=5, BC=7, B=60", "c = 5, a = 7, B = 60°", "AB was read as side c"),
        ("3, 4, 5 cm", "a = 3 cm, b = 4 cm, c = 5 cm", "a and b have no unit"),
        ("right triangle 3, 5", "a = 3, b = 5, C = 90°", "read as the two legs"),
        ("a=1, b=√3/2, C=60", "a = 1, b = √3/2 = 0.86602540378, C = 60°", ""),
    ] {
        let o = ok(known);
        assert_eq!(o.given, given, "{known}");
        assert!(note.is_empty() || o.notes.iter().any(|n| n.contains(note)), "{known}: {:?}", o.notes);
    }
    for (known, message) in [
        ("5, 7, 60°", "does not say which one"),
        ("30-60-90", "three angles do not fix the size"),
        ("A=60, B=70, C=50", "do not fix the size"),
        ("A=5, B=7, C=60", "Sides are small letters"),
        ("a=5, b=7, c=60", "such as C=60°"),
        ("a=60°, b=5, c=6", "A = 60°"),
        ("A=5 cm, b=7, C=60", "a = 5 cm"),
        ("a=5', b=7, C=60", "feet and inches or minutes"),
        ("a=5 1/2, b=7, C=60", "5.5 for 5 1/2"),
        ("a=5, b=7, C=pi/3°", "both pi and a degree sign"),
        ("a=5, b=7, C=1/2 pi", "two things"),
        ("a=5 MM, b=7, C=60", "not a unit"),
        ("a=5 ft, b=30 in, C=60", "different units"),
        ("a=b=5, C=60", "its own value"),
        ("a=5, 7, C=60", "not one value"),
        ("a=5, a=5, C=60", "given twice"),
        ("1,500,1,600,1,700", "could not be read"),
    ] {
        assert!(err(known).contains(message), "{known}: {}", err(known));
    }
}

#[test]
fn accepted_forms() {
    for known in [
        "a 5 b 7 C 60°", "a5 b7 C60", "a:5;b:7;C:60", "a=5\r\nb=7\r\nC=60", "a is 5, b is 7 and C is 60.", "a＝5，b＝7，C＝60°", "BC=5, CA=7, ∠C=60",
        "a=5,b=7,γ=60", "a=5, b=7, gamma = 60 deg", "a=5, b=7, angle ACB = 60 Degrees", "Triangle ABC: a=5, b=7, C=60", "triangle a=5 b=7 C=60", "triangle with side a=5, side b=7, angle C=60", "(a=5, b=7, C=60)", "a,b,C\n5,7,60", "| a | b | C |\n|---|---|---|\n| 5 | 7 | 60 |",
        "a\t5\nb\t7\nC\t60", "a=5, b=7, C=pi/3", "a=5, b=7, C = 2 * π / 6", "a=5, b=7, C=60, c=?", "{\"a\": 5, \"b\": 7, \"C\": 60}", "a=10/2, b=sqrt(49), C=60", "a=\u{2009}5, b=7, C=60",
    ] {
        let t = &ok(known).triangles[0];
        assert!(near(t.area, 15.155_444_566_23, 1e-12), "{known}: {t:?}");
    }
    // pi/2 is exactly the right angle; √3 is no rounding problem for the height.
    assert_eq!(ok("a=3, b=4, C=pi/2").triangles[0].angles[2], 90.0);
    assert_eq!(ok("a=√3, b=2, A=60").triangles.len(), 1);
    assert!(near(ok("a=5, b=7, C=60°30'18\"").triangles[0].angles[2], 60.505, 1e-15));
}

#[test]
fn right_triangles() {
    let right = |known| calculate(&Input { right_triangle: true, ..input(known) });
    for known in ["a=3, b=4", "3 4", "a=3, c=5", "b=4, c=5", "legs 3 and 4", "a=3, b=4, C=90"] {
        let o = right(known).unwrap();
        assert_eq!((o.triangles.len(), o.kind(&o.triangles[0])), (1, "scalene, right".into()), "{known}");
        assert!(near(o.triangles[0].area, 6.0, 1e-14) && near(o.triangles[0].sides[2], 5.0, 1e-14), "{known}");
    }
    assert_eq!(right("B=90, a=3, b=5").unwrap().triangles[0].angles[1], 90.0);
    assert_eq!(right("A=30, B=60, c=10").unwrap().notes.len(), 2);
    for (known, message) in [("a=3, C=30", "Call that angle A or B"), ("3 4 5", "this has 3"), ("a=3,b=4,c=5", "4 known parts"), ("a=5, c=5", "not longer"), ("A=30", "Add a side"), ("A=100, c=5", "leaves nothing")] {
        let e = right(known).map(|o| o.result()).unwrap_err();
        assert!(e.contains(message), "{known}: {e}");
    }
}

#[test]
fn refused() {
    let long = format!("a=5, b=7, C=60{}", " ".repeat(MAX_CHARS));
    for (known, message) in [
        ("", "Enter three parts"), ("a=-5, b=7, C=60", "a is -5"), ("a=0, b=7, C=60", "a is 0"), ("a=5, b=7, C=0", "C is 0°"), ("a=5, b=7, C=180", "less than 180°"), ("a=5, b=7, C=59°60'", "from 0 up to 60"),
        ("a=1, b=2, c=3", "a + b = 1 + 2 = 3 is not more than c = 3"), ("a=0.1, b=0.2, c=0.3", "do not close"), ("a=9, b=2, c=3", "b + c = 2 + 3 = 5 is not more than a = 9"),
        ("A=100, B=80, c=5", "A + B = 100° + 80° = 180°"), ("A=150, a=5, b=10", "a = 5 is not longer than b = 10"), ("A=90, a=5, b=5", "not longer"),
        ("a=4, b=5, A=53.2", "it may be a right triangle"), ("a=5, b=7", "add C=90°"), ("a=5, C=60", "Add one more"), ("right triangle, hypotenuse 5, leg 3", "a=3, c=5 for a leg and the hypotenuse"), ("a=1e13, b=1e13, C=5", "larger or smaller unit"), ("a=5, b=7, C=0.00001", "from 0.0001°"),
        ("三角形 a=5, b=7, C=60", "三角形"), ("a=5, b=7, area=15", "not one value"), ("a=about 5, b=7, C=60", "about 5"), ("A=30, B=60, C=80, c=10", "add up to 170°"), (&long, "longer than 500"),
    ] {
        assert!(err(known).contains(message), "{known}: {}", err(known));
    }
}

/// The advice in the two messages about a right triangle works.
#[test]
fn nearly_a_right_triangle() {
    let o = ok("a=4, b=5, A=53.13");
    assert_eq!((o.triangles.len(), o.notes.len()), (2, 1));
    assert!(near(ok("B=90, b=5, A=53.2").triangles[0].sides[0], 4.003_657, 1e-6));
}

#[test]
fn names_of_the_types() {
    for (known, kind) in [
        ("5 5 5", "equilateral, acute"), ("5 5 7", "isosceles, acute"), ("5 5 8", "isosceles, obtuse"), ("3 4 5", "scalene, right"), ("3 4 6", "scalene, obtuse"),
        ("a=1, b=1, C=90", "isosceles, right"), ("a=3, b=4, c=5.0000001", "scalene, nearly right"), ("5 5.00000001 6", "nearly isosceles, acute"),
    ] {
        let o = ok(known);
        assert_eq!(o.kind(&o.triangles[0]), kind, "{known}");
    }
}

#[test]
fn numbers_shown() {
    let at = |v, d| show::number(v, d);
    assert_eq!([at(0.1 + 0.2, 10), at(1234.56789, 2), at(0.000123456, 4), at(2.5, 0), at(1e24, 4), at(6.599799712e13, 4), at(1.23456e-9, 2), at(0.0, 4)], ["0.3", "1234.57", "0.00012346", "3", "1e24", "6.599799712e13", "1.23e-9", "0"]);
    let style = Style { decimals: 0, radians: false, unit: "" };
    assert_eq!([style.degrees(179.6), style.degrees(59.6)], ["179.6", "60"]);
}

/// Whatever is entered, it ends in a result or a message.
#[test]
fn odd_text_does_not_panic() {
    let bits = ["a", "B", "C", "=", ":", ",", " ", "5", "60", "°", "'", "\"", "pi", "π", "√", "sqrt", "(", ")", "/", "-", ".", "\n", "|", "é", "三", "∠", "angle", "side", "right triangle", "?", "AB", "cm", "1e9", ";", "İ", "ß"];
    let mut state = 7u64;
    for _ in 0..20_000 {
        let mut text = String::new();
        for _ in 0..10 {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            text += bits[(state >> 33) as usize % bits.len()];
        }
        if let Ok(o) = calculate(&input(&text)) {
            assert!(!o.report().contains("NaN"), "{text}");
        }
    }
}

#[test]
fn a_nearly_flat_triangle_is_not_called_open() {
    assert!(err("a=100000, b=100000.0000001, c=200000").contains("so flat that"));
    assert!(err("a=1, b=2, c=3").contains("do not close"));
    assert!(err("a=1, b=2, c=4").contains("do not close"));
}
