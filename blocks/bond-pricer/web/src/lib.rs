//! Browser-facing wasm-bindgen wrapper for /tools/bond-pricer/.
use gizza_ai_bond_pricer_core::{calculate, Input};
use wasm_bindgen::prelude::*;

/// The messages name parameters and their values; visitors see labels.
const LABELS: [(&str, &str); 20] = [
    ("to get the yield leave yield_rate empty or write solve", "to get the yield leave \"Yield\" empty"),
    ("Use one of: clean_per_100, dirty_per_100, clean_amount, dirty_amount", "Choose one from the list"),
    ("Use one of: 30_360_us, actual_actual, actual_360, actual_365, 30e_360", "Choose one from the list"),
    ("set price_type to clean_amount (or dirty_amount) and face_amount to its face value", "choose an amount for \"The price is\" and enter its \"Face amount\""),
    ("price_type: ", "\"The price is\": "),
    ("set price_type to clean_per_100", "choose the clean price per 100"),
    ("set price_type to dirty_per_100", "choose the dirty price per 100"),
    ("set price_type to a clean price", "choose a clean price"),
    ("set coupon_rate to 0", "set \"Coupon rate\" to 0"),
    ("price_type", "\"The price is\""),
    ("coupon_rate", "\"Coupon rate\""),
    ("yield_rate", "\"Yield\""),
    ("coupons_per_year", "\"Coupons per year\""),
    ("day_count", "\"Day count\""),
    ("face_amount", "\"Face amount\""),
    ("or price to get", "or \"Price\" to get"),
    ("- maturity: ", "- \"Maturity\": "),
    ("- price: ", "- \"Price\": "),
    ("Check price and", "Check \"Price\" and"),
    ("\"Yield\" and price were", "\"Yield\" and \"Price\" were"),
];
/// Only at the start of a message.
const STARTS: [(&str, &str); 4] = [("maturity", "\"Maturity\""), ("settlement", "\"Settlement date\""), ("price", "\"Price\""), ("redemption", "\"Redemption\"")];

fn labels(text: &str) -> String {
    let text = LABELS.iter().fold(text.to_string(), |t, (name, label)| t.replace(name, label));
    match STARTS.iter().find_map(|(name, label)| text.strip_prefix(name).map(|rest| format!("{label}{rest}"))) {
        Some(t) => t,
        None => text,
    }
}

/// Every field as text, in the order of page/meta.toml.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn run(
    maturity: &str,
    coupon_rate: &str,
    yield_rate: &str,
    price: &str,
    price_type: &str,
    settlement: &str,
    coupons_per_year: &str,
    day_count: &str,
    face_amount: &str,
    redemption: &str,
) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    let empty = |s: &str| s.trim().is_empty();
    if empty(maturity) || empty(coupon_rate) || empty(yield_rate) && empty(price) {
        return Ok(String::new());
    }
    let input = Input { maturity, coupon_rate, yield_rate, price, price_type, settlement, coupons_per_year, day_count, face_amount, redemption };
    calculate(&input).map(|v| labels(v.report())).map_err(|e| JsValue::from_str(&labels(&e)))
}
