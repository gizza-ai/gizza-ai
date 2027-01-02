//! gizza-ai/expense-splitter: shared costs of a group, the balances and who pays whom.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_expense_splitter_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    expenses: String,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    /// The sign or code in the input.
    #[serde(skip_serializing_if = "Option::is_none")]
    currency: Option<&'static str>,
    total: f64,
    people: Vec<Person>,
    payments: Vec<Payment>,
    costs: Vec<Cost>,
    repayments: Vec<Repayment>,
    notes: Vec<String>,
}

#[derive(Serialize)]
struct Person {
    name: String,
    paid: f64,
    share: f64,
    repaid_to_others: f64,
    repaid_by_others: f64,
    balance: f64,
}

#[derive(Serialize)]
struct Payment {
    from: String,
    to: String,
    amount: f64,
}

#[derive(Serialize)]
struct Repayment {
    line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    remark: Option<String>,
    #[serde(flatten)]
    payment: Payment,
}

#[derive(Serialize)]
struct Cost {
    line: usize,
    payer: String,
    amount: f64,
    /// What was bought.
    #[serde(skip_serializing_if = "Option::is_none")]
    remark: Option<String>,
    shared_by: Vec<Share>,
}

#[derive(Serialize)]
struct Share {
    name: String,
    share: f64,
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let s = core::split(&a.expenses).map_err(SkillError::InvalidArgs)?;
    let value = |units| s.currency.value(units);
    let name = |id| s.name(id).to_string();
    let remark = |line: &usize| s.remarks.get(line).cloned();
    let payment = |p: &core::Payment| Payment { from: name(p.from), to: name(p.to), amount: value(p.amount) };
    Ok(Resp {
        summary: s.answer("; "),
        currency: s.currency.sign,
        total: value(s.total),
        people: s
            .people
            .iter()
            .map(|p| Person {
                name: p.name.clone(),
                paid: value(p.paid),
                share: value(p.share),
                repaid_to_others: value(p.gave),
                repaid_by_others: value(p.received),
                balance: value(p.balance()),
            })
            .collect(),
        payments: s.payments.iter().map(payment).collect(),
        costs: s
            .costs
            .iter()
            .filter(|c| c.amount > 0)
            .map(|c| Cost {
                line: c.line,
                payer: name(c.payer),
                amount: value(c.amount),
                remark: remark(&c.line),
                shared_by: c.shares.iter().map(|(id, share)| Share { name: name(*id), share: value(*share) }).collect(),
            })
            .collect(),
        repayments: s.repayments.iter().map(|(line, p)| Repayment { line: *line, remark: remark(line), payment: payment(p) }).collect(),
        notes: s.notes.clone(),
    })
}

const EXPENSES: &str = "One expense or repayment on each line, in one of three forms. \"Ann paid 90 for Ann, Bob, Cy\": equal shares for exactly these people, so name the payer too if they share. \"Ann paid 90\": shared by everyone who is named anywhere in the text; \"for everyone\" means the same. \"Bob gave Ann 20\": a repayment. \"Cy paid 0\" adds somebody who paid nothing. What was bought can follow in brackets at the end of a line, \"Ann paid 90 (dinner)\"; it is shown and not used, and is refused if it has people, numbers, currencies or words such as each or without. A bullet or a number (\"- \", \"1. \") in front of a line is skipped. Or a CSV with exactly the headings payer, amount, for and optionally note for what was bought (any order; separated by commas, semicolons or tabs), such as \"payer,amount,for\\nAnn,90,\\\"Ann, Bob, Cy\\\"\"; an empty cell under for means everyone; no repayments in a CSV. After \"for\" come only people, never what was bought. Each of them must pay, give or receive money in some line (\"Dee paid 0\" is enough), or have a capital letter and share a cost with somebody who does; anything else, such as \"for dinner\" or \"for tacos and ramen\", is refused. Names: at most 40 characters, letters first in each part (Person1, not Person 1), no pronouns such as I or me. Capitals do not matter, so ann and Ann are one person; Anne is another. Amounts: from 0 to 1,000,000,000 with at most two decimals, such as 90, 12.50, $90 or 90 EUR; 1,500 is read as 1500 and 1,50 as 1.50, with a note, but not both in one text; 1.500 and 1 500 are refused. One currency for all amounts, where $ and USD are the same; two different currencies are refused. JPY, KRW, VND and ISK are split in whole numbers. If a cost does not divide evenly, the people named first get a share that is one cent higher (0.01, or 1 in a currency without cents). At most 50 people, 300 lines and 30,000 characters. Any other line is an error with its line number.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None).param(Param::string("expenses").required().describe(EXPENSES))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/expense-splitter",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Split shared expenses equally in a group and see everyone's balance and the payments that settle them.",
    skill(
        description = "Splits the shared costs of a group of up to 50 people in equal shares and computes who pays whom. Gives for each person what they paid, their share and their balance (paid minus share, plus repayments given, minus repayments received; above zero gets money back, below zero owes), the payments that settle everything, and the total. Example: expenses=\"Ann paid 90\\nBob paid 30\\nCy paid 0\" gives Cy pays Ann 40.00, Bob pays Ann 10.00. Example: expenses=\"Ann paid 60 for Bob and Cy\\nBob gave Ann 20\" gives Cy pays Ann 30.00, Bob pays Ann 10.00. The payments are the smallest possible number for up to 20 people with an open balance, and for more when many balances are equal; otherwise a note says that fewer may be possible. Show the notes: they say how unclear input was read, for example when the payer has no share. Not for unequal or percentage shares, items per person, tips or exchange rates.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "expense-splitter", run) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn call(body: Value) -> Result<Value, String> {
        let args: Args = serde_json::from_value(body).map_err(|e| e.to_string())?;
        run(args).map(|r| serde_json::to_value(r).unwrap()).map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn schema() {
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(schema["additionalProperties"], json!(false));
        assert_eq!(schema["required"], json!(["expenses"]));
        assert_eq!(schema["properties"].as_object().unwrap().len(), 1);
        assert_eq!(schema["properties"]["expenses"]["description"], json!(EXPENSES));
    }

    // The page form reads manifest.json, which scripts/sync-tool-manifest.py copies from the built
    // CLI. A text changed after the sync leaves old texts there.
    #[test]
    fn manifest_is_in_sync() {
        let manifest: Value = serde_json::from_str(include_str!("../manifest.json")).unwrap();
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(manifest["tool"]["parameters"], schema, "run quick.sh, then sync-tool-manifest.py");
        for (key, text) in [("description", &manifest["tool"]["description"]), ("summary", &manifest["summary"])] {
            assert!(include_str!("lib.rs").contains(&format!("{key} = {text},")), "{key} in manifest.json is not the one in src/lib.rs");
        }
        assert!(include_str!("../wafer.toml").contains(&format!("\nsummary = {}\n", manifest["summary"])));
    }

    // quick.sh leaves a trial build in target/, which was once handed in as the finished file. The
    // expected path is the --remap-path-prefix in scripts/build-block-wasm.sh; a trial build has the
    // real path of the cargo home. Whether the file is also up to date, only --check can tell.
    #[test]
    fn artifact_is_the_canonical_build() {
        let wasm = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/target/block.wasm")).unwrap();
        let canonical = b"/cargo-home/registry/";
        assert!(wasm.windows(canonical.len()).any(|w| w == canonical), "target/block.wasm is a trial build: run scripts/build-block-wasm.sh expense-splitter");
    }

    // The examples in the descriptions. The first is from the task; the others are added up by hand.
    #[test]
    fn described_examples() {
        let r = call(json!({ "expenses": "Ann paid 90\nBob paid 30\nCy paid 0" })).unwrap();
        assert_eq!((&r["summary"], &r["total"]), (&json!("Cy pays Ann 40.00; Bob pays Ann 10.00"), &json!(120.0)));
        assert_eq!(r["people"][2], json!({ "name": "Cy", "paid": 0.0, "share": 40.0, "repaid_to_others": 0.0, "repaid_by_others": 0.0, "balance": -40.0 }));
        assert!(r.get("currency").is_none());

        let r = call(json!({ "expenses": "Ann paid 60 for Bob and Cy\nBob gave Ann 20" })).unwrap();
        assert_eq!(r["summary"], json!("Cy pays Ann 30.00; Bob pays Ann 10.00"));
        assert_eq!(r["costs"], json!([{ "line": 1, "payer": "Ann", "amount": 60.0, "shared_by": [{ "name": "Bob", "share": 30.0 }, { "name": "Cy", "share": 30.0 }] }]));
        assert_eq!(r["repayments"], json!([{ "line": 2, "from": "Bob", "to": "Ann", "amount": 20.0 }]));

        let r = call(json!({ "expenses": "payer,amount,for\nAnn,90,\"Ann, Bob, Cy\"" })).unwrap();
        assert_eq!(r["payments"], json!([{ "from": "Bob", "to": "Ann", "amount": 30.0 }, { "from": "Cy", "to": "Ann", "amount": 30.0 }]));
        assert_eq!(call(json!({ "expenses": "Ann paid 33.35 EUR for Ann, Bob" })).unwrap()["currency"], json!("EUR"));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "There are no expenses"),
            (json!({ "expenses": "Ann paid 90\nBob owes Ann 20" }), "Line 2"),
            (json!({ "expenses": "Ann paid 90 for dinner" }), "is not known as a person"),
            (json!({ "people": "Ann" }), "unknown field `people`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
