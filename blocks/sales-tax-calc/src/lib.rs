//! gizza-ai/sales-tax-calc: add sales tax or VAT to a price, or take it out.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic
//! lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_sales_tax_calc_core as core;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default, deserialize_with = "amount")]
    amount: Amount,
    #[serde(default, deserialize_with = "text")]
    rate: String,
    #[serde(default, deserialize_with = "text")]
    mode: String,
    #[serde(default, deserialize_with = "text")]
    rounding: String,
    #[serde(default, deserialize_with = "text")]
    decimals: String,
}

#[derive(Default)]
struct Amount {
    text: String,
    /// The value, if a JSON number with a point or exponent was sent.
    float: Option<f64>,
    is_number: bool,
}

/// Agents often send 20 instead of "20".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        Value::Number(n) => Ok(number_text(&n)),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom("every parameter must be a number or text, such as \"49.99\" or 20")),
    }
}

/// Without an exponent: serde_json writes 0.000001 as 1e-6, f64 does not.
fn number_text(n: &serde_json::Number) -> String {
    match n.as_f64().filter(|_| n.is_f64()) {
        Some(v) => v.to_string(),
        None => n.to_string(),
    }
}

fn amount<'de, D: Deserializer<'de>>(d: D) -> Result<Amount, D::Error> {
    let value = Value::deserialize(d)?;
    let float = value.as_f64().filter(|_| value.is_f64());
    let is_number = value.is_number();
    Ok(Amount { text: text(value).map_err(serde::de::Error::custom)?, float, is_number })
}

/// JSON parsers, here and in whatever sent the call, store 99999999999999.99 as the
/// nearest binary number and may miss that by one step. Below 2^52 units of a decimal a
/// step is smaller than the unit, so amounts with that many decimals came through
/// unchanged. Integers are exact and need no check.
fn keeps_decimals(v: f64, decimals: u32) -> bool {
    v.abs() * 10f64.powi(decimals as i32) < (1_u64 << 52) as f64
}

/// A note if decimals that are not in the number could have been lost, or an error if
/// the cents or the decimals in it could be wrong.
fn check_float(v: f64) -> Result<Option<String>, SkillError> {
    let text = v.to_string();
    let decimals = text.split_once('.').map_or(0, |(_, fraction)| fraction.len()) as u32;
    // Core has its own message for too many decimals and for more than 15 digits.
    if decimals > core::MAX_DECIMALS || v.abs() > 1e15 || keeps_decimals(v, core::MAX_DECIMALS) {
        return Ok(None);
    }
    if keeps_decimals(v, decimals.max(2)) {
        return Ok(Some(format!("The amount arrived as {text}. A JSON number this large can lose further decimals on the way. If yours had more, send it as text.")));
    }
    Err(SkillError::InvalidArgs(
        "The amount has too many digits to arrive exactly as a JSON number. Send it as text, in quotes, such as \"12345678901234.56\".".into(),
    ))
}

#[derive(Serialize)]
struct Part {
    rate_percent: String,
    tax: String,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    net: String,
    tax: String,
    gross: String,
    rate_percent: String,
    calculation: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    parts: Vec<Part>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let arrival = a.amount.float.map(check_float).transpose()?.flatten();
    let t = core::calculate(&core::Input { amount: &a.amount.text, amount_is_number: a.amount.is_number, rate: &a.rate, mode: &a.mode, rounding: &a.rounding, decimals: &a.decimals })
        .map_err(SkillError::InvalidArgs)?;
    Ok(Resp {
        summary: t.summary,
        net: t.net,
        tax: t.tax,
        gross: t.gross,
        rate_percent: t.rate,
        calculation: t.calculation,
        parts: t.parts.into_iter().map(|p| Part { rate_percent: p.rate, tax: p.tax }).collect(),
        notes: arrival.into_iter().chain(t.notes).collect(),
    })
}

const AMOUNT: &str = "One amount of money: the price without tax for mode add, the price with tax for mode remove, or the tax itself for mode from-tax. A number such as \"49.99\", optionally with a currency sign or ISO code before or after it: \"$1,234.50\", \"1.234,50 €\", \"100 GBP\". A leading + is allowed. Thousands separators can be commas, points, spaces or apostrophes, also in Indian style (12,34,567). Bare digits with a space (\"50 100\") are an error, because they could be two amounts; with a currency or decimals (\"1 500 EUR\", \"1 234,50\") they are one number, with a note. \"1,500\" is read as 1500, with a note. The text \"1.500\" is an error, because it could be 1500 or 1.5: write 1500, or 1.5000. That does not apply to a JSON number, or to amounts with BHD, JOD, KWD, LYD, OMR or TND, which have 3 decimals; for those \"1,500\" is the error. A negative amount (-50) is a refund. At most 15 digits before the decimal point, 6 decimals and 100 characters. Send amounts with 16 or more digits, counting the cents, as text: a JSON number that long can lose digits on the way, which gives an error, or a note if only decimals after the cents could be missing. No words such as \"net\", no calculations.";
const RATE: &str = "Tax rate in percent: \"20\" or \"20%\" is 20%, \"8.875\" is 8.875%. There is no default and no table of rates, so look up the rate that applies. Not a fraction: 0.2 without a % sign is an error, because it could be 0.2% or 20%. The same goes for a sum of rates that are all below 1: write \"0.5% + 0.5%\". Several rates on the same price can be added up, at most 10: \"5 + 9.975\" for GST and QST in Quebec, or state + county + city. A tax charged on top of another tax needs two calculations. A comma is a decimal mark here. From 0 to 1000, with at most 6 decimals.";
const MODE: &str = "What the amount is. add (default): the price without tax (net); tax is added. remove: the price with tax (gross); the tax in it is taken out, which is gross × rate ÷ (100 + rate) and not rate % of the gross. from-tax: the amount of tax; the net and gross prices are calculated from it.";
const ROUNDING: &str = "How a calculated tax is rounded. nearest (default): half a cent and more goes up, as is usual for US sales tax and UK VAT. down: the rest is dropped, as many Japanese shops do. up: any rest counts as a full cent. A refund is rounded like the sale. from-tax calculates the net price instead, which is always rounded to the nearest unit. The tax is rounded once, on the amount given: a receipt that rounds the tax per item can differ by a few cents.";
const DECIMALS: &str = "Decimals of the results, a whole number from 0 to 6, and not fewer than the amount has. Leave it out for automatic: 2, or 0 for BIF, CLP, DJF, GNF, ISK, JPY, KMF, KRW, PYG, RWF, UGX, VND, VUV, XAF, XOF and XPF, or 3 for BHD, JOD, KWD, LYD, OMR and TND, or as many as the amount has if that is more. The sign ¥ is read as yen, with 0 decimals, unless the amount is written with decimals, also .00; then it is yuan, with 2. Write CNY for yuan.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("amount").required().describe(AMOUNT))
        .param(Param::string("rate").required().describe(RATE))
        .param(Param::enumv("mode", ["add", "remove", "from-tax"]).default("add").describe(MODE))
        .param(Param::enumv("rounding", ["nearest", "down", "up"]).default("nearest").describe(ROUNDING))
        .param(Param::integer("decimals").min(0.0).max(f64::from(core::MAX_DECIMALS)).describe(DECIMALS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct SalesTaxCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/sales-tax-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Add sales tax, VAT or GST to a price, or take it out of a price that includes it",
    skill(
        description = "Add sales tax, VAT or GST to a price, take it out of a price that includes it (reverse sales tax), or find the price from the amount of tax, for a rate you give. Returns summary (one sentence that says how the amount was read), net (without tax), tax and gross (with tax) as decimal text without the currency, rate_percent, calculation, parts (the tax of each rate, if several were added up; each is rounded on its own) and notes. Read the notes if there are any: they say how separators, the ¥ sign or the rate were read, and explain rounding differences. net + tax is always exactly gross. The arithmetic is exact decimal, and only the calculated amount is rounded. It does not know the tax rate of a country, state or product, or which goods are taxed, and it does not convert currencies.",
        parameters = schema_json()
    ),
)]
impl SalesTaxCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "sales-tax-calc", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let authored = json!({
            "type": "object",
            "properties": {
                "amount": { "type": "string", "description": AMOUNT },
                "rate": { "type": "string", "description": RATE },
                "mode": { "type": "string", "enum": ["add", "remove", "from-tax"], "default": "add", "description": MODE },
                "rounding": { "type": "string", "enum": ["nearest", "down", "up"], "default": "nearest", "description": ROUNDING },
                "decimals": { "type": "integer", "minimum": 0, "maximum": 6, "description": DECIMALS }
            },
            "required": ["amount", "rate"],
            "additionalProperties": false
        });
        let derived: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "sales-tax-calc", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The limits and examples in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert!(AMOUNT.contains(&format!("At most {} digits", core::MAX_INT_DIGITS)));
        assert!(AMOUNT.contains(&format!("{} decimals and {} characters", core::MAX_DECIMALS, core::MAX_CHARS)));
        assert!(RATE.contains(&format!("at most {}:", core::MAX_PARTS)) && RATE.contains(&format!("From 0 to {}, with at most {} decimals", core::MAX_RATE, core::MAX_DECIMALS)));
        assert!(DECIMALS.contains(&format!("from 0 to {}", core::MAX_DECIMALS)));
        let net = |amount: Value| call(json!({ "amount": amount, "rate": 0 })).map(|r| r["net"].as_str().unwrap().to_string());
        for (amount, value) in [
            (json!("49.99"), "49.99"), (json!("$1,234.50"), "1234.50"), (json!("1.234,50 €"), "1234.50"), (json!("100 GBP"), "100.00"),
            (json!("12,34,567"), "1234567.00"), (json!("1,500"), "1500.00"), (json!("1.5000"), "1.50"), (json!(1.5), "1.50"), (json!(1.459), "1.459"),
            (json!(1500), "1500.00"), (json!(1500.0), "1500.00"), (json!("1.500 OMR"), "1.500"), (json!(-50), "-50.00"),
            (json!("+50"), "50.00"), (json!("1 500 EUR"), "1500.00"), (json!("1 234,50"), "1234.50"), (json!("12345678901234.56"), "12345678901234.56"),
        ] {
            assert_eq!(net(amount.clone()).unwrap(), value, "{amount}");
        }
        for bad in ["1.500", "1,500 OMR", "50 100", "100 net", "2 x 50"] {
            assert!(net(json!(bad)).is_err(), "{bad}");
        }
        for (rate, percent) in [(json!("20"), "20"), (json!("20%"), "20"), (json!(8.875), "8.875"), (json!("5 + 9.975"), "14.975")] {
            assert_eq!(call(json!({ "amount": 100, "rate": rate })).unwrap()["rate_percent"], percent);
        }
        assert!(call(json!({ "amount": 100, "rate": 0.2 })).unwrap_err().contains("0.2% or 20%"));
        assert_eq!(call(json!({ "amount": 100, "rate": "0.5% + 0.5%" })).unwrap()["rate_percent"], "1");
        assert_eq!(net(json!("¥198.00")).unwrap(), "198.00");
        let zero = "BIF, CLP, DJF, GNF, ISK, JPY, KMF, KRW, PYG, RWF, UGX, VND, VUV, XAF, XOF and XPF";
        let three = "BHD, JOD, KWD, LYD, OMR and TND";
        assert!(DECIMALS.contains(zero) && DECIMALS.contains(three));
        for (list, text) in [(zero, "7"), (three, "7.000"), ("USD, EUR and CNY", "7.00")] {
            for code in list.split([',', ' ']).filter(|c| c.len() == 3 && *c != "and") {
                assert_eq!(net(json!(format!("7 {code}"))).unwrap(), text, "{code}");
            }
        }
    }

    /// Every price with cents, not just one: a JSON number gives what its text gives.
    /// Python 3 `decimal`, ROUND_HALF_UP: tax = amount × 20 ÷ 100, or × 20 ÷ 120.
    #[test]
    fn json_number_amounts_with_cents() {
        for (amount, mode, net, tax, gross) in [
            (json!(49.99), "add", "49.99", "10.00", "59.99"),
            (json!(19.95), "add", "19.95", "3.99", "23.94"),
            (json!(100.25), "add", "100.25", "20.05", "120.30"),
            (json!(999.99), "add", "999.99", "200.00", "1199.99"),
            (json!(-5.25), "add", "-5.25", "-1.05", "-6.30"),
            (json!(1000.25), "add", "1000.25", "200.05", "1200.30"),
            (json!(12.345), "add", "12.345", "2.469", "14.814"),
            (json!(49.99), "remove", "41.66", "8.33", "49.99"),
            (json!(19.95), "remove", "16.62", "3.33", "19.95"),
            (json!(100.25), "remove", "83.54", "16.71", "100.25"),
            (json!(999.99), "remove", "833.32", "166.67", "999.99"),
            (json!(-5.25), "remove", "-4.37", "-0.88", "-5.25"),
        ] {
            let r = call(json!({ "amount": amount, "rate": 20, "mode": mode })).unwrap_or_else(|e| panic!("{amount} {mode}: {e}"));
            assert_eq!([&r["net"], &r["tax"], &r["gross"]], [net, tax, gross], "{amount} {mode}");
        }
        for cents in 0..100_000_u32 {
            let text = format!("{}.{:02}", cents / 100, cents % 100);
            let body = format!(r#"{{"amount":{text},"rate":0}}"#);
            let args: Args = serde_json::from_str(&body).unwrap();
            assert_eq!(run(args).map(|r| r.net).map_err(|e| e.to_string()), Ok(text));
        }
        // 1e-6 and 1.5e3 are also JSON numbers.
        for (amount, net) in [("0.000001", "0.000001"), ("1.5e3", "1500.00"), ("1.500", "1.50")] {
            let args: Args = serde_json::from_str(&format!(r#"{{"amount":{amount},"rate":0}}"#)).unwrap();
            assert_eq!(run(args).map(|r| r.net).map_err(|e| e.to_string()), Ok(net.to_string()));
        }
        // The message for a number that is refused names the number that was sent.
        assert_eq!(
            call(json!({ "amount": 49.99, "rate": 20, "decimals": 1 })).unwrap_err().split(": ").last().unwrap(),
            "The amount has 2 decimals, so decimals must be at least 2. Or round the amount first."
        );
    }

    /// IEEE 754 binary64 has a 53-bit significand, so it keeps any 15 decimal digits
    /// but not any 16. Raw text, because json!() would round the numbers first.
    #[test]
    fn json_number_never_loses_cents_silently() {
        let net = |amount: &str| {
            let args: Args = serde_json::from_str(&format!(r#"{{"amount":{amount},"rate":10}}"#)).unwrap();
            run(args).map(|r| [r.net, r.tax, r.gross]).map_err(|e| e.to_string())
        };
        for amount in ["123456789012345.67", "99999999999999.99", "-99999999999999.99", "999999999999999.99", "100000000000000.0", "123456789012345.69"] {
            assert!(net(amount).unwrap_err().contains("Send it as text, in quotes"), "{amount}");
        }
        // Python 3 `decimal`: the exact products with 1.1, half up.
        for (amount, tax, gross) in [
            ("12345678901234.56", "1234567890123.46", "13580246791358.02"),
            ("5000000000.25", "500000000.03", "5500000000.28"),
            ("999999999999.99", "100000000000.00", "1099999999999.99"),
        ] {
            assert_eq!(net(amount).unwrap(), [amount, tax, gross]);
        }
        assert_eq!(net("999999999999999").unwrap()[2], "1099999999999998.90");
        // The same amounts as text.
        for (amount, tax, gross) in [("123456789012345.67", "12345678901234.57", "135802467913580.24"), ("99999999999999.99", "10000000000000.00", "109999999999999.99")] {
            assert_eq!(net(&format!("\"{amount}\"")).unwrap(), [amount, tax, gross]);
        }
        assert!(net("1e300").unwrap_err().contains("too large"));
        // Python 3 float("9999999999.999999") ± one step is 9999999999.999998 or 10000000000:
        // the cents survive, the sixth decimal may not, so a note says what arrived.
        let notes = |amount: &str| {
            let args: Args = serde_json::from_str(&format!(r#"{{"amount":{amount},"rate":10}}"#)).unwrap();
            run(args).map(|r| r.notes.join(" | ")).map_err(|e| e.to_string())
        };
        assert!(notes("10000000000.0").unwrap().contains("arrived as 10000000000. A JSON number this large"));
        assert!(notes("9999999999.999999").map_or_else(|e| e.contains("Send it as text"), |n| n.contains("send it as text")));
        assert!(notes("12345678901234.56").unwrap().contains("arrived as 12345678901234.56."));
        for exact in ["1234567890.25", "10000000000", "999999999999999", "\"5000000000.25\"", "49.99"] {
            assert!(!notes(exact).unwrap().contains("arrived"), "{exact}");
        }
        // 2000 amounts across the limit, a prime number of cents apart: exact or refused.
        for i in 0..2000_u64 {
            let cents = 4_400_000_000_000_000 + i * 99_999_999_977;
            let text = format!("{}.{:02}", cents / 100, cents % 100);
            match net(&text) {
                Ok([net, ..]) => assert_eq!(net, text),
                Err(e) => assert!(e.contains("Send it as text"), "{text}: {e}"),
            }
        }
    }

    #[test]
    fn response_and_other_json_types() {
        // gov.uk, VAT Notice 700, 7.3.1: the VAT in £2.40 at 20% is 40 pence.
        assert_eq!(
            call(json!({ "amount": "£2.40", "rate": 20, "mode": "remove", "decimals": null })).unwrap(),
            json!({
                "summary": "£2.40 including 20% tax is £2.00 without tax",
                "net": "2.00", "tax": "0.40", "gross": "2.40", "rate_percent": "20",
                "calculation": "tax = 2.4 × 20 ÷ (100 + 20) = 0.4"
            })
        );
        let r = call(json!({ "amount": 105, "rate": "5+5", "rounding": "down", "decimals": 0 })).unwrap();
        assert_eq!((&r["tax"], &r["parts"][1]), (&json!("10"), &json!({ "rate_percent": "5", "tax": "5" })));
        for (body, message) in [
            (json!({}), "amount is missing"),
            (json!({ "amount": 100 }), "rate is missing"),
            (json!({ "amount": [100], "rate": 20 }), "must be a number or text"),
            (json!({ "amount": 100, "rate": true }), "must be a number or text"),
            (json!({ "amount": 100, "rate": 20, "vat": 1 }), "unknown field `vat`"),
            (json!({ "amount": 100, "rate": 20, "decimals": 7 }), "from 0 to 6"),
            (json!({ "amount": 100, "rate": 20, "decimals": 2.5 }), "from 0 to 6"),
            (json!({ "amount": 0.1 + 0.2, "rate": 20 }), "round it first"),
            (json!({ "amount": 1e300, "rate": 20 }), "too large"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
