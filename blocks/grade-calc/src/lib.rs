//! gizza-ai/grade-calc: the score needed on a final exam, and the course grade from
//! weighted categories. Thin wrapper: the chat schema is single-sourced from
//! descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_grade_calc_core as core;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Args {
    #[serde(deserialize_with = "text")]
    current: String,
    #[serde(deserialize_with = "text")]
    final_weight: String,
    #[serde(deserialize_with = "text")]
    target: String,
    #[serde(deserialize_with = "text")]
    categories: String,
    #[serde(deserialize_with = "text")]
    final_points: String,
    #[serde(deserialize_with = "text")]
    max_grade: String,
    #[serde(deserialize_with = "text")]
    weights_total: String,
}

/// Agents send 88 as often as "88".
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    match Value::deserialize(d)? {
        Value::String(s) => Ok(s),
        // Without an exponent.
        Value::Number(n) => Ok(n.as_f64().map_or_else(|| n.to_string(), |v| v.to_string())),
        Value::Null => Ok(String::new()),
        _ => Err(serde::de::Error::custom(
            "every parameter must be a number or text; categories is text with one \"name, score, weight\" per line",
        )),
    }
}

fn run(a: Args) -> Result<core::Grade, SkillError> {
    core::calculate(&core::Input {
        current: &a.current,
        final_weight: &a.final_weight,
        target: &a.target,
        categories: &a.categories,
        final_points: &a.final_points,
        max_grade: &a.max_grade,
        weights_total: &a.weights_total,
    })
    .map_err(SkillError::InvalidArgs)
}

const CURRENT: &str = "The course grade so far, without the final exam: 88, \"88%\" or points like \"352/400\". Needs final_weight. Ignored, with a note, if categories is given. A gradebook that already counts the final as 0 shows a grade that is too low here. How grades are read, here and in target and categories: a plain number is a percentage, or a grade on the scale of max_grade. Numbers below 1 are read as parts of 1 if no grade is above 1 (0.88 is 88%, with a note); next to larger grades they are an error. If no plain grade is above 20, max_grade is required, because the scale may end at 4, 10 or 20. Above 100% counts as extra credit, with a note; more than twice the highest grade is an error. Letter grades are an error, because schools set different percentages for them. \"87,5\" is read as 87.5 with a note; \"1,500\" alone is an error. At most 9 digits before and after the decimal point.";
const FINAL_WEIGHT: &str = "How much the final exam counts, in percent of the course grade: 25, \"25%\" or 0.25 all mean 25%. A number below 1 without a % sign is read as a part of 1, with a note; \"0.25%\" is a quarter of a percent. 1 alone is an error: write \"1%\" or \"100%\". In a course counted in points, give the points of the final and of the whole course, final included: \"100/500\" is 20%. Above 0% and at most 100%.";
const TARGET: &str = "The course grade to finish with: 90, \"90%\" or points like \"450/500\", read in the same way as current. Without it, the result shows the current, best and worst possible grade only. It is compared exactly, without rounding: if the school rounds 89.5 up to 90, enter 89.5.";
const CATEGORIES: &str = "Instead of current and final_weight (which are ignored if this is given): the parts of the course, one per line or separated by semicolons, each with a name, the score and the weight in percent: \"Homework, 92, 20%; Quizzes, 45/50, 10%; Midterm, 78, 30%; Final, -, 40%\". Write - for a score that is not graded yet, and 0 for missing work that counts as zero. \"Homework (20%): 92\", spreadsheet columns and tables with | work too. The score comes before the weight, unless a first line such as \"Name, Weight, Score\" says otherwise; if the numbers look swapped, you get an error that asks for that line. Without any weights, scores like \"45/50\" count by their points possible, and \"-/100\" is not graded yet. Weights like 0.2 that add up to at most 1 are read as parts of 1. If the weights add up to less than 100%, the rest is treated as not graded yet, with a note; if they miss 100% by at most 0.1%, they are scaled; more than that above 100% is an error. Plain weights of 5 or less need a % sign or weights_total. Use a decimal point and a space after each comma between numbers. At most 200 lines and 20000 characters.";
const FINAL_POINTS: &str = "Optional. The points possible on the final exam, to get the needed score in points as well: with 80, a needed 96% is 76.8 of 80 points. With categories it works only if exactly one thing is not graded yet. From 1 to 100000.";
const MAX_GRADE: &str = "Optional. The highest grade of the scale, for example 4, 10 or 20. Without it, grades are percentages. The lowest grade is taken as 0, and higher must be better, so the German 1 to 6 scale does not work. With a scale other than 100, percentages and points are converted in proportion, with a note. From 1 to 1000.";
const WEIGHTS_TOTAL: &str = "Optional, only for categories. What the weights of the whole course add up to, if they are not percentages: 500 for a course of 500 points, 10 for 10 credits. Weights must then have no % sign, and what is missing from the total is treated as not graded yet. From 1 to 1000000.";

fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None)
        .param(Param::string("categories").describe(CATEGORIES))
        .param(Param::string("current").describe(CURRENT))
        .param(Param::string("final_weight").describe(FINAL_WEIGHT))
        .param(Param::string("target").describe(TARGET))
        .param(Param::number("final_points").min(1.0).max(f64::from(core::MAX_POINTS)).describe(FINAL_POINTS))
        .param(Param::number("weights_total").min(1.0).max(f64::from(core::MAX_WEIGHTS_TOTAL)).describe(WEIGHTS_TOTAL))
        .param(Param::number("max_grade").min(1.0).max(f64::from(core::MAX_GRADE_LIMIT)).describe(MAX_GRADE))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct GradeCalc;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/grade-calc",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Find the final exam score you need, or your course grade from weighted categories",
    skill(
        description = "Work out the score needed on a final exam to finish a course with a target grade, or the current course grade from weighted categories with the best and worst grade still possible. Two ways to use it: give current, final_weight and target; or give categories (scores with weights, - for what is not graded yet), with target if wanted. Returns text (the answer in a sentence), needed (the score needed on the final or on average on everything ungraded, rounded up to 2 decimals so that it reaches the target; above max_grade it is not reachable without extra credit, 0 or below means the target is already safe), status (reachable, not_reachable, already_reached, or reached or missed if everything is graded), needed_points if the points are known, current_grade (graded work only, null if there is none), best_possible and worst_possible (full marks or 0 on everything ungraded), calculation, categories, what_if (course grade for typical scores on the ungraded part) and notes. Grades are percentages unless max_grade is set. Read the notes: they say how unclear input was read and what was assumed about weights that do not add up to 100%. It does not convert letter grades, drop the lowest score or apply a school's rounding. For a GPA use grade-to-gpa-parser.",
        parameters = schema_json()
    ),
)]
impl GradeCalc {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "grade-calc", run) {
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
                "current": { "type": "string", "description": CURRENT },
                "final_weight": { "type": "string", "description": FINAL_WEIGHT },
                "target": { "type": "string", "description": TARGET },
                "final_points": { "type": "number", "minimum": 1, "maximum": 100000, "description": FINAL_POINTS },
                "categories": { "type": "string", "description": CATEGORIES },
                "weights_total": { "type": "number", "minimum": 1, "maximum": 1000000, "description": WEIGHTS_TOTAL },
                "max_grade": { "type": "number", "minimum": 1, "maximum": 1000, "description": MAX_GRADE }
            },
            "additionalProperties": false
        });
        let mut derived: Value = serde_json::from_str(&schema_json()).unwrap();
        // Nothing is required on its own: core asks for what is missing.
        let required = derived.as_object_mut().unwrap().remove("required");
        assert!(required.is_none() || required == Some(json!([])));
        assert_eq!(derived, authored, "no LLM-facing chat-schema drift");
    }

    fn call(args: Value) -> Result<Value, String> {
        let bytes = run_skill(args.to_string().as_bytes(), "grade-calc", run).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        Ok(v["result"].clone())
    }

    // RogerHub's final grade calculator says 96 for the same input.
    #[test]
    fn response_shape() {
        let result = call(json!({ "current": 88, "final_weight": 0.25, "target": "90%", "final_points": 80 })).unwrap();
        assert_eq!(
            result,
            json!({
                "text": "You need at least 96% on the final to finish with 90%. That is 76.8 of 80 points, so 77 if only whole points are given.",
                "needed": 96.0, "needed_points": 76.8, "status": "reachable", "target": 90.0,
                "current_grade": 88.0, "worst_possible": 66.0, "best_possible": 91.0, "max_grade": 100.0,
                "graded_weight_percent": 75.0, "ungraded_weight_percent": 25.0,
                "calculation": ["Needed: (90 − 88 × 75%) ÷ 25% = (90 − 66) ÷ 25% = 96"],
                "what_if": [
                    { "score": 100.0, "course_grade": 91.0 }, { "score": 90.0, "course_grade": 88.5 },
                    { "score": 80.0, "course_grade": 86.0 }, { "score": 70.0, "course_grade": 83.5 },
                    { "score": 60.0, "course_grade": 81.0 }, { "score": 50.0, "course_grade": 78.5 },
                    { "score": 0.0, "course_grade": 66.0 }
                ],
                "notes": ["The weight 0.25 was read as 25%. Write 0.25% if you mean less than 1%."]
            })
        );
    }

    /// What the descriptions promise is what core does.
    #[test]
    fn descriptions_are_true() {
        let example = "Homework, 92, 20%; Quizzes, 45/50, 10%; Midterm, 78, 30%; Final, -, 40%";
        assert!(CATEGORIES.contains(example));
        // By hand: 18.4 + 9 + 23.4 = 50.8.
        let g = call(json!({ "categories": example, "target": 85 })).unwrap();
        assert_eq!((&g["worst_possible"], &g["best_possible"], &g["needed"]), (&json!(50.8), &json!(90.8), &json!(85.5)));
        assert_eq!(g["categories"][3], json!({ "name": "Final", "graded": false, "weight_percent": 40.0, "adds": 0.0 }));
        assert_eq!(call(json!({ "current": "352/400", "final_weight": "100/500", "target": "450/500" })).unwrap()["needed"], 98.0);
        assert!(call(json!({ "current": 15, "final_weight": 25, "target": 20 })).unwrap_err().contains("max_grade"));
        assert!(call(json!({ "current": 15, "final_weight": 25, "target": 21 })).is_ok());
        assert!(call(json!({ "current": 200, "final_weight": 25, "target": 90 })).is_ok());
        assert!(call(json!({ "current": 200.1, "final_weight": 25, "target": 90 })).is_err());
        assert!(call(json!({ "categories": "A, 90, 50.05; B, 80, 50.05" })).is_ok());
        assert!(call(json!({ "categories": "A, 90, 50.1; B, 80, 50.1" })).is_err());
        assert!(call(json!({ "categories": "A, 90, 5; B, 80, 5" })).unwrap_err().contains("weights_total"));
        assert!(CATEGORIES.contains(&format!("At most {} lines and {} characters", core::MAX_ROWS, core::MAX_CHARS)));
    }

    #[test]
    fn wrong_types_and_missing_fields() {
        assert!(call(json!({})).unwrap_err().contains("Enter the current grade"));
        assert!(call(json!({ "current": 88, "final_weight": 25, "goal": 90 })).unwrap_err().contains("unknown field `goal`"));
        assert!(call(json!({ "categories": [["HW", 90, 30]] })).unwrap_err().contains("categories is text"));
        assert!(call(json!({ "current": 88, "final_weight": 25, "target": null, "max_grade": "" })).is_ok());
        assert!(call(json!({ "current": 88, "final_weight": 25, "final_points": "1000000" })).unwrap_err().contains("from 1 to 100000"));
        assert!(call(json!({ "current": 1e300, "final_weight": 25 })).unwrap_err().contains("too long"));
    }
}
