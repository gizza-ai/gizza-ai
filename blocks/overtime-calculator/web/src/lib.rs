//! Browser-facing wasm-bindgen wrapper for /tools/overtime-calculator/.
use gizza_ai_overtime_calculator_core::{calculate, Input, Names};
use wasm_bindgen::prelude::*;

const LABELS: Names = Input {
    hours: "Hours worked",
    rules: "Rules",
    rate: "Pay per hour",
    unpaid_break_minutes: "Unpaid break",
    scheduled: "Scheduled hours",
    opening_balance: "Flex-time balance before this week",
    workweek_start: "First day of the workweek",
    daily_overtime_after: "Daily overtime after",
    daily_double_time_after: "Daily double time after",
    weekly_overtime_after: "Weekly overtime after",
    overtime_rate: "Overtime rate",
    double_time_rate: "Double-time rate",
};

/// Every field as text, in the order of page/meta.toml.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn run(
    hours: &str,
    rules: &str,
    daily_overtime_after: &str,
    daily_double_time_after: &str,
    weekly_overtime_after: &str,
    overtime_rate: &str,
    double_time_rate: &str,
    rate: &str,
    unpaid_break_minutes: &str,
    scheduled: &str,
    opening_balance: &str,
    workweek_start: &str,
) -> Result<String, JsValue> {
    // Not filled in yet: show nothing instead of an error.
    if hours.trim().is_empty() {
        return Ok(String::new());
    }
    let input = Input {
        hours,
        rules,
        rate,
        unpaid_break_minutes,
        scheduled,
        opening_balance,
        workweek_start,
        daily_overtime_after,
        daily_double_time_after,
        weekly_overtime_after,
        overtime_rate,
        double_time_rate,
    };
    calculate(&input, &LABELS).map(|w| w.report()).map_err(|e| JsValue::from_str(&e))
}
