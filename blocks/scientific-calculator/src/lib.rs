//! gizza-ai/scientific-calculator — scientific/complex expression evaluator.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use serde::Deserialize;
use wafer_sdk::*;

#[derive(Deserialize)]
struct Args {
    expression: String,
    #[serde(default)]
    variables: String,
    #[serde(default = "default_angle_unit")]
    angle_unit: String,
    #[serde(default = "default_precision")]
    precision: usize,
    #[serde(default = "default_notation")]
    notation: String,
    #[serde(default = "default_complex_form")]
    complex_form: String,
    #[serde(default)]
    group_digits: bool,
    #[serde(default = "default_output_format")]
    output_format: String,
}

fn default_angle_unit() -> String {
    "radians".into()
}
fn default_precision() -> usize {
    12
}
fn default_notation() -> String {
    "auto".into()
}
fn default_complex_form() -> String {
    "rectangular".into()
}
fn default_output_format() -> String {
    "text".into()
}

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("expression").required().describe("Expression or worksheet to evaluate. Use one expression per line or separate statements with semicolons; assignments like 'x = 2pi' are supported, and 'ans' is the previous line's result. A capital letter in a name only matters if two names differ in nothing else. -2^2 is -4. Implicit multiplication ranks with * and /, so 1/2pi is (1/2)*pi. % is modulo, not percent: 17 % 5 is 2, while percent-style input such as 20% + 5 is an error, so write 20/100 for 20 percent. Write 1000, not 1,000. Typed decimals and + - * / % are exact up to about 38 digits, so 0.1 + 0.2 - 0.3 is 0. Nesting is limited to about 1000 levels, and every open bracket, sign and operator counts as one."))
        .param(Param::string("variables").describe("Optional variable assignments evaluated before the expression, one per line, such as 'r = 5' or 'theta = pi/4'."))
        .param(Param::enumv("angle_unit", ["radians", "degrees", "gradians"]).default("radians").describe("Angle unit for trigonometric functions and inverse-trig results. The short forms 'rad', 'deg' and 'grad' work too."))
        .param(Param::integer("precision").default(12).min(1.0).max(200.0).describe("Significant digits to display (decimal places when notation is 'fixed'). A 5 rounds up, and zeros at the end are left out, so 5.00 shows as 5. An exact result, such as 1/7 or 0.1 + 0.2, shows as many digits as asked for. Other results, such as sqrt(2), show at most 15, the limit of double precision, and fewer if rounding has made the last ones uncertain. Whole numbers known exactly are shown in full at 12 or more."))
        .param(Param::enumv("notation", ["auto", "fixed", "scientific", "engineering"]).default("auto").describe("How real and complex components are formatted. 'auto' uses an exponent such as 1.6e-19 for very small or large numbers; 'fixed' never does, so tiny values show as 0. 'scientific' always does, so 0 shows as 0e0."))
        .param(Param::enumv("complex_form", ["rectangular", "polar"]).default("rectangular").describe("Display complex results as a + bi or as magnitude and angle, with the angle in angle_unit. Real results stay plain numbers, such as -5."))
        .param(Param::boolean("group_digits").default(false).describe("Add thousands separators to formatted real numbers."))
        .param(Param::enumv("output_format", ["text", "json"]).default("text").describe("Return plain text for humans or JSON with numeric real/imaginary fields. Those are doubles and do not follow precision: the nearest double of an exact result, otherwise at most 15 significant digits."))
}
fn schema_json() -> String {
    descriptor().to_schema_json()
}

fn run_args(a: Args) -> Result<String, String> {
    let opts = gizza_ai_scientific_calculator_core::Options {
        expression: a.expression,
        variables: a.variables,
        angle_unit: gizza_ai_scientific_calculator_core::AngleUnit::parse(&a.angle_unit)?,
        precision: a.precision,
        notation: gizza_ai_scientific_calculator_core::Notation::parse(&a.notation)?,
        complex_form: gizza_ai_scientific_calculator_core::ComplexForm::parse(&a.complex_form)?,
        group_digits: a.group_digits,
        output_format: gizza_ai_scientific_calculator_core::OutputFormat::parse(&a.output_format)?,
    };
    gizza_ai_scientific_calculator_core::evaluate(opts)
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/scientific-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Evaluate scientific, complex, and worksheet-style math expressions.",
    skill(
        description = "Evaluate scientific calculator expressions with functions, constants, variables, complex numbers, angle modes, and text or JSON output.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "scientific-calculator", |a: Args| {
            run_args(a).map_err(SkillError::InvalidArgs)
        }) {
            Ok(v) => GuestResult::respond(v),
            Err(e) => GuestResult::error(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_json_matches_authored_chat_schema() {
        let derived: serde_json::Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(derived["type"], "object");
        assert!(derived["required"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("expression")));
        for name in [
            "expression",
            "variables",
            "angle_unit",
            "precision",
            "notation",
            "complex_form",
            "group_digits",
            "output_format",
        ] {
            assert!(
                derived["properties"][name]["description"].is_string(),
                "{name} missing description"
            );
        }
        assert_eq!(derived["additionalProperties"], false);
    }
}
