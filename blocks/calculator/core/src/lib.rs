//! gizza-ai/calculator core — pure arithmetic evaluation shared by the chat
//! skill block and the standalone web page. No wafer/wasm-bindgen deps.

/// Evaluate an arithmetic expression. Returns `Err` if meval fails to parse it,
/// or if the result is non-finite (NaN/Inf) — typically division by zero or
/// overflow.
pub fn evaluate(expr: &str) -> Result<f64, String> {
    let v = meval::eval_str(expr).map_err(|e| format!("eval failed: {e}"))?;
    if !v.is_finite() {
        return Err(format!("eval failed: non-finite result ({v})"));
    }
    Ok(tidy(v))
}

/// Drop binary floating-point noise: 0.1 + 0.2 is 0.3, not 0.30000000000000004.
/// f64 carries 15 reliable decimal digits; whole numbers are left exact, and so
/// are large values, where 15 digits would cut into the exact part.
fn tidy(v: f64) -> f64 {
    if v.fract() == 0.0 || v.abs() >= 1e12 {
        return v;
    }
    format!("{v:.14e}").parse().unwrap_or(v)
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
}
