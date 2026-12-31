//! Expected values come from the GUM (JCGM 100:2008) or from the Python package
//! uncertainties 3.3.0, which was run for the same input; the source is next to each.
use super::*;

fn run(formula: &str, values: &str) -> Result<Outcome, String> {
    calculate(&Input { formula, values, ..Default::default() })
}

fn ok(formula: &str, values: &str) -> Outcome {
    run(formula, values).unwrap_or_else(|e| panic!("{formula}: {e}"))
}

fn text(formula: &str, values: &str) -> String {
    ok(formula, values).rounded.map_or("none".into(), |r| r.text)
}

fn close(a: f64, b: f64, relative: f64) {
    assert!((a - b).abs() <= relative * b.abs().max(1e-300), "{a} is not {b}");
}

// The means and standard uncertainties of GUM table H.2; I in ampere.
const H2: &str = "V = 4.9990(32)\nI = (19.6610 ± 0.0095)e-3\nphi = 1.04446 ± 0.00075";
// The same without rounding, calculated from the five sets of observations in table H.2.
const H2_FULL: &str = "V = 4.999 ± 0.0032093613071761794\nI = 0.019661 ± 0.000009471008394041188\nphi = 1.04446 ± 0.0007520638270785368";
const H2_CORRELATIONS: &str = "r(V, I) = -0.355311219817477\nr(V, phi) = 0.8576242108399619\nr(I, phi) = -0.6451112176892411";

/// GUM table H.3: R = 127.732, u = 0.071; X = 219.847, u = 0.295; Z = 254.260, u = 0.236.
#[test]
fn gum_h2_correlated() {
    for (formula, value, u) in [("R = V/I*cos(phi)", "127.732", 0.071), ("X = V/I*sin(phi)", "219.847", 0.295), ("Z = V/I", "254.260", 0.236)] {
        let r = calculate(&Input { formula, values: H2_FULL, correlations: H2_CORRELATIONS, ..Default::default() }).unwrap();
        assert_eq!(format!("{:.3}", r.value), value);
        assert!((r.uncertainty.unwrap() - u).abs() <= 0.0011, "{formula}: {}", r.uncertainty.unwrap());
        assert!(r.check.unwrap().first_order_ok);
    }
}

/// GUM table H.5, without correlations: u(R) = 0.195, u(X) = 0.201, u(Z) = 0.204.
/// The digits behind that: uncertainties 3.3.0.
#[test]
fn gum_h2_independent() {
    for (formula, value, u, published) in [
        ("V/I*cos(phi)", 127.73216992810208, 0.19411789016826494, 0.195),
        ("V/I*sin(phi)", 219.8465119126384, 0.2006656308946936, 0.201),
        ("V/I", 254.2597019480189, 0.2039214381477039, 0.204),
    ] {
        let r = ok(formula, H2);
        close(r.value, value, 1e-11);
        close(r.uncertainty.unwrap(), u, 1e-11);
        assert!((r.uncertainty.unwrap() - published).abs() < 0.0011);
        let shares: f64 = r.contributions.iter().filter_map(|c| c.share_percent).sum();
        close(shares, 100.0, 1e-5);
    }
}

/// GUM H.1, end gauge: l = 50 000 838 nm, u = 32 nm; contributions 25, 9.7, 0, 0, 2.9 and
/// 16.6 nm (table H.1). With second-order terms 34 nm (H.1.7), which the simulation shows.
#[test]
fn gum_h1_end_gauge() {
    let r = ok(
        "l = ls + d - ls*(da*t + as*dt)",
        "ls = 50000623 ± 25\nd = 215 ± 9.7\nda = 0 ± 0.58e-6\nt = -0.1 ± 0.41\nas = 11.5e-6 ± 1.2e-6\ndt = 0 ± 0.029",
    );
    assert_eq!(r.rounded.as_ref().unwrap().text, "(5.0000838 ± 0.0000032) × 10^7");
    assert_eq!(format!("{:.0}", r.uncertainty.unwrap()), "32");
    let parts: Vec<(String, String)> = r.contributions.iter().map(|c| (c.name.clone(), format!("{:.1}", c.contribution))).collect();
    let expected = [("ls", "25.0"), ("d", "9.7"), ("da", "2.9"), ("t", "0.0"), ("as", "0.0"), ("dt", "16.7")];
    assert_eq!(parts, expected.map(|(a, b)| (a.to_string(), b.to_string())));
    let c = r.check.unwrap();
    assert!((33.0..35.0).contains(&((c.high - c.low) / 2.0)), "{c:?}");
}

/// GUM 5.2.2, example: ten resistors of 1000 ohm ± 100 mohm from the same standard, in
/// series: 1 ohm with correlation 1, and 0.32 ohm if the correlation is ignored.
#[test]
fn gum_ten_resistors() {
    let names: Vec<String> = (0..10).map(|i| format!("R{i}")).collect();
    let values = names.iter().map(|n| format!("{n} = 1000 ± 0.1")).collect::<Vec<_>>().join("\n");
    let mut pairs = Vec::new();
    for i in 0..10 {
        for j in i + 1..10 {
            pairs.push(format!("r({}, {}) = 1", names[i], names[j]));
        }
    }
    let formula = names.join(" + ");
    let r = calculate(&Input { formula: &formula, values: &values, correlations: &pairs.join("; "), ..Default::default() }).unwrap();
    close(r.uncertainty.unwrap(), 1.0, 1e-9);
    assert_eq!(text(&formula, &values), "10000.00 ± 0.32");
}

/// GUM 5.1.5: V = 0.928571 ± 12 µV plus a correction 0 ± 8.7 µV gives 15 µV, 16e-6 relative.
#[test]
fn gum_voltage() {
    let r = ok("Vm + dV", "Vm = 0.928571 ± 12e-6\ndV = 0 ± 8.7e-6");
    assert_eq!(r.rounded.unwrap().text, "0.928571 ± 0.000015");
    assert_eq!(format!("{:.4}", r.relative_uncertainty_percent.unwrap()), "0.0016");
}

/// uncertainties 3.3.0, repr() of the nominal value and standard deviation.
#[test]
fn python_uncertainties() {
    let xy = "x = 3 ± 0.2\ny = 1.5 ± 0.1";
    for (formula, values, value, u) in [
        ("x*x", xy, 9.0, 1.2),
        ("x*x/(x + y) - x", xy, -1.0, 0.04969039949999533),
        ("atan2(y, x)", xy, 0.4636476090008061, 0.03771236166328254),
        ("x^y", xy, 5.196152422706632, 0.7719301907681789),
        ("4*pi^2*L/T^2", "L = 1.000(2)\nT = 2.006(4)", 9.810652192067229, 0.043769617869513736),
        ("c*(b - m)/(b - k)*t/s", "c = 4.63 ± 1%\nb = 2217 ± 0.5\nm = 1180 ± 0.5\nk = 810 ± 0.5\nt = 61 ± 10%\ns = 36.6 ± 15%", 5.687408197109689, 1.0268941893032186),
    ] {
        let r = ok(formula, values);
        close(r.value, value, 1e-11);
        close(r.uncertainty.unwrap(), u, 1e-11);
    }
}

/// Refraction, in degrees; uncertainties 3.3.0 with umath.degrees and umath.radians.
#[test]
fn degrees() {
    let r = calculate(&Input { formula: "asin(sin(a)/n)", values: "a = 30 ± 0.5°\nn = 1.33 ± 0.01", angle_unit: "degrees", ..Default::default() }).unwrap();
    close(r.value, 22.082413194472252, 1e-11);
    close(r.uncertainty.unwrap(), 0.39241622021997663, 1e-11);
    assert!(r.notes.iter().any(|n| n.contains("in degrees: sin was calculated for 30 degrees")));
    let radians = ok("sin(a)", "a = 30 ± 0.5");
    assert!(radians.notes[0].contains("30 rad. If your angles are in degrees"));
    // Exactly 0 and 1, without the rounding of pi.
    let quarter = calculate(&Input { formula: "sin(a)", values: "a = 180 ± 1", angle_unit: "degrees", ..Default::default() }).unwrap();
    assert_eq!((quarter.value, quarter.rounded.unwrap().text.as_str()), (0.0, "0.000 ± 0.017"));
    assert!(calculate(&Input { formula: "tan(a)", values: "a = 90 ± 1", angle_unit: "degrees", ..Default::default() }).is_err());
    assert!(run("sin(a)", "a = 30° ± 1°").unwrap_err().contains("Set the angle unit to degrees"));
    let plain = calculate(&Input { formula: "r*t", values: "r = 2 ± 0.1\nt = 30 ± 1", angle_unit: "degrees", ..Default::default() }).unwrap();
    assert!(plain.notes[0].contains("no effect"));
}

/// Rules per operation would give ± 0.28 for x - x with x = 5.1 ± 0.2.
#[test]
fn repeated_variables() {
    for (formula, value) in [("x - x", 0.0), ("x/x", 1.0), ("x*0.1*3 - x*0.3", 0.0), ("(x + 1)^2 - x^2 - 2*x - 1", 0.0)] {
        for x in ["x = 5.1 ± 0.2", "x = 0.3 ± 0.1", "x = -7 ± 0.1"] {
            let r = ok(formula, x);
            assert_eq!((r.value, r.uncertainty.unwrap(), r.rounded.is_none(), r.warnings.len()), (value, 0.0, true, 0), "{formula}");
            assert!(r.notes.iter().any(|n| n.contains("they cancel out")));
        }
    }
    assert_eq!(ok("x*0.1*3 - x*0.3", "x = 0 ± 0.1").warnings.len(), 0);
    // d(x³) = 3x² dx = 12 × 0.1; three independent factors would give 0.69.
    close(ok("x*x*x", "x = 2 ± 0.1").uncertainty.unwrap(), 1.2, 1e-12);
}

/// x² with x = 0 ± 0.1 is 0.01 times chi-squared with 1 degree of freedom, whose 15.87% and
/// 84.13% points are 0.0400 and 1.987 (squares of the normal points 0.2001 and 1.4096).
#[test]
fn zero_slope_is_not_zero_uncertainty() {
    let r = ok("x^2", "x = 0 ± 0.1");
    assert!(r.warnings[0].contains("which is wrong") && !r.summary.contains('±') && r.rounded.is_none() && r.uncertainty.is_none(), "{}", r.summary);
    let c = r.check.unwrap();
    assert!(!c.first_order_ok);
    assert!((c.low - 0.0004).abs() < 0.0001 && (c.high - 0.01987).abs() < 0.0006, "{c:?}");
    for (formula, values) in [("x^3", "x = 0 ± 0.1"), ("x^4", "x = 0 ± 0.1"), ("cos(x)", "x = 0 ± 0.1"), ("x*y", "x = 0 ± 0.1\ny = 0 ± 0.1"), ("(x - 5)^2", "x = 5 ± 0.1"), ("x*(1 - x)", "x = 0.5 ± 0.1")] {
        let r = ok(formula, values);
        assert!(r.warnings.len() == 1 && r.rounded.is_none(), "{formula}: {}", r.summary);
    }
    // Harmless next to a larger uncertainty.
    assert!(ok("x^2 + y", "x = 0 ± 0.1\ny = 5 ± 1").warnings.is_empty());
}

#[test]
fn curved_formulas_are_rough() {
    // 1/1.5 and 1/0.5 are the points one standard deviation away.
    let r = ok("1/x", "x = 1 ± 0.5");
    assert!(r.warnings[0].contains("only a rough") && r.summary.ends_with("(rough, see the warning)"));
    assert!(ok("1/x", "x = 1 ± 0.05").warnings.is_empty());
    // P(x < 0) = 2.3% at two standard deviations.
    assert!(ok("sqrt(x)", "x = 1 ± 0.5").warnings.iter().any(|w| w.contains("no value for 2.")));
    for formula in ["sqrt(x)", "abs(x)", "x^0.5", "cbrt(x)"] {
        assert!(run(formula, "x = 0 ± 0.1").unwrap_err().contains("slope"), "{formula}");
    }
    // Without an uncertainty, x and n are constants.
    assert_eq!(ok("sqrt(x) + y", "x = 0\ny = 2 ± 0.1").value, 2.0);
    assert_eq!(text("x^n", "x = -3 ± 0.1\nn = 2"), "9.00 ± 0.60");
}

/// Expected ranges: mean ± 1 standard deviation for the linear formula (GUM Supplement 1,
/// 9.2: a sum of normal variables is normal). For x² with x = 0 ± 0.1, 0.01 times the 15.87%
/// and 84.13% points of chi-squared with 1 degree of freedom, 0.0400 and 1.987.
#[test]
fn correlation_with_an_exact_value_changes_nothing() {
    let run = |formula: &str, values: &[&str], correlations: &str| calculate(&Input { formula, values: &values.join("\n"), correlations, ..Default::default() }).unwrap();
    let orders = [["y = 2", "x = 1 ± 0.1", "z = 3 ± 0.2"], ["x = 1 ± 0.1", "y = 2", "z = 3 ± 0.2"], ["z = 3 ± 0.2", "y = 2 ± 0", "x = 1 ± 0.1"]];
    for r in ["0.9", "-0.9", "1", "-1", "0.3"] {
        let correlations = format!("x,y={r}; r(y,z)={r}");
        for values in &orders {
            let got = run("x + y", values, &correlations);
            assert_eq!(got.summary, "Result = 3.00 ± 0.10", "{values:?} {r}");
            assert!(got.warnings.is_empty() && got.notes.iter().any(|n| n.contains("x and y has no effect")));
            let c = got.check.unwrap();
            assert!(c.first_order_ok && (c.low - 2.9).abs() < 0.004 && (c.high - 3.1).abs() < 0.004, "{values:?} {r}: {c:?}");
            // The same as without the line, also next to a real correlation:
            // u² = 0.01 + 0.04 + 2 × 0.5 × 0.02 = 0.07.
            let both = run("x + y + z", values, &format!("{correlations}; x,z=0.5"));
            let alone = run("x + y + z", values, "x,z=0.5");
            assert_eq!((&both.check, both.uncertainty, &both.warnings), (&alone.check, alone.uncertainty, &alone.warnings));
            close(both.uncertainty.unwrap(), 0.07f64.sqrt(), 1e-11);
            assert!(both.check.unwrap().first_order_ok);
        }
    }
    for values in [["y = 2", "x = 0 ± 0.1"], ["x = 0 ± 0.1", "y = 2"]] {
        let c = run("x^2 + y", &values, "r(x,y)=0.9").check.unwrap();
        assert!((c.low - 2.0004).abs() < 0.0001 && (c.high - 2.01987).abs() < 0.0006, "{values:?}: {c:?}");
    }
}

/// GUM 7.2.2: in form 2 the number in brackets counts in the last digits, 100.02147(35), and
/// in form 3 it is the uncertainty itself, 100.02147(0.00035), with the decimals of the value.
#[test]
fn brackets_with_a_decimal_point() {
    for (v, literal, last) in [
        ("0.0123(1.5)", "0.0123 ± 1.5", "0.0123 ± 0.00015"),
        ("5.10(0.2)", "5.10 ± 0.2", "5.10 ± 0.002"),
        ("5.1(0.25)", "5.1 ± 0.25", "5.1 ± 0.025"),
        ("-5,10(1,5)", "-5.10 ± 1.5", "-5.10 ± 0.015"),
        ("5.10(1.5)e-3", "(5.10 ± 1.5)e-3", "(5.10 ± 0.015)e-3"),
        ("5.10(1.5) × 10^-3", "(5.10 ± 1.5) × 10^-3", "(5.10 ± 0.015) × 10^-3"),
    ] {
        let e = run("x", &format!("x = {v}")).unwrap_err();
        assert!(e.contains(&format!("Write {literal} if")) && e.contains(&format!(", or {last} if they count in the last digit")), "{v}: {e}");
        assert!(run("x", &format!("x = {literal}")).is_ok() && run("x", &format!("x = {last}")).is_ok(), "{v}");
    }
    // Both readings are the same, or the decimals line up.
    for (v, u) in [("500(2.5)", 2.5), ("100.02147(0.00035)", 0.00035), ("5.1(0.2)", 0.2), ("5.1(0.2)e-3", 0.0002), ("5.1(2)", 0.2), ("0.0123(15)", 0.0015), ("0.0(5)", 0.5)] {
        let r = ok("x", &format!("x = {v}"));
        close(r.uncertainty.unwrap(), u, 1e-14);
        assert!(!r.notes.iter().any(|n| n.contains("brackets")), "{v}: {:?}", r.notes);
    }
    for (v, u, note) in [("1.2345(123456)", 12.3456, "± 12.3456, which is more than the value"), ("0.0123(150)", 0.015, "± 0.015,")] {
        let r = ok("x", &format!("x = {v}"));
        close(r.uncertainty.unwrap(), u, 1e-14);
        assert!(r.notes.iter().any(|n| n.contains(note)), "{v}: {:?}", r.notes);
    }
    assert!(run("x", "x = 5.1(-0.2)").unwrap_err().contains("negative uncertainty"));
    assert!(run("x", "x = 5.1(2.0e-1)").unwrap_err().contains("something in brackets"));
}

/// GUM 5.2.2: u(x, y) is the covariance, and r(x, y) = u(x, y) / (u(x) u(y)), equation (14).
#[test]
fn covariances_are_refused() {
    let run = |correlations: &str| calculate(&Input { formula: "x + y", values: "x = 1 ± 0.1\ny = 2 ± 0.1", correlations, ..Default::default() });
    for name in ["cov", "Cov", "COV", "covariance", "u", "σ", "s "] {
        let e = run(&format!("{name}(x,y)=0.005")).unwrap_err();
        assert!(e.contains("is a covariance") && e.contains("Divide the covariance by both uncertainties, and write the result as r(x, y)"), "{name}: {e}");
    }
    // 0.005 / (0.1 × 0.1) = 0.5, so u² = 0.01 + 0.01 + 2 × 0.005 = 0.03.
    for name in ["r", "R", "", "Corr", "cor", "correlation", "ρ", "rho"] {
        close(run(&format!("{name}(x, y ) = 0.5")).unwrap().uncertainty.unwrap(), 0.03f64.sqrt(), 1e-11);
    }
    assert!(run("foo(x,y)=0.5").unwrap_err().contains("\"foo\" in \"foo(x,y)=0.5\" is not known"));
    for bad in ["r(x,y=0.5", "x,y)=0.5", "r[x,y]=0.5", "x*y, y = 0.5"] {
        assert!(run(bad).unwrap_err().contains("could not be read"), "{bad}");
    }
}

/// The limits in the messages belong to the range. 1 × 10^±300 is exact by definition.
#[test]
fn limits_are_included() {
    for (formula, value, u) in [("x*1e300", 1e300, 1e299), ("x*1e-300", 1e-300, 1e-301), ("x*1E+300", 1e300, 1e299)] {
        let r = ok(formula, "x = 1 ± 0.1");
        close(r.value, value, 1e-11);
        close(r.uncertainty.unwrap(), u, 1e-11);
        assert!(r.check.unwrap().first_order_ok);
    }
    for formula in ["x*1.001e300", "x*9.99e-301", "x*1e301"] {
        assert!(run(formula, "x = 1 ± 0.1").unwrap_err().contains("outside the range from 1e-300 to 1e300"), "{formula}");
    }
    for v in ["1e100", "1e-100"] {
        assert_eq!(ok("x", &format!("x = {v}")).value, v.parse::<f64>().unwrap());
    }
    assert!(run("x", "x = 1.001e100").is_err() && run("x", "x = 9.99e-101").is_err());
}

/// 5 ± 1 is the only reading, but the visitor sees it.
#[test]
fn more_than_one_equals_sign() {
    for sign in ["==", ":=", "=:"] {
        let r = ok("x", &format!("x {sign} 5 ± 1"));
        assert_eq!((r.value, r.uncertainty.unwrap(), r.notes[0].clone()), (5.0, 1.0, format!("x: {sign} was read as =.")));
    }
    assert!(ok("x", "x = 5 ± 1").notes.is_empty() && ok("x", "x: 5 ± 1").notes.is_empty());
    // u² = 1 + 1 + 2 × 0.5 = 3.
    let r = calculate(&Input { formula: "x + y", values: "x = 5 ± 1; y = 2 ± 1", correlations: "x, y == 0.5", ..Default::default() }).unwrap();
    close(r.uncertainty.unwrap(), 3f64.sqrt(), 1e-11);
    assert_eq!(r.notes[0], "Correlation of x and y: == was read as =.");
}

/// GUM 7.2.2 forms 2 to 4 for the same mass, and others.
#[test]
fn ways_to_write_a_value() {
    for v in ["100.02147(35)", "100.02147(0.00035)", "(100.02147 ± 0.00035)", "100.02147 +/- 0.00035", "100.02147+-3.5e-4", "1.0002147(35)e2", "(1.0002147 ± 0.0000035) × 10^2", "(1.0002147 ± 0.0000035) x 10²", "1.0002147 x 10^2 ± 3.5 x 10^-4", "100.02147 \\pm 0.00035", "100,02147 ± 0,00035"] {
        let r = ok("m", &format!("m = {v}"));
        assert_eq!((r.value, r.uncertainty.unwrap()), (100.02147, 0.00035), "{v}");
        assert_eq!(r.rounded.unwrap().concise, "100.02147(35)");
    }
    for (v, value, u) in [("5.1(2)", 5.1, 0.2), ("5.10(12)", 5.1, 0.12), ("12.3(1.2)", 12.3, 1.2), ("500(20)", 500.0, 20.0), ("6.674(15)×10⁻¹¹", 6.674e-11, 1.5e-13), ("-5.1 ± 2%", -5.1, 0.102), ("−5.1 ± .2", -5.1, 0.2), ("5. ± 0.2", 5.0, 0.2)] {
        let r = ok("x", &format!("x: {v}"));
        close(r.value, value, 1e-14);
        close(r.uncertainty.unwrap(), u, 1e-14);
    }
    for list in ["x = 1 ± .1\ny = 2 ± .1", "x = 1 ± .1; y = 2 ± .1", "x = 1 ± .1, y = 2 ± .1", "\r\n x=1±.1,\r\n\r\ny: 2±.1;"] {
        assert_eq!(ok("x*y", list).value, 2.0, "{list:?}");
    }
}

/// Everything that has two readings is refused with a way to write it.
#[test]
fn two_readings_are_refused() {
    for (value, message) in [
        ("1,500 ± 20", "could be 1500 or 1.500"),
        ("1 500 ± 20", "without spaces"),
        ("1.500,5 ± 1", "without separators"),
        ("5.1 ± 0.2 x 10^-3", "does the power of ten belong to both"),
        ("5.1e-3 ± 0.2", "write (5.1 ± 0.2)e-3"),
        ("50% ± 2%", "is in percent"),
        ("0 ± 2%", "percentage of 0"),
        ("5.1 ± 0.2 ± 0.1", "more than one uncertainty"),
        ("5.1(2)(1)", "more than one uncertainty"),
        ("5.1 +0.2/-0.1", "plus and minus"),
        ("5.1 ± 0.2 (k=2)", "expanded uncertainty"),
        ("5.1 ± -0.2", "negative uncertainty"),
        ("5.1 ± 0.2 mA", "Leave out units"),
        ("20 °C ± 1 °C", "Leave out units"),
        ("5.1 ± 0.2 T", "\"T\". Leave out units"),
        ("5.0-5.2", "is not a number"),
        ("1/3", "is not a number"),
        ("", "has no value"),
        ("1e-400", "outside the range"),
    ] {
        let e = run("x", &format!("x = {value}")).unwrap_err();
        assert!(e.starts_with("Values: x: ") && e.contains(message), "{value}: {e}");
    }
    let values = "x = 5.1 ± 0.2\ny = 3 ± 0.1\nE1 = 2 ± 0.1";
    for (formula, message) in [
        ("xy", "write x*y"),
        ("x2", "write x*2"),
        ("1/2x", "two readings"),
        ("x/2(y + 1)", "two readings"),
        ("x^2y", "Write ^2*y or ^(2*y)"),
        ("x^1/2", "a root"),
        ("2(3)*x", "a product or a number with its uncertainty"),
        ("log(x)", "Write ln(x)"),
        ("sin^2(x)", "sin(x)^2"),
        ("sin⁻¹(x)", "asin(x)"),
        ("2E1*x", "2 times your variable E1"),
        ("1,500*x", "leave out thousands separators"),
        ("0,5*x", "Write decimals with a point"),
        ("atan2(1,5, x)", "takes two numbers"),
        ("X", "Capital and small letters"),
        ("x = y", "also has a line in the values"),
        ("x + 1 = y", "one name"),
        ("5.1 ± 0.2", "belong in the values"),
        ("|x|", "abs(x)"),
        ("x%", "0.05 instead of 5%"),
        ("x 2", "not clear"),
        ("foo(x)", "not a known function"),
        ("日本*x", "日本 has no value"),
        ("x/(y - 3)", "divides by zero"),
        ("tan(pi)^(-1)*x", "divides by zero"),
        ("x/sin(pi)", "divides by zero"),
        ("x*(y - 3)^-2", "divides by zero"),
        ("0^0*x", "zero to the power of zero"),
        ("(-x)^(1/3)", "cbrt"),
        ("ln(-x)", "must be above 0"),
        ("(x + 1e20) - 1e20", "too small compared"),
        ("", "missing"),
        ("(x", "closing bracket"),
        ("x)", "without an opening"),
        ("x +", "something is missing"),
    ] {
        let e = run(formula, values).unwrap_err();
        assert!(e.starts_with("Formula: ") && e.contains(message), "{formula}: {e}");
    }
}

/// One usual reading, and a note that says which.
#[test]
fn readings_with_a_note() {
    for (formula, values, value, note) in [
        ("2x", "x = 3 ± 0.1", 6.0, "Formula read as 2*x."),
        ("2π r", "r = 1 ± 0.1", 6.28318530718, "Formula read as 2*π*r."),
        ("x²y", "x = 3 ± 0.1; y = 2", 18.0, "Formula read as x^2*y."),
        ("2^x^2", "x = 2 ± 0.01", 16.0, "a^(b^c)"),
        ("e*x", "x = 1 ± 0.1", 2.71828182846, "e in the formula is 2.71828"),
        ("e*x", "x = 1 ± 0.1; e = 5", 5.0, "e is your value 5"),
        ("x", "x = 1,234.5 ± 2", 1234.5, "1,234.5 was read as 1234.5"),
        ("x", "x = 5,1 ± 0,2", 5.1, "5,1 was read as 5.1"),
        ("x", "x = 5.1 ± 2e-3", 5.1, "belongs only to the uncertainty"),
        ("x", "x = 5.1 ± 2%", 5.1, "2% of the value: ± 0.102"),
        ("(x + 1e20) - 1e20", "x = 1", 0.0, "cannot be told from 0"),
        ("x*g", "x = 2 ± 0.1; g = 9.81; z = 3", 19.62, "treated as exact: g"),
        ("x*g", "x = 2 ± 0.1; g = 9.81; z = 3", 19.62, "Not used in the formula: z"),
    ] {
        let r = ok(formula, values);
        assert_eq!(r.value, value, "{formula}");
        assert!(r.notes.iter().any(|n| n.contains(note)), "{formula}: {:?}", r.notes);
    }
    assert_eq!(ok("-x^2", "x = 3 ± 0.1").value, -9.0);
    assert_eq!(ok("2^-x", "x = 1 ± 0.1").value, 0.5);
    assert_eq!(ok("µ*2", "μ = 1 ± 0.1").value, 2.0);
    assert_eq!(ok("8 / 4 * 2 - 3 - 1 + x", "x = 0 ± 0.1").value, 0.0);
}

#[test]
fn correlations() {
    let run = |correlations: &str| calculate(&Input { formula: "x - y", values: "x = 5 ± 0.3\ny = 3 ± 0.4\nz = 1 ± 1", correlations, ..Default::default() });
    // u² = 0.09 + 0.16 - 2 r 0.12
    for (r, u) in [("r(x, y) = 0.5", 0.13f64.sqrt()), ("x, y = 1", 0.1), ("x y: -1", 0.7), ("corr(y,x)=0,5", 0.13f64.sqrt()), ("x,y=0", 0.5), ("", 0.5)] {
        close(run(r).unwrap().uncertainty.unwrap(), u, 1e-9);
    }
    let r = run("r(x,y) = 0.5, r(x,z) = 0.1").unwrap();
    let sum: f64 = r.contributions.iter().filter_map(|c| c.share_percent).sum::<f64>() + r.correlation_share_percent.unwrap();
    close(sum, 100.0, 1e-5);
    for (bad, message) in [("x, y = 1.5", "from -1 to 1"), ("x, w = 0.5", "w is not in the values"), ("x, x = 1", "twice"), ("x, y = 0.5\ny, x = 0.5", "is there twice"), ("0.5", "could not be read"), ("x, y, z = 0.5", "could not be read"), ("x, y = 50%", "is not a number"), ("x, y = 1; y, z = 1; x, z = -1", "cannot all be true"), ("x, y = 0.9; y, z = 0.9", "cannot all be true")] {
        let e = run(bad).unwrap_err();
        assert!(e.starts_with("Correlations: ") && e.contains(message), "{bad}: {e}");
    }
    // Fully correlated and equal: nothing is left.
    let r = calculate(&Input { formula: "x - y", values: "x = 5 ± 0.3\ny = 3 ± 0.3", correlations: "x, y = 1", ..Default::default() }).unwrap();
    assert_eq!((r.uncertainty.unwrap(), r.warnings.len()), (0.0, 0));
}

#[test]
fn rounding() {
    let digits = |v: &str, digits: &str| calculate(&Input { formula: "x", values: &format!("x = {v}"), digits, ..Default::default() }).unwrap().rounded.unwrap();
    for (v, one, two, concise) in [
        ("9.8765 ± 0.0123", "9.88 ± 0.01", "9.877 ± 0.012", "9.877(12)"),
        ("1.005 ± 0.25", "1.0 ± 0.3", "1.01 ± 0.25", "1.01(25)"),
        ("5 ± 0.0996", "5.0 ± 0.1", "5.00 ± 0.10", "5.00(10)"),
        ("1234 ± 120", "1200 ± 100", "1230 ± 120", "1.23(12)e3"),
        ("0 ± 0.5", "0.0 ± 0.5", "0.00 ± 0.50", "0.00(50)"),
        ("-0.004 ± 0.3", "0.0 ± 0.3", "0.00 ± 0.30", "0.00(30)"),
        // Half away from zero, as roundTiesToAway in IEEE 754-2019, 4.3.1.
        ("-2.5 ± 1", "-3 ± 1", "-2.5 ± 1.0", "-2.5(10)"),
        ("2.5 ± 1", "3 ± 1", "2.5 ± 1.0", "2.5(10)"),
        ("6.02214e23 ± 3e19", "(6.0221 ± 0.0003) × 10^23", "(6.02214 ± 0.00030) × 10^23", "6.02214(30)e23"),
        ("1.6e-19 ± 1e-21", "(1.60 ± 0.01) × 10^-19", "(1.600 ± 0.010) × 10^-19", "1.600(10)e-19"),
        ("3 ± 200", "0 ± 200", "0 ± 200", "0.0(20)e2"),
    ] {
        let r = digits(v, "2");
        assert_eq!((digits(v, "1").text.as_str(), r.text.as_str(), r.concise.as_str()), (one, two, concise), "{v}");
    }
    let r = calculate(&Input { formula: "x", values: "x = 5 ± 0.2", coverage_factor: "2", ..Default::default() }).unwrap();
    assert_eq!(r.expanded.unwrap().text, "Result = 5.00 ± 0.40");
    for (digits, k) in [("3", ""), ("", "0.5"), ("", "11"), ("", "NaN"), ("", "two")] {
        assert!(calculate(&Input { formula: "x", values: "x = 5 ± 0.2", digits, coverage_factor: k, ..Default::default() }).is_err());
    }
}

#[test]
fn limits() {
    let x = "x = 1 ± 0.1";
    let long = format!("x{}", " + x".repeat(249));
    assert!(ok(&long, x).value == 250.0 && run(&"é".repeat(MAX_FORMULA + 1), x).unwrap_err().contains("too long"));
    assert!(ok(&format!("{}x{}", "(".repeat(100), ")".repeat(100)), x).value == 1.0);
    for deep in ["(".repeat(900), "-".repeat(900), "x^".repeat(400), "sin(".repeat(200)] {
        assert!(run(&format!("{deep}x"), x).unwrap_err().contains("100 levels"));
    }
    let many = |n: usize| (0..n).map(|i| format!("v{i} = 1 ± 0.1")).collect::<Vec<_>>().join("\n");
    assert!(run("v0", &many(MAX_VARIABLES)).is_ok() && run("v0", &many(MAX_VARIABLES + 1)).unwrap_err().contains("at most 30"));
    assert!(run("x", &"é".repeat(MAX_VALUES + 1)).unwrap_err().contains("too long"));
    assert!(run("x", &format!("{} = 1", "é".repeat(41))).unwrap_err().contains("name"));
    for junk in ["±", "=", "x =é", "x=(", "x=)(", "x=(±)", "x=±e", "x = 1(é)", "x=1e", "é°", "x=5°é", "x×10^", "x=1×10^(", "π=3±1é", "\u{301}"] {
        let _ = run(junk, junk);
        let _ = run("x", junk);
        let _ = calculate(&Input { formula: "x", values: x, correlations: junk, angle_unit: "degrees", ..Default::default() });
    }
}

/// The report on the page.
#[test]
fn report() {
    let r = calculate(&Input { formula: "g = 4*pi^2*L/T^2", values: "L = 1.000(2)\nT = 2.006(4)", coverage_factor: "2", ..Default::default() }).unwrap();
    let report = r.report();
    for line in ["g = 9.811 ± 0.044\n", "Relative uncertainty:     0.446%\n", "Short notation:           9.811(44)\n", "Expanded, k = 2           g = 9.811 ± 0.088\n"] {
        assert!(report.contains(line), "{line}: {report}");
    }
    let table: Vec<&str> = report.lines().skip_while(|l| !l.starts_with("Variable")).take(3).collect();
    assert!(table[1].starts_with("L ") && table[1].ends_with("20.1%") && table[2].ends_with("79.9%"), "{table:?}");
    assert!(report.contains("Checked with a simulation of 20,000 draws") && report.contains("which agrees.") && DRAWS == 20_000);
}

/// (1e-90)^4 is 1e-360, below the smallest number of IEEE 754 double precision, 4.9e-324.
/// It is not 0.
#[test]
fn results_too_small_are_not_zero() {
    for (formula, values) in [("x^4", "x = 1e-90 ± 1e-91"), ("x*1e-300", "x = 1e-30 ± 1e-31"), ("x/1e300", "x = 1e-30 ± 1e-31"), ("x*1e-300*1e300", "x = 1e-30 ± 1e-31"), ("exp(-x)", "x = 800 ± 1")] {
        assert!(run(formula, values).unwrap_err().contains("too small. Use smaller units"), "{formula}");
    }
    assert_eq!(text("y + exp(-x)", "x = 800 ± 1; y = 2 ± 0.1"), "2.00 ± 0.10");
    assert_eq!(text("x*y", "x = 0 ± 0.1; y = 2"), "0.00 ± 0.20");
}
