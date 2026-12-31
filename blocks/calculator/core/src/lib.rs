//! gizza-ai/calculator core — pure arithmetic evaluation shared by the chat
//! skill block and the standalone web page. No wafer/wasm-bindgen deps.

mod explain;
mod number;

use meval::tokenizer::{tokenize, Token};
use num_traits::ToPrimitive;
use number::Number;

/// From 2^53 up, `f64` no longer holds every whole number.
const EXACT_LIMIT: f64 = 9_007_199_254_740_992.0;

/// The result of an expression.
pub struct Answer {
    /// The value, without binary rounding noise.
    pub value: f64,
    /// The value as text: every digit that is known to be right, and no others.
    pub text: String,
}

impl Answer {
    /// Whether `value` alone may not show the exact result, so that a caller
    /// should show `text`.
    pub fn exceeds_f64_digits(&self) -> bool {
        self.value.abs() >= EXACT_LIMIT
    }
}

/// Evaluate an arithmetic expression. Returns `Err` if meval fails to parse it,
/// or if the result is non-finite (NaN/Inf) — typically division by zero or
/// overflow.
pub fn calculate(expr: &str) -> Result<Answer, String> {
    let expr = normalize(expr);
    // meval's own result has rounding noise; it is only used for its errors.
    meval::eval_str(&expr).map_err(|e| format!("eval failed: {}", explain::error(&expr, &e)))?;
    let tokens = tokenize(&expr).map_err(|e| format!("eval failed: {e}"))?;
    let result = number::evaluate(&expr, &tokens).map_err(|e| format!("eval failed: {e}"))?;
    if let (Number::Exact(r), true) = (&result, only_whole_numbers(&expr, &tokens)) {
        if let (true, Some(n)) = (r.is_integer(), r.numer().to_i128()) {
            return Ok(Answer {
                value: n as f64,
                text: n.to_string(),
            });
        }
    }
    let value = display_value(&result) + 0.0; // turns -0 into 0
    Ok(Answer {
        value,
        text: text(value),
    })
}

/// The value of [`calculate`].
pub fn evaluate(expr: &str) -> Result<f64, String> {
    calculate(expr).map(|a| a.value)
}

/// Rewrite common ways to type an expression that meval does not read: ×, ÷ and
/// − (U+2212), and a decimal without its leading zero (.5).
fn normalize(expr: &str) -> String {
    let mut out = String::with_capacity(expr.len());
    let mut chars = expr.trim().chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '×' => out.push('*'),
            '÷' => out.push('/'),
            '−' => out.push('-'),
            '.' if chars.peek().is_some_and(char::is_ascii_digit)
                && !out.ends_with(|p: char| p.is_ascii_alphanumeric() || p == '_' || p == '.') =>
            {
                out.push_str("0.")
            }
            // Non-breaking and thin spaces come with text pasted from a page.
            c if c.is_whitespace() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// Whether an expression has no decimals and no names, only whole numbers and
/// operators.
fn only_whole_numbers(expr: &str, tokens: &[Token]) -> bool {
    !expr.contains('.')
        && tokens.iter().all(|token| match token {
            Token::Number(n) => n.fract() == 0.0,
            Token::Var(_) | Token::Func(..) => false,
            _ => true,
        })
}

/// The result with the digits that are worth showing: 15, or up to the decimal
/// point if that is more. Whole numbers are left as they are, and so are large
/// decimals that `f64` shows exactly, such as 1234567890123456.5.
fn display_value(result: &Number) -> f64 {
    let v = match result {
        Number::Exact(r) => number::to_f64(r),
        Number::Approx { value, error } => number::settle(*value, *error),
    };
    if v.fract() == 0.0 || v.abs() >= EXACT_LIMIT {
        return v;
    }
    if let Number::Exact(r) = result {
        if v.abs() >= 1e12 && number::exact_decimal(v).as_ref() == Some(r) {
            return v;
        }
        if v.abs() >= 1e15 {
            return number::to_f64(&r.round());
        }
    }
    if v.abs() >= 1e15 {
        return v.round();
    }
    format!("{v:.14e}").parse().unwrap_or(v)
}

/// Write a value out. Very small values, and whole numbers too large for `f64` to
/// hold exactly, are in scientific notation; the large ones with the 15 digits
/// that are reliable.
fn text(v: f64) -> String {
    let size = v.abs();
    if size >= EXACT_LIMIT {
        let long = format!("{v:.14e}");
        let (digits, exponent) = long.split_once('e').unwrap_or((&long, "0"));
        let digits = digits.trim_end_matches('0').trim_end_matches('.');
        format!("{digits}e+{exponent}")
    } else if size > 0.0 && size < 1e-6 {
        format!("{v:e}")
    } else {
        v.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_simple_arithmetic() {
        assert_eq!(evaluate("2+2").unwrap(), 4.0);
        assert_eq!(evaluate("2+2*3").unwrap(), 8.0);
    }

    #[test]
    fn evaluates_named_functions() {
        assert_eq!(evaluate("sqrt(16)").unwrap(), 4.0);
        let v = evaluate("3.14 * 2^2").unwrap();
        assert!((v - 12.56).abs() < 1e-9, "got {v}");
    }

    #[test]
    fn rejects_non_finite_results() {
        let err = evaluate("1/0").unwrap_err();
        assert!(err.contains("non-finite"), "got: {err}");
    }

    #[test]
    fn rejects_invalid_syntax() {
        let err = evaluate("nonsense === ===").unwrap_err();
        assert!(err.contains("eval failed"), "got: {err}");
    }

    #[test]
    fn hides_binary_rounding_noise() {
        assert_eq!(evaluate("0.1+0.2").unwrap().to_string(), "0.3");
        assert_eq!(evaluate("1.1+2.2").unwrap().to_string(), "3.3");
        assert_eq!(evaluate("0.07*100").unwrap().to_string(), "7");
        assert_eq!(evaluate("2^53-1").unwrap(), 9007199254740991.0);
        assert_eq!(evaluate("1/3").unwrap().to_string(), "0.333333333333333");
    }

    #[test]
    fn keeps_every_digit_of_large_fractions() {
        for (expr, want) in [
            ("9007199254740991/2", "4503599627370495.5"),
            ("1234567890123456.5", "1234567890123456.5"),
            ("123456789012345.67*1", "123456789012345.67"),
            ("-12345678901234.56", "-12345678901234.56"),
        ] {
            assert_eq!(evaluate(expr).unwrap().to_string(), want);
        }
    }

    fn text_of(expr: &str) -> String {
        calculate(expr).unwrap().text
    }

    // Expected values: Python integers, e.g. `10**20`.
    #[test]
    fn large_whole_numbers_are_exact() {
        for (expr, want) in [
            ("10^20", "100000000000000000000"),
            ("-10^20", "-100000000000000000000"),
            ("1e19", "10000000000000000000"),
            ("1e20+1", "100000000000000000001"),
            ("2^60", "1152921504606846976"),
            ("2^64", "18446744073709551616"),
            ("2^100", "1267650600228229401496703205376"),
            ("20000000000*500000000", "10000000000000000000"),
            ("99999999999*99999999999", "9999999999800000000001"),
            ("123456789*987654321", "121932631112635269"),
            ("9007199254740993+0", "9007199254740993"),
            ("9007199254740993 - 9007199254740992", "1"),
            ("(2^64 - 1)/5 % 1000", "323"),
            ("-7 % 3", "-1"), // sign of the dividend: Python math.fmod(-7, 3)
        ] {
            assert_eq!(text_of(expr), want, "{expr}");
        }
        assert_eq!(evaluate("10^20").unwrap(), 1e20);
    }

    // Expected values: Python `decimal` with 40 digits, rounded to 15.
    #[test]
    fn large_inexact_results_show_only_reliable_digits() {
        for (expr, want) in [
            ("1e19/3", "3.33333333333333e+18"),
            ("-1e19/3", "-3.33333333333333e+18"),
            ("123456789.5*987654321", "1.21932631606462e+17"),
            ("1e300", "1e+300"),
            ("2^200", "1.60693804425899e+60"),
        ] {
            assert_eq!(text_of(expr), want, "{expr}");
        }
        assert_eq!(text_of("2^53-1"), "9007199254740991");
        assert_eq!(text_of("2^53/2-0.5"), "4503599627370495.5");
    }

    // Expected values: Python `decimal`, e.g. Decimal("0.000001") * Decimal("0.0000001").
    #[test]
    fn small_results_are_not_shown_as_zero() {
        for (expr, want) in [
            ("0.000001*0.0000001", "1e-13"),
            ("-0.000001*0.0000001", "-1e-13"),
            ("1e-20", "1e-20"),
            ("1e-14+1e-14", "2e-14"),
            ("1/3e13", "3.33333333333333e-14"),
            ("0.0000001234567", "1.234567e-7"),
            ("0.00001/8", "0.00000125"),
        ] {
            assert_eq!(text_of(expr), want, "{expr}");
        }
    }

    #[test]
    fn rounding_noise_that_cancels_is_dropped() {
        for (expr, want) in [
            ("0.1+0.2-0.3", "0"),
            ("100.3-100.2", "0.1"),
            ("sin(pi)", "0"),
            ("cos(pi/2)", "0"),
            ("-sin(pi)", "0"),
            ("sqrt(2)^2-2", "0"),
            ("0*-1", "0"),
            ("sin(1)", "0.841470984807897"), // Python math.sin(1) = 0.8414709848078965
        ] {
            assert_eq!(text_of(expr), want, "{expr}");
        }
    }

    // These were 0, or 1e-12, because an ordinary number elsewhere in the expression
    // made them look like noise. Expected values: Python `fractions`, e.g.
    // Fraction("1.38e-23") * (273 + 27).
    #[test]
    fn small_results_next_to_ordinary_numbers_are_kept() {
        for (expr, want) in [
            ("1.38e-23*(273+27)", "4.14e-21"),
            ("1.6e-19*(2+1)", "4.8e-19"),
            ("6.626e-34*(1+1)", "1.3252e-33"),
            ("6.626e-34*3e8/(500e-9) - 3.2e-19", "7.756e-20"),
            ("6.626e-34*5e14 - 2.3*1.6e-19", "-3.67e-20"),
            ("9.11e-31*2+0", "1.822e-30"),
            ("1/3000000 - 1/3000001", "1.11111074074086e-13"),
            ("1e-10/1000+1e-13", "2e-13"),
            ("1e-10/1000+5e-13", "6e-13"),
            ("0.0000000000006*1000/1000+0", "6e-13"),
            ("1.6e-19*(7 % 4)", "4.8e-19"),
            ("0.3 - 0.3 + 1.6e-19", "1.6e-19"),
            ("0.1 + 0.2 - 0.3 + 6.626e-34", "6.626e-34"),
            ("1e-9-9.9999e-10", "1e-14"),
            ("1 % 0.1 + 1e-20", "1e-20"),
            // sin(pi/6) = cos(pi/3) = 1/2, tan(pi/4) = 1.
            ("1.6e-19*sin(pi/6)", "8e-20"),
            ("1.6e-19*cos(pi/3)*1000", "8e-17"),
            ("1.38e-23*300*tan(pi/4)", "4.14e-21"),
            ("sin(1e-15)", "1e-15"),
            ("ln(1+1e-20)", "1e-20"),
        ] {
            assert_eq!(text_of(expr), want, "{expr}");
        }
    }

    // sgn(0) = 0 by definition; numpy.sign agrees.
    #[test]
    fn sign_of_zero_is_zero() {
        for (expr, want) in [
            ("signum(0)", "0"),
            ("signum(5-5)", "0"),
            ("signum(-0.0)", "0"),
            ("signum(0.1+0.2-0.3)", "0"),
            ("signum(sin(pi))", "0"),
            ("signum(-1e-300)", "-1"),
            ("signum(7.5)", "1"),
        ] {
            assert_eq!(text_of(expr), want, "{expr}");
        }
    }

    // Expected values: Python `decimal` with 50 digits, rounded to 15, or to a whole
    // number from 10^15 up.
    #[test]
    fn large_decimals_show_no_wrong_digits() {
        for (expr, want) in [
            ("3e15/7", "428571428571429"),
            ("3e16/7", "4285714285714286"),
            ("-3e16/7", "-4285714285714286"),
            ("1e13/7", "1428571428571.43"),
            ("sqrt(2)*1e14", "141421356237310"),
            ("1e15+0.3", "1000000000000000.3"), // the exact sum
        ] {
            assert_eq!(text_of(expr), want, "{expr}");
        }
    }

    // Expected values: Python integers. 2^127 - 1 is the largest i128.
    #[test]
    fn whole_numbers_are_exact_up_to_2_to_the_127() {
        for (expr, want) in [
            ("2^127-1", "170141183460469231731687303715884105727"),
            ("2^127", "1.70141183460469e+38"),
            ("3^80", "147808829414345923316083210206383297601"),
            ("10^20/3*3", "100000000000000000000"),
            ("(-1)^100001*10^20", "-100000000000000000000"),
        ] {
            assert_eq!(text_of(expr), want, "{expr}");
        }
    }

    // Expected values: Python `decimal` with ROUND_HALF_UP, `math.floor`/`math.ceil`
    // of `Fraction`s.
    #[test]
    fn rounding_functions_see_no_binary_noise() {
        for (expr, want) in [
            ("round(1.005*100)/100", "1.01"),
            ("round(2.675*100)/100", "2.68"),
            ("floor(0.29*100)", "29"),
            ("ceil(0.07*100)", "7"),
            ("ceil(1.1*3*10)", "33"),
            ("floor(sqrt(2)^2)", "2"),
            ("round(5*sin(pi/6))", "3"),
            ("round(-2.5)", "-3"),
            ("floor(-0.5)", "-1"),
            ("ceil(0.0000000000001)", "1"),
            ("floor(2.9999999999)", "2"),
            ("sqrt(3)^2 % 3", "0"),
            ("0.3 % 0.1", "0"),
        ] {
            assert_eq!(text_of(expr), want, "{expr}");
        }
    }

    // Expected values: Python `decimal` with 130 digits and Taylor series.
    #[test]
    fn functions_are_right_to_the_last_digit() {
        for (expr, want) in [
            ("sin(147.9)", "-0.242697265020375"),
            ("sin(87.97)", "0.00540567315864155"),
            ("tan(197.9)", "-0.0203399804445794"),
            ("cos(149.13)", "-0.0955052583668108"),
            ("exp(200.3)", "9.7540443342177e+86"),
            ("asin(sin(pi/2))", "1.5707963267949"),
            ("acos(cos(1)^2+sin(1)^2)", "0"),
        ] {
            assert_eq!(text_of(expr), want, "{expr}");
        }
    }

    // Expected values: Python `decimal` with 60 digits.
    #[test]
    fn powers_are_right_to_the_last_digit() {
        for (expr, want) in [
            ("(1+0.05/12)^360", "4.46774431400613"),
            ("(1+0.04375/365)^10950", "3.71515851504854"),
            ("1.0000001^1000000", "1.10517091254979"),
            ("1.05^0.5", "1.02469507659596"),
            ("8^(1/3)", "2"),
            ("2^-3", "0.125"),
            ("-2^2", "-4"),
            ("2^3^2", "512"),
            ("0^0", "1"),
        ] {
            assert_eq!(text_of(expr), want, "{expr}");
        }
    }

    // Expected values: Python, with * / - for the typographic operators.
    #[test]
    fn accepts_common_ways_to_type_a_number_or_operator() {
        for (expr, want) in [
            (".5+.5", "1"),
            ("-.25*4", "-1"),
            ("max(.5,.75)", "0.75"),
            ("5.+1", "6"),
            ("7×6", "42"),
            ("8÷2", "4"),
            ("5−3", "2"),
            ("5×−3", "-15"),
            ("5\u{a0}+\u{a0}3", "8"),
            (" 2+2 ", "4"),
            ("10%3", "1"),
        ] {
            assert_eq!(text_of(expr), want, "{expr}");
        }
        for expr in ["1.2.3", "1..5", "pi.5", ".", "5..5"] {
            assert!(calculate(expr).is_err(), "{expr}");
        }
    }

    #[test]
    fn errors_say_what_to_type() {
        for (expr, fix) in [
            ("2(3+4)", "2*(3+4)"),
            ("(1+2)(3)", "(1+2)*(3)"),
            ("2pi", "2*pi"),
            ("(2)3", "(2)*3"),
            ("pi(2)", "pi*(2)"),
            ("7 x 6", "write *"),
            ("1,000+1", "1000, not 1,000"),
            ("sqrt(1,000)", "1000, not 1,000"),
            ("1,5+1", "1.5"),
            ("1 000+1", "without spaces"),
            ("log(100)", "ln(100)/ln(10)"),
            ("log10(100)", "ln(100)/ln(10)"),
            ("foo(1)", "The functions are sqrt, "),
            ("SQRT(4)", "write sqrt"),
            ("PI", "write pi"),
            ("sqrt 16", "sqrt(16)"),
            ("sqrt", "sqrt(16)"),
            ("x+1", "only names for numbers are pi and e"),
            ("5!", "5*4*3*2*1"),
            ("2**3", "2^3"),
            ("2+2=", "without ="),
            ("50%", "50/100"),
            ("200*10%", "divide it by 100"),
            ("(50%)", "divide it by 100"),
            ("", "enter an expression"),
            ("   ", "enter an expression"),
            ("2+", "ends with \"+\""),
            ("2+ ", "ends with \"+\""),
            ("(1+2", "1 closing parenthesis"),
            ("((1+2", "2 closing parentheses"),
            ("1+2)", "without a matching ("),
            ("sqrt()", "a number is missing before \")\""),
            ("*3", "a number is missing before \"*\""),
            ("1+é", "unexpected \"é\""),
            ("5 $", "unexpected \"$\""),
            ("√16", "sqrt(16)"),
            ("atan2(1)", "2 numbers"),
            ("max", "max(2, 3)"),
            ("sqrt(-1)", "negative number"),
            ("0/0", "0/0"),
            ("(-8)^(1/3)", "-(8^(1/3))"),
            ("1/0", "division by zero"),
            ("10^400", "larger than"),
            ("50% of 200", "50/100*200"),
            ("50% of(200)", "50/100*200"),
            ("50 percent of 200", "50/100*200"),
            ("10 mod 3", "10 % 3"),
            ("mod(10, 3)", "10 % 3"),
            ("7x6", "write * instead of x"),
            ("7 times 6", "write *"),
            ("7 div 2", "7/2"),
            ("0x10", "hexadecimal"),
            ("0xFF", "hexadecimal"),
            ("0b101", "hexadecimal, binary"),
            ("2e", "after e"),
            ("3+2e*4", "2*e"),
            ("2e+", "2*10^3 as 2e3"),
            ("2exp(1)", "2*exp(1)"),
            ("1000 2e5", "no operator between two numbers"),
            ("2 foo", "unknown name foo"),
            ("2 foo(3)", "unknown name foo"),
            ("2 log(3)", "2*log(3)"),
            ("2 sqrt(9)", "2*sqrt(9)"),
            ("5 % 0", "remainder by zero"),
            ("5.5 % (1-1) + 2", "remainder by zero"),
            ("ln(0)", "logarithm of zero"),
            ("2*ln(5-5)", "logarithm of zero"),
            ("ln(-1)", "negative number"),
            ("asin(2)", "from -1 to 1"),
            ("acosh(0)", "1 or more"),
            ("atanh(1)", "between -1 and 1"),
        ] {
            let err = calculate(expr).err().unwrap_or_else(|| panic!("{expr}"));
            assert!(err.starts_with("eval failed: "), "{expr}: {err}");
            assert!(err.contains(fix), "{expr}: {err}");
        }
    }

    /// Any short mix of symbols gives a result or an error, never a panic, and an
    /// exact result agrees with the floating-point one.
    #[test]
    fn no_input_panics() {
        const PARTS: [&str; 24] = [
            "1", "20", ".5", "1e", "1e3", "e", "pi", "sqrt(", "max(", "(", ")", ",", "+", "-", "*",
            "/", "%", "^", " ", "!", "é", "×", ".", "E+",
        ];
        for n in 0..PARTS.len().pow(4) {
            let expr: String = (0..4)
                .map(|i| PARTS[n / PARTS.len().pow(i) % PARTS.len()])
                .collect();
            // Only the exact remainder of a large number is right (1e31 % 20).
            let comparable = !expr.contains('%');
            if let (Ok(a), true) = (calculate(&expr), comparable) {
                let v = meval::eval_str(normalize(&expr)).unwrap();
                // meval reads 1e320 as infinite, so 1/1e320 is 0 there.
                let close = (a.value - v).abs() <= 1e-9 * v.abs().max(1e-300);
                assert!(close, "{expr}");
            }
        }
    }

    #[test]
    fn error_messages_stay_short() {
        for expr in ["9".repeat(9000) + "(", "x".repeat(9000), "é".repeat(9000)] {
            assert!(calculate(&expr).err().unwrap().len() < 400);
        }
    }

    #[test]
    fn nothing_is_made_of_undefined_steps() {
        for (expr, why) in [
            ("1/(1/0)", "division by zero"),
            ("(-(1/0))^0", "division by zero"),
            ("7339%2/(5/0)", "division by zero"),
            ("max(1, sqrt(-1))", "undefined"),
            ("atan(1/0)", "division by zero"),
            ("5/sin(pi)", "division by zero"),
            ("1/cos(pi/2)", "division by zero"),
            ("sin(pi)^-1", "division by zero"),
            ("sin(pi)/sin(pi)", "0/0"),
            ("tan(pi/2)", "tan has no value"),
            ("tan(-3*pi/2)", "tan has no value"),
            ("exp(50)%7", "not known"),
            ("sqrt(2)*1e20%7", "not known"),
            ("10^20.5%3", "not known"),
            ("5%0", "remainder by zero"),
        ] {
            let err = evaluate(expr).unwrap_err();
            assert!(err.contains(why), "{expr}: {err}");
        }
        for (expr, want) in [
            ("1/(1+exp(1000))", "0"),
            ("tan(pi/4)", "1"),
            ("tan(1.57)", "1255.76559150069"),
            ("exp(5)%7", "1.4131591025766"),
            ("sqrt(2)*1e10%7", "0.73095"),
            ("10^20%7", "2"),
            ("1/sin(1e-15)", "1000000000000000"),
        ] {
            assert_eq!(text_of(expr), want, "{expr}");
        }
    }
}
