//! gizza-ai/margin-markup-calculator: cost, selling price, profit, margin and markup from
//! any two of them. Thin wrapper: the chat schema is single-sourced from descriptor(); the
//! logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_margin_markup_calculator_core as core;
use serde::{de::Error, Deserialize, Deserializer, Serialize};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    cost: Text,
    #[serde(default)]
    price: Text,
    #[serde(default)]
    profit: Text,
    #[serde(default)]
    margin: Text,
    #[serde(default)]
    markup: Text,
    #[serde(default)]
    tax_rate: Text,
    #[serde(default)]
    price_includes_tax: Option<bool>,
    #[serde(default)]
    discount: Text,
    #[serde(default)]
    decimals: Text,
}

/// Agents often send 40 instead of "40".
#[derive(Default)]
struct Text {
    text: String,
    is_number: bool,
}

impl<'de> Deserialize<'de> for Text {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match Value::deserialize(d)? {
            Value::String(text) => Ok(Text { text, is_number: false }),
            Value::Null => Ok(Text::default()),
            Value::Number(n) => {
                let text = match n.as_f64().filter(|_| n.is_f64()) {
                    // 15 digits, so 0.30000000000000004 is 0.3
                    Some(v) => format!("{v:.14e}").parse::<f64>().unwrap_or(v).to_string(),
                    None => n.to_string(),
                };
                Ok(Text { text, is_number: true })
            }
            _ => Err(D::Error::custom("amounts and percentages must be text or a number, such as \"75\" or 40")),
        }
    }
}

impl Text {
    fn field(&self) -> core::Field<'_> {
        core::Field { text: &self.text, is_number: self.is_number }
    }
}

#[derive(Serialize)]
struct Discounted {
    discount_percent: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    price: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tax: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    price_with_tax: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    profit: Option<String>,
    margin_percent: Option<String>,
    markup_percent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    zero_profit_discount_percent: Option<String>,
}

#[derive(Serialize)]
struct Read {
    field: &'static str,
    entered: String,
    read_as: String,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    cost: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    price: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    profit: Option<String>,
    margin_percent: Option<String>,
    markup_percent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tax_rate_percent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tax: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    price_with_tax: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    after_discount: Option<Discounted>,
    formulas: Vec<String>,
    inputs: Vec<Read>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    notes: Vec<String>,
}

fn run(args: Args) -> Result<Resp, SkillError> {
    let o = core::calculate(&core::Input {
        cost: args.cost.field(),
        price: args.price.field(),
        profit: args.profit.field(),
        margin: args.margin.field(),
        markup: args.markup.field(),
        tax_rate: args.tax_rate.field(),
        price_includes_tax: args.price_includes_tax.unwrap_or(false),
        discount: args.discount.field(),
        decimals: &args.decimals.text,
    })
    .map_err(SkillError::InvalidArgs)?;
    let text = |s: Option<core::Shown>| s.map(|s| s.text);
    let (discount, zero) = (text(o.discount), text(o.zero_profit_discount));
    Ok(Resp {
        summary: o.summary,
        cost: text(o.sale.cost),
        price: text(o.sale.price),
        profit: text(o.sale.profit),
        margin_percent: text(o.sale.margin),
        markup_percent: text(o.sale.markup),
        tax_rate_percent: text(o.tax_rate),
        tax: text(o.sale.tax),
        price_with_tax: text(o.sale.price_with_tax),
        after_discount: o.discounted.zip(discount).map(|(s, discount_percent)| Discounted {
            discount_percent,
            price: text(s.price),
            tax: text(s.tax),
            price_with_tax: text(s.price_with_tax),
            profit: text(s.profit),
            margin_percent: text(s.margin),
            markup_percent: text(s.markup),
            zero_profit_discount_percent: zero,
        }),
        formulas: o.formulas,
        inputs: o.inputs.into_iter().map(|i| Read { field: i.field, entered: i.entered, read_as: i.read_as }).collect(),
        notes: o.notes,
    })
}

const COST: &str = "What the item costs you, without tax that you can reclaim. Fill in two of cost, price, profit, margin and markup, or only margin or only markup to convert it. Further values are checked against the result; a difference beyond their rounding is an error. Amounts: \"75\", \"$1,200.50\", \"1.200,50 €\", \"USD 75\". A currency sign is accepted and not shown in the result; two different currencies are an error, and nothing is converted. \"1,500\" is 1500, \"12,50\" is 12.5, both with a note; the text \"1.500\" is an error, because it can be 1500 or 1.5 (write \"1500\" or \"1.5\"). \"1.2k\" and \"60 cents\" are errors. At most 60 characters, 1,000,000,000,000 and 15 decimals; JSON numbers are read with 15 digits. Cost cannot be negative.";
const PRICE: &str = "The selling price, written like cost. It is read as the price without tax, unless price_includes_tax is true. Before the discount, if there is one. Cannot be negative.";
const PROFIT: &str = "Price without tax minus cost, as an amount of money, written like cost. A loss is negative: \"-20\" or \"(20)\".";
const MARGIN: &str = "Profit as a percentage of the selling price without tax, also called gross margin, GP or profit margin: (price - cost) / price. \"40\", \"40%\", \"12,5%\" or \"33 1/3%\". Numbers below 1 need the percent sign: 0.4 is an error, because it can be 40% or 0.4%. 100% or more is impossible with a cost above zero; exactly 100% is accepted with price or profit and gives a cost of 0. At least -1,000,000%. Not a net margin after overheads.";
const MARKUP: &str = "Profit as a percentage of the cost: (price - cost) / cost. Written like margin, from -100% to 1,000,000%. It is not a factor: 2.5 times the cost is a markup of 150%, and \"2.5\" is read as 2.5%, with a note. \"1,500%\" is an error; write \"1500%\" or \"1.5%\".";
const TAX_RATE: &str = "Optional VAT, GST or sales tax rate in percent, added to the price without tax: \"20\", \"20%\" or \"8.875%\". From 0% to 1000%; numbers below 1 need the percent sign. Any rate can be used; the tool does not know the rules or rates of a country. It does not change margin and markup.";
const INCLUDES: &str = "true if the entered price includes the tax of tax_rate; the margin is then worked out on the price without it. Needs tax_rate. Not used, with a note, if price is empty.";
const DISCOUNT: &str = "Optional discount in percent off the price, such as \"20\" or \"20%\", from 0% to 100%; numbers below 1 need the percent sign. Gives the price, profit, margin and markup after it. For a discount in money, enter the lower price as price.";
const DECIMALS: &str = "Decimals of calculated amounts. auto: 2, or up to 4 if an entered amount has more, and more for small amounts so that two digits stay. Entered amounts keep all their decimals. Halves are rounded away from zero. Percentages have up to 2 decimals, or more for small ones and for those near 100%.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("cost").default("").describe(COST))
        .param(Param::string("price").default("").describe(PRICE))
        .param(Param::string("profit").default("").describe(PROFIT))
        .param(Param::string("margin").default("").describe(MARGIN))
        .param(Param::string("markup").default("").describe(MARKUP))
        .param(Param::string("tax_rate").default("").describe(TAX_RATE))
        .param(Param::boolean("price_includes_tax").default(false).describe(INCLUDES))
        .param(Param::string("discount").default("").describe(DISCOUNT))
        .param(Param::enumv("decimals", core::DECIMALS).default("auto").describe(DECIMALS))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct MarginMarkupCalculator;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/margin-markup-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Work out cost, selling price, profit, margin and markup from any two of them, and convert margin to markup",
    skill(
        description = "Work out cost, selling price, profit, margin and markup from any two of them, or convert a margin to a markup and back (give only that one). Margin = (price - cost) / price; markup = (price - cost) / cost. Optional: tax_rate for the price with and without VAT or sales tax, and discount for the margin that is left after it. Cost 75 at a 40% margin is a price of 125; at a 40% markup it is 105. Use the word that the user used, and mention the other reading if they may have mixed them up. Exact decimal arithmetic, rounded only when shown. Returns summary, cost, price (always without tax), profit, margin_percent, markup_percent (null if it would be a division by 0), tax, price_with_tax, after_discount (with zero_profit_discount_percent, the discount that leaves no profit, if the sale is not at a loss), formulas with the numbers filled in (≈ means rounded), inputs, which shows how each field was read, and notes; check those two. Numbers are text without currency and thousands separators. Not for break-even quantities, overheads, net margin or the tax rules of a country.",
        parameters = schema_json()
    ),
)]
impl MarginMarkupCalculator {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "margin-markup-calculator", run) {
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
        let text = |d: &str| json!({ "type": "string", "default": "", "description": d });
        let authored = json!({
            "type": "object",
            "properties": {
                "cost": text(COST),
                "price": text(PRICE),
                "profit": text(PROFIT),
                "margin": text(MARGIN),
                "markup": text(MARKUP),
                "tax_rate": text(TAX_RATE),
                "price_includes_tax": { "type": "boolean", "default": false, "description": INCLUDES },
                "discount": text(DISCOUNT),
                "decimals": { "type": "string", "enum": ["auto", "0", "1", "2", "3", "4", "5", "6"], "default": "auto", "description": DECIMALS }
            },
            "required": [],
            "additionalProperties": false
        });
        let mut derived: Value = serde_json::from_str(&schema_json()).unwrap();
        // An empty list of required fields may be left out.
        derived.as_object_mut().unwrap().entry("required").or_insert(json!([]));
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(body: Value) -> Result<Value, String> {
        let bytes = run_skill(body.to_string().as_bytes(), "margin-markup-calculator", run).map_err(|e| e.to_string())?;
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(reply["result"].clone())
    }

    /// The forms and limits in the descriptions are the real ones.
    #[test]
    fn descriptions_are_true() {
        assert_eq!((core::MAX_CHARS, core::MAX_AMOUNT, core::MAX_DECIMALS, core::MAX_PERCENT, core::MAX_TAX), (60, 1_000_000_000_000, 15, 1_000_000, 1000));
        for (cost, read) in [("75", "75.00"), ("$1,200.50", "1200.50"), ("1.200,50 €", "1200.50"), ("USD 75", "75.00"), ("1,500", "1500.00"), ("12,50", "12.50"), ("1000000000000", "1000000000000.00")] {
            assert_eq!(call(json!({ "cost": cost, "markup": 10 })).unwrap()["cost"], read, "{cost}");
        }
        for (margin, markup) in [("40", "66.67"), ("40%", "66.67"), ("12,5%", "14.29"), ("33 1/3%", "50"), ("-1000000", "-99.99")] {
            assert_eq!(call(json!({ "margin": margin })).unwrap()["markup_percent"], markup, "{margin}");
        }
        for bad in [json!({ "cost": "1.500", "markup": 10 }), json!({ "cost": "1.2k", "markup": 10 }), json!({ "cost": "60 cents", "markup": 10 }), json!({ "margin": 0.4 }), json!({ "markup": "1,500%" }), json!({ "margin": 100 })] {
            assert!(call(bad.clone()).is_err(), "{bad}");
        }
        assert_eq!(call(json!({ "price": 5, "margin": 100 })).unwrap()["cost"], "0.00");
        assert_eq!(call(json!({ "cost": 2, "markup": 150 })).unwrap()["price"], "5.00");
        assert!(call(json!({ "markup": "1000000%" })).is_ok() && call(json!({ "cost": 1, "price": 2, "tax_rate": "1000%" })).is_ok());
    }

    // 60 and 120 with 20% tax: 100 without tax, margin 40%; after 20% off 80, margin 25%
    #[test]
    fn response() {
        let r = call(json!({ "cost": 60, "price": 120, "tax_rate": 20, "price_includes_tax": true, "discount": 20, "margin": null, "decimals": 2 })).unwrap();
        assert_eq!((&r["cost"], &r["price"], &r["profit"]), (&json!("60.00"), &json!("100.00"), &json!("40.00")));
        assert_eq!((&r["margin_percent"], &r["markup_percent"]), (&json!("40"), &json!("66.67")));
        assert_eq!((&r["tax_rate_percent"], &r["tax"], &r["price_with_tax"]), (&json!("20"), &json!("20.00"), &json!("120.00")));
        assert_eq!(
            r["after_discount"],
            json!({ "discount_percent": "20", "price": "80.00", "tax": "16.00", "price_with_tax": "96.00", "profit": "20.00", "margin_percent": "25", "markup_percent": "33.33", "zero_profit_discount_percent": "40" })
        );
        assert_eq!(r["inputs"][1]["read_as"], "120.00, the price with tax, before the discount");
        assert!(r.get("notes").is_none());

        // JSON numbers have one reading, and the noise of 0.1 + 0.2 is gone.
        let r = call(json!({ "cost": 1.125, "price": 0.1 + 0.2 + 2.0 })).unwrap();
        assert_eq!((&r["cost"], &r["price"]), (&json!("1.125"), &json!("2.300")));
        let r = call(json!({ "markup": 50 })).unwrap();
        assert!(r["margin_percent"] == "33.33" && r.get("cost").is_none());
        assert!(call(json!({ "cost": 0, "price": 5 })).unwrap()["markup_percent"].is_null());
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "Enter two of cost"),
            (json!({ "cost": 75, "margin": 100 }), "impossible with a cost above zero"),
            (json!({ "cost": [75] }), "must be text or a number"),
            (json!({ "cost": 75, "vat": 20 }), "unknown field `vat`"),
            (json!({ "cost": 75, "margin": 40, "decimals": "two" }), "decimals is \"two\""),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
