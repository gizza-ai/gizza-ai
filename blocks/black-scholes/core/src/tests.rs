use super::*;

const NONE: Input<'static> = Input { spot: "", strike: "", time: "", time_unit: "", day_count: "", rate: "", dividend_yield: "", volatility: "", market_price: "", option_type: "" };
/// Hull's standard example.
const HULL: Input<'static> = Input { spot: "42", strike: "40", time: "0.5 years", rate: "10", volatility: "20", ..NONE };

fn run(input: Input) -> Result<Quote, String> {
    calculate(&input, &PARAMETERS)
}

fn error(input: Input) -> String {
    run(input).unwrap_err()
}

/// Strike, asset, yield, rate, years, volatility, in percent.
fn typed(k: f64, s: f64, q: f64, r: f64, t: f64, v: f64) -> Quote {
    let text = |v: f64| format!("{v}%");
    run(Input { spot: &s.to_string(), strike: &k.to_string(), time: &format!("{t} years"), rate: &text(r), dividend_yield: &text(q), volatility: &text(v), ..NONE }).unwrap()
}

fn near(got: f64, want: f64, tolerance: f64) {
    assert!((got - want).abs() <= tolerance, "{got} instead of {want}");
}

/// Hull, Options, Futures and Other Derivatives, chapter "The Black-Scholes-Merton model":
/// call 4.76, put 0.81, d1 0.7693, d2 0.6278.
#[test]
fn hull_price() {
    let q = run(HULL).unwrap();
    near(q.call.price, 4.76, 0.005);
    near(q.put.price, 0.81, 0.005);
    near(q.d1.unwrap(), 0.7693, 0.00005);
    near(q.d2.unwrap(), 0.6278, 0.00005);
}

/// Hull, chapter "The Greek letters": S 49, K 50, 5%, 20%, 20 weeks (0.3846 years). Call 2.40,
/// delta 0.522, gamma 0.066, vega 12.1, rho 8.91, theta -4.31 a year, -0.0118 per calendar day
/// and -0.0171 per trading day. Put: delta -0.478, theta -1.85, rho -9.96.
#[test]
fn hull_greeks() {
    let input = Input { spot: "49", strike: "50", time: "0.3846 years", rate: "5", volatility: "20", ..NONE };
    let q = run(input).unwrap();
    let (c, p) = (q.call, q.put);
    near(c.price, 2.40, 0.005);
    near(c.delta.unwrap(), 0.522, 0.0005);
    near(c.gamma.unwrap(), 0.066, 0.0005);
    near(c.vega_per_point.unwrap(), 0.121, 0.0005);
    near(c.rho_per_point.unwrap(), 0.0891, 0.00005);
    near(c.theta_per_year.unwrap(), -4.31, 0.005);
    near(c.theta_per_day.unwrap(), -0.0118, 0.00005);
    near(p.delta.unwrap(), -0.478, 0.0005);
    near(p.theta_per_year.unwrap(), -1.85, 0.005);
    near(p.rho_per_point.unwrap(), -0.0996, 0.00005);
    let trading = run(Input { day_count: "trading_252", ..input }).unwrap();
    near(trading.call.theta_per_day.unwrap(), -0.0171, 0.00005);
    assert_eq!(trading.inputs.time_years, 0.3846);
}

/// Hull, index option: 930, strike 900, 8%, yield 3%, 20%, two months: call 51.83.
/// Dividends of 0.50 in 2 and 5 months, 40, 40, 9%, 30%, six months: 39.0259 gives 3.67.
#[test]
fn hull_dividends() {
    let q = run(Input { spot: "930", strike: "900", time: "2 months", rate: "8", dividend_yield: "3", volatility: "20", ..NONE }).unwrap();
    near(q.call.price, 51.83, 0.005);
    let q = run(Input { spot: "39.0259", strike: "40", time: "6 months", rate: "9", volatility: "30", ..NONE }).unwrap();
    near(q.call.price, 3.67, 0.005);
}

/// Hull: 21, 20, 10%, 0.25 years, call at 1.875: 23.5% a year. Currency option: 1.6, 1.6, 8%,
/// foreign rate 11%, 4 months, call at 0.043: 14.1%.
#[test]
fn hull_implied_volatility() {
    let input = Input { spot: "21", strike: "20", time: "0.25 years", rate: "10", market_price: "1.875", option_type: "call", ..NONE };
    let q = run(input).unwrap();
    near(q.volatility_percent, 23.5, 0.05);
    assert_eq!((q.volatility_from, q.call.price), ("market_price", 1.875));
    let q = run(Input { spot: "1.6", strike: "1.6", time: "4 months", rate: "8", dividend_yield: "11", market_price: "0.043", ..input }).unwrap();
    near(q.volatility_percent, 14.1, 0.05);
}

/// Haug, Option Pricing Formulas (1998), pages 2-8, 24 and 27, as listed in QuantLib's
/// test-suite/europeanoption.cpp. Call, strike, asset, yield, rate, years, volatility, price.
#[test]
fn haug_prices() {
    for (call, k, s, q, r, t, v, price) in [
        (true, 65.0, 60.0, 0.0, 8.0, 0.25, 30.0, 2.1334),
        (false, 95.0, 100.0, 5.0, 10.0, 0.5, 20.0, 2.4648),
        (false, 19.0, 19.0, 10.0, 10.0, 0.75, 28.0, 1.7011),
        (true, 1.6, 1.56, 8.0, 6.0, 0.5, 12.0, 0.0291),
        (false, 70.0, 75.0, 5.0, 10.0, 0.5, 35.0, 4.0870),
        (true, 100.0, 90.0, 10.0, 10.0, 0.1, 15.0, 0.0205),
        (true, 100.0, 110.0, 10.0, 10.0, 0.5, 35.0, 15.3086),
        (false, 100.0, 110.0, 10.0, 10.0, 0.1, 15.0, 0.0408),
        (false, 100.0, 90.0, 10.0, 10.0, 0.5, 25.0, 12.2149),
        (true, 40.0, 42.0, 8.0, 4.0, 0.75, 35.0, 5.0975),
    ] {
        let quote = typed(k, s, q, r, t, v);
        near(if call { quote.call } else { quote.put }.price, price, 1e-4);
    }
}

/// Haug, pages 11-16, as listed in the same file.
#[test]
fn haug_greeks() {
    let q = typed(100.0, 105.0, 10.0, 10.0, 0.5, 36.0);
    near(q.call.delta.unwrap(), 0.5946, 5e-5);
    near(q.put.delta.unwrap(), -0.3566, 5e-5);
    let c = typed(60.0, 55.0, 0.0, 10.0, 0.75, 30.0).call;
    near(c.gamma.unwrap(), 0.0278, 5e-5);
    near(c.vega_per_point.unwrap(), 0.189358, 5e-7);
    let p = run(Input { spot: "430", strike: "405", time: "1 month", rate: "7", dividend_yield: "5", volatility: "20", ..NONE }).unwrap().put;
    near(p.theta_per_year.unwrap(), -31.1924, 5e-5);
    near(p.theta_per_day.unwrap(), -0.0855, 5e-5);
    near(typed(75.0, 72.0, 0.0, 9.0, 1.0, 19.0).call.rho_per_point.unwrap(), 0.387325, 5e-7);
    near(typed(490.0, 500.0, 5.0, 8.0, 0.25, 15.0).put.dividend_rho_per_point.unwrap(), 0.422254, 5e-7);
}

/// QuantLib 1.44.1, BlackCalculator: price, delta, gamma, vega, theta, rho, dividend rho.
#[test]
fn quantlib() {
    let input = |call: bool, spot, strike, time, rate, dividend_yield, volatility| Input { spot, strike, time, rate, dividend_yield, volatility, option_type: if call { "call" } else { "put" }, ..NONE };
    for (i, want) in [
        (input(false, "100", "110", "45 days", "4.25", "1.3", "27.5"), [10.50967999, -0.8149310675, 0.02748485486, 9.318495311, -7.542002694, -11.34280932, 10.04709535]),
        (input(true, "1.085", "1.1", "90 days", "4.5", "2.5", "8"), [0.01281816186, 0.417522493, 9.013855385, 0.2093195028, -0.04243969571, 0.1085409229, -0.1117015656]),
        (Input { day_count: "trading_252", ..input(false, "100", "80", "100 days", "-0.5%", "2", "65") }, [6.916440956, -0.2322312547, 0.007429574851, 19.16358592, -16.31013721, -11.96014541, 9.215525979]),
    ] {
        let q = run(i).unwrap();
        let s = if i.option_type == "call" { q.call } else { q.put };
        let got = [s.price, s.delta.unwrap(), s.gamma.unwrap(), s.vega_per_point.unwrap() * 100.0, s.theta_per_year.unwrap(), s.rho_per_point.unwrap() * 100.0, s.dividend_rho_per_point.unwrap() * 100.0];
        for (g, w) in got.iter().zip(want) {
            near(*g, w, 2e-9 * w.abs());
        }
    }
}

/// mpmath 1.4.1 with 40 digits: far in and out of the money, tiny and huge numbers.
#[test]
fn extreme_prices() {
    for (call, spot, strike, time, rate, dividend, volatility, price) in [
        (true, "100", "250", "0.1 years", "5", "0", "20", 1.561915185157922e-47),
        (false, "100", "20", "0.5 years", "5", "0", "25", 9.605370858779512e-21),
        (true, "100", "100", "1 day", "5", "0", "15", 0.3200981592507872),
        (true, "1", "1", "100 years", "3", "1", "1000", 0.3678794411714423),
        (true, "0.00001234", "0.00001", "0.25 years", "5", "0", "90", 3.441822732420895e-6),
        (true, "1000000", "1", "1 year", "2", "5", "80", 951228.4443020407),
    ] {
        let q = run(Input { spot, strike, time, rate, dividend_yield: dividend, volatility, ..NONE }).unwrap();
        near(if call { q.call } else { q.put }.price, price, 1e-9 * price);
    }
}

/// mpmath 1.4.1, root of the 40-digit price. Newton's method from the usual start fails on some.
#[test]
fn implied_far_from_the_money() {
    for (option_type, spot, strike, time, rate, dividend_yield, market_price, percent) in [
        ("put", "100", "40", "0.25 years", "5", "0", "0.01", 63.617580946434),
        ("call", "100", "250", "0.5 years", "5", "0", "0.02", 42.494884055037),
        ("call", "100", "20", "0.5 years", "5", "0", "80.5", 74.724074868924),
        ("put", "100", "105", "0.5 years", "3", "1", "9.4", 25.411991444056),
    ] {
        let q = run(Input { spot, strike, time, rate, dividend_yield, market_price, option_type, ..NONE }).unwrap();
        near(q.volatility_percent, percent, 1e-8);
        near(if option_type == "call" { q.call } else { q.put }.price, market_price.parse().unwrap(), 1e-9);
    }
}

/// c + K e^(-rT) = p + S e^(-qT), and the same for delta, theta and rho.
#[test]
fn put_call_parity() {
    for (k, s, q, r, t, v) in [(100.0, 90.0, 1.0, 5.0, 0.5, 25.0), (50.0, 400.0, 3.0, -2.0, 7.0, 60.0), (100.0, 100.0, 0.0, 0.0, 0.01, 5.0), (100.0, 90.0, 1.0, 5.0, 0.5, 0.0)] {
        let quote = typed(k, s, q, r, t, v);
        let (c, p) = (quote.call, quote.put);
        let (asset, strike) = (s * f64::exp(-q / 100.0 * t), k * f64::exp(-r / 100.0 * t));
        near(c.price - p.price, asset - strike, 1e-7);
        near(c.delta.unwrap() - p.delta.unwrap(), asset / s, 1e-9);
        near(c.theta_per_year.unwrap() - p.theta_per_year.unwrap(), (q * asset - r * strike) / 100.0, 1e-7);
        near(c.rho_per_point.unwrap() - p.rho_per_point.unwrap(), t * strike / 100.0, 1e-7);
        near(c.dividend_rho_per_point.unwrap() - p.dividend_rho_per_point.unwrap(), -t * asset / 100.0, 1e-7);
    }
}

#[test]
fn expiry_and_zero_volatility() {
    let q = run(Input { time: "0", ..HULL }).unwrap();
    let (c, p) = (q.call.clone(), q.put.clone());
    assert_eq!((c.price, c.delta, c.gamma, c.theta_per_day), (2.0, Some(1.0), Some(0.0), None));
    assert_eq!((p.price, p.delta, p.probability_in_the_money_percent, q.d1), (0.0, Some(0.0), Some(0.0), None));
    assert!(q.notes[0].contains("expires now"), "{:?}", q.notes);
    // Hull: the lower bound for S 51, K 50, 12%, half a year is 51 - 50 e^(-0.06) = 3.91.
    let q = run(Input { spot: "51", strike: "50", rate: "12", volatility: "0", ..HULL }).unwrap();
    let c = q.call;
    near(c.price, 3.91, 0.005);
    // The certain gain grows with the interest on the strike: -r K e^(-rT) = -6 × 0.941765.
    near(c.theta_per_year.unwrap(), -5.650587, 1e-6);
    assert!(q.notes[0].contains("certain payoff"));
    // Exactly at the money there is a kink.
    for i in [Input { spot: "40", time: "0 days", ..HULL }, Input { spot: "40", rate: "0", volatility: "0%", ..HULL }] {
        let q = run(i).unwrap();
        let c = q.call.clone();
        assert_eq!((c.price, c.delta, c.vega_per_point), (0.0, None, None));
        assert!(q.notes[0].contains("kink"));
        assert!(q.report().contains("none"));
    }
}

/// The limits follow from arbitrage. Hull: a call with S 20, K 18, 10%, one year costs at least
/// 20 - 18 e^(-0.1) = 3.71; a put with S 37, K 40, 5%, half a year at least 2.01.
#[test]
fn no_implied_volatility() {
    let hull = Input { spot: "20", strike: "18", time: "1 year", rate: "10", market_price: "3.00", option_type: "call", ..NONE };
    let e = error(hull);
    assert!(e.contains("too low") && e.contains("more than 3.7129 and less than 20.0000") && e.contains("American"), "{e}");
    let put = Input { spot: "37", strike: "40", time: "0.5 years", rate: "5", market_price: "2", option_type: "put", ..NONE };
    let e = error(put);
    assert!(e.contains("more than 2.0124 and less than 39.0124"), "{e}");
    let e = error(Input { market_price: "20", ..hull });
    assert!(e.contains("too high"), "{e}");
    let e = error(Input { market_price: "450", ..hull });
    assert!(e.contains("contract for 100 shares") && e.contains("per share, 4.5."), "{e}");
    let e = error(Input { rate: "0", market_price: "2", ..hull });
    assert!(e.contains("at the lower limit"), "{e}");
    // The limit is 3.71292648; rounded to 6 decimals it is just below itself.
    let e = error(Input { market_price: "3.712926", ..hull });
    assert!(e.contains("at the lower limit") && e.contains("more than 3.7129"), "{e}");
    let e = error(Input { time: "0", ..hull });
    assert!(e.contains("no implied volatility"), "{e}");
    let e = error(Input { spot: "100", strike: "100", time: "1 day", market_price: "60", ..hull });
    assert!(e.contains("above 1000%"), "{e}");
    assert!(error(Input { market_price: "0", ..hull }).contains("must be above 0"));
    // A price just above the limit fits many volatilities.
    let q = run(Input { market_price: "3.72", ..hull }).unwrap();
    assert!(q.notes[0].contains("uncertain") && q.notes[0].contains("rounded to 2 decimals"), "{:?}", q.notes);
}

#[test]
fn both_volatility_and_market_price() {
    let q = run(Input { market_price: "5", option_type: "call", ..HULL }).unwrap();
    assert_eq!((q.volatility_percent, q.volatility_from), (20.0, "volatility"));
    near(q.call.price, 4.7594, 1e-4);
    // QuantLib: vega 8.81 per 1.00, so 0.24 more is about 2.7 points.
    near(q.implied_volatility.as_ref().unwrap().volatility_percent, 22.7, 0.1);
    assert!(q.summary.starts_with("Implied volatility of the call at a market price of 5: 22."), "{}", q.summary);
    assert!(q.summary.contains("European call at 20% volatility: 4.7594. "), "{}", q.summary);
}

/// Text that a person could mean in two ways: refused, with both readings or the way out.
#[test]
fn ambiguous_input_is_refused() {
    for (input, message) in [
        (Input { volatility: "0.2", ..HULL }, "could be 0.2% or 20%. Write 0.2% or 20%"),
        (Input { volatility: "1.5", ..HULL }, "could be 1.5% or 150%"),
        (Input { rate: "0.05", ..HULL }, "could be 0.05% or 5%"),
        (Input { dividend_yield: ",02", ..HULL }, "could be 0.02% or 2%"),
        (Input { rate: "-.5", ..HULL }, "could be -0.5% or -50%"),
        (Input { time: "30", ..HULL }, "in days or in years"),
        (Input { time: "0.5", time_unit: "days", ..HULL }, "less than one day"),
        (Input { time: "6m", ..HULL }, "months or minutes"),
        (Input { time: "1,000 days", ..HULL }, "not clear"),
        (Input { time: "30/365", ..HULL }, "date or a calculation"),
        (Input { time: "2027-03-19", ..HULL }, "date or a calculation"),
        (Input { time: "2027", time_unit: "years", ..HULL }, "not a calendar year"),
        (Input { time: "30 trading days", ..HULL }, "with day_count"),
        (Input { spot: "1,500", strike: "99,50", ..HULL }, "could be 1500 or 1.500"),
        (Input { spot: "1.500", strike: "99,50", ..HULL }, "could be 1500 or 1.5,"),
        (Input { spot: "1 500", ..HULL }, "Leave out spaces"),
        (Input { spot: "1,50,00", ..HULL }, "not clear"),
        (Input { spot: "$42", strike: "€40", ..HULL }, "spot is in USD, but strike is in EUR"),
        (Input { market_price: "5", ..HULL }, "of a call or of a put"),
        (Input { volatility: "1,250", ..HULL }, "not clear"),
    ] {
        let e = error(input);
        assert!(e.contains(message), "{message}: {e}");
    }
}

#[test]
fn chosen_reading_is_noted() {
    for (input, value, note) in [
        (Input { spot: "1,500", ..HULL }, 1500.0, "1,500 was read as 1500"),
        (Input { spot: "1.500", ..HULL }, 1.5, "not as 1500"),
        (Input { spot: "42,5", ..HULL }, 42.5, "42,5 was read as 42.5"),
        (Input { spot: "0,875", ..HULL }, 0.875, "0,875 was read as 0.875"),
        (Input { spot: "1.234,50", ..HULL }, 1234.5, "read as 1234.5"),
    ] {
        let q = run(input).unwrap();
        assert_eq!(q.inputs.spot, value);
        assert!(q.notes[0].contains(note), "{:?}", q.notes);
    }
    for (spot, value) in [("$1,234.50", 1234.5), ("1,234,567", 1234567.0), ("12,34,567", 1234567.0), ("EUR 42", 42.0), ("42 €", 42.0), ("0.875", 0.875), (".5", 0.5), ("1.8750", 1.875)] {
        let q = run(Input { spot, ..HULL }).unwrap();
        assert_eq!((q.inputs.spot, q.notes.iter().any(|n| n.contains(" read "))), (value, false), "{spot}");
    }
    let q = run(Input { time: "6 months", time_unit: "days", ..HULL }).unwrap();
    assert_eq!(q.inputs.time_years, 0.5);
    assert!(q.notes[0].contains("not time_unit"), "{:?}", q.notes);
    assert!(run(Input { rate: "4,25", ..HULL }).unwrap().notes[0].contains("read as 4.25%"));
}

#[test]
fn invalid_input() {
    let long = "9".repeat(200_000);
    let accents = "é😀\u{301}\u{202e}ßİ".repeat(30);
    for bad in ["é😀", "\u{202e}42", "４２", "5 1/4", "5k", "42%", "1e3", "NaN", "inf", "-42", "(42)", "0", "0.0", ".", ",", "..5", "1.2.3", "42 PUT", "1'500", "$42$", "1234567890123", "0.0000000000001", &long, &accents] {
        for input in [Input { spot: bad, ..HULL }, Input { strike: bad, ..HULL }, Input { market_price: bad, option_type: "call", ..HULL }] {
            assert!(error(input).len() < 400, "{}", bad.chars().take(20).collect::<String>());
        }
    }
    for bad in ["é😀", "-1 day", "101 years", "1.2.3 days", ".", "soon", "3 months 10 days", "0.0000001 days", "6 hours", &long, &accents] {
        assert!(error(Input { time: bad, ..HULL }).len() < 400, "{bad}");
    }
    for bad in ["é😀%", "-1", "1001", "20 per day", "1e2", "%", "2 0", &long, &accents] {
        assert!(error(Input { volatility: bad, ..HULL }).len() < 400, "{bad}");
    }
    assert!(error(Input { rate: "500", ..HULL }).contains("basis points"));
    assert!(error(Input { rate: "-21", ..HULL }).contains("from -20% to 200%"));
    assert_eq!(error(NONE), "Missing: spot; strike; time; rate (0 to ignore interest); volatility for a price, or market_price for the implied volatility.");
    for input in [Input { option_type: "straddle", ..HULL }, Input { day_count: "360", ..HULL }, Input { time_unit: "é", ..HULL }] {
        assert!(error(input).contains("must be"));
    }
}

/// Nothing overflows or becomes NaN at the edges of the accepted input.
#[test]
fn limits() {
    for (spot, strike) in [("999999999999", "0.000000000001"), ("0.000000000001", "999999999999"), ("1", "1")] {
        for time in ["100 years", "0.0001 days"] {
            for rate in ["-20", "200"] {
                for dividend_yield in ["-20", "200"] {
                    for volatility in ["0.0000001%", "1000"] {
                        let q = run(Input { spot, strike, time, rate, dividend_yield, volatility, ..NONE }).unwrap();
                        let report = q.report();
                        assert!(!report.contains("NaN") && !report.contains("inf"), "{report}");
                        assert!(report.lines().take(20).all(|l| l.len() < 200));
                        let (c, p) = (q.call, q.put);
                        assert!(c.price >= 0.0 && p.price >= 0.0 && c.price.is_finite() && p.price.is_finite());
                    }
                }
            }
        }
    }
}

/// A deep European put costs less than its intrinsic value.
#[test]
fn negative_time_value() {
    let q = run(Input { spot: "50", strike: "100", time: "1 year", ..HULL }).unwrap();
    assert!(q.put.time_value < 0.0);
    assert!(q.notes[0].contains("time value is negative"), "{:?}", q.notes);
}

#[test]
fn report_layout() {
    let report = run(HULL).unwrap().report();
    assert!(report.starts_with("European call at 20% volatility: 4.7594.\nEuropean put at 20% volatility: 0.8086.\n\n"), "{report}");
    assert!(report.contains("\nPrice per share            4.7594     0.8086\n"), "{report}");
    assert!(report.contains("\nTheta per calendar day   -0.01249  -0.002066\n"), "{report}");
    assert!(report.contains("time 0.5 years\nInterest rate 10%, dividend yield 0%\nd1 = 0.7693, d2 = 0.6278\n"), "{report}");
}

/// A phone shows 46 characters per line.
#[test]
fn table_fits_a_phone() {
    let index = Input { spot: "104,500", strike: "99,000", time: "1 year", ..HULL };
    for input in [HULL, index] {
        let report = run(input).unwrap().report();
        for line in report.lines().skip_while(|l| !l.contains("Put")).take(13) {
            assert!(line.len() <= 46, "{line}");
        }
    }
}
