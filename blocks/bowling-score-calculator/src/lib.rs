//! gizza-ai/bowling-score-calculator: the score of ten-pin bowling games, frame by frame.
//! Thin wrapper: the chat schema is single-sourced from descriptor(); the logic lives in core.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code, unused_imports))]
use gizza_ai_block_utils::{run_skill, Input, Param, SkillError, ToolDescriptor};
use gizza_ai_bowling_score_calculator_core as core;
use serde::{Deserialize, Serialize};
use wafer_sdk::*;

// The schema says additionalProperties: false; without this serde would ignore them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    #[serde(default)]
    games: String,
}

#[derive(Serialize)]
struct Resp {
    summary: String,
    games: Vec<Game>,
    notes: Vec<String>,
}

#[derive(Serialize)]
struct Game {
    line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    rolls: String,
    finished: bool,
    /// Only for a finished game; the next four only for an unfinished one.
    #[serde(skip_serializing_if = "Option::is_none")]
    final_score: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    score_so_far: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    highest_possible: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lowest_possible: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_roll: Option<NextRoll>,
    waiting_for_bonus: Vec<Waiting>,
    frames: Vec<Frame>,
}

#[derive(Serialize)]
struct NextRoll {
    frame: usize,
    roll: usize,
    pins_standing: u8,
}

#[derive(Serialize)]
struct Waiting {
    frame: usize,
    rolls_needed: usize,
}

#[derive(Serialize)]
struct Frame {
    frame: usize,
    rolls: String,
    pins: Vec<u32>,
    working: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    points: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    running_total: Option<u32>,
}

fn game(g: core::Game) -> Game {
    let waiting_for_bonus = g.waiting().into_iter().map(|(frame, rolls_needed)| Waiting { frame, rolls_needed }).collect();
    let open = g.open.as_ref();
    Game {
        line: g.line,
        finished: open.is_none(),
        final_score: open.is_none().then_some(g.score),
        score_so_far: open.map(|_| g.score),
        highest_possible: open.map(|o| o.highest),
        lowest_possible: open.map(|o| o.lowest),
        next_roll: open.map(|o| NextRoll { frame: o.next_frame, roll: o.next_roll, pins_standing: o.standing }),
        waiting_for_bonus,
        frames: g
            .frames
            .into_iter()
            .map(|f| Frame { frame: f.frame, rolls: f.rolls, pins: f.pins.into_iter().map(u32::from).collect(), working: f.working, points: f.points, running_total: f.total })
            .collect(),
        name: g.name,
        rolls: g.rolls,
    }
}

fn run(a: Args) -> Result<Resp, SkillError> {
    let sheet = core::score(&a.games).map_err(SkillError::InvalidArgs)?;
    Ok(Resp { summary: sheet.summary(), games: sheet.games.into_iter().map(game).collect(), notes: sheet.notes })
}

const GAMES: &str = "The rolls of one ten-pin game on each line, from the first frame on, in one of two notations. Symbols: X strike, / spare (the rest of the pins, never a first roll), - or G or 0 no pins, F foul (counts 0), 1 to 9 pins, for example \"X 7/ 9- X -8 8/ -6 X X X81\". Pin counts: each roll as a number from 0 to 10, for example \"10 7 3 9 0\"; 0 and then 10 is a spare. Split frames or rolls with spaces, commas or |, or write symbols without any separator. Write both rolls of a frame, also a miss: \"9-\", not \"9\". Groups must be whole frames: \"3 45\" is refused. Do not mix the notations: \"10\" next to symbols or groups such as 45 is refused, because it can be a strike or 1 and 0; write X or 1-. Stop anywhere for an unfinished game. The tenth frame has up to three rolls. A name of at most 40 characters with a colon can go in front: \"Anna: X 7/ 9-\". Put several games on several lines, not one frame on each line. At most 50 games and 10,000 characters. Refused: more pins than are standing, rolls after the end of the game, frame numbers, split marks and other text. Leave out total scores: 167 on its own is refused, and 45 after the rolls is read as two more rolls.";

/// Single source for the chat schema and the CLI.
fn descriptor() -> ToolDescriptor {
    ToolDescriptor::new(Input::None).param(Param::string("games").required().describe(GAMES))
}

fn schema_json() -> String {
    descriptor().to_schema_json()
}

#[cfg(target_arch = "wasm32")]
struct Tool;

#[cfg(target_arch = "wasm32")]
#[wafer_block(
    name = "gizza-ai/bowling-score-calculator",
    version = "0.1.0",
    interface = "handler@v1",
    summary = "Score ten-pin bowling games frame by frame from the rolls, with the highest score still possible for an unfinished game.",
    skill(
        description = "Scores ten-pin bowling games from their rolls with the traditional rules (USBC): a strike is 10 plus the next two rolls, a spare 10 plus the next roll, and the tenth frame has up to three rolls without a further bonus. Gives the points, the working and the running total of each frame, and the final score. Example: games=\"X 7/ 9- X -8 8/ -6 X X X81\" gives 167. Example: games=\"10 7 3 9 0\" (pins of each roll) gives 48 so far and 258 as the highest possible score. For an unfinished game: score_so_far counts only the frames that have all their rolls, as on a score sheet; waiting_for_bonus lists strikes and spares that need more rolls; highest_possible is the final score if every further roll takes all standing pins, lowest_possible if none does. Show the notes: they say how unclear input was read. Not for candlepin, duckpin or five-pin bowling, current-frame scoring, handicaps or averages.",
        parameters = schema_json()
    ),
)]
impl Tool {
    fn handle(_msg: Message, body: Vec<u8>) -> GuestResult {
        match run_skill(&body, "bowling-score-calculator", run) {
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
        assert_eq!(schema["required"], json!(["games"]));
        assert_eq!(schema["properties"].as_object().unwrap().len(), 1);
        assert_eq!(schema["properties"]["games"]["description"], json!(GAMES));
    }

    // The page form reads manifest.json, which scripts/sync-tool-manifest.py copies from the built
    // CLI. An old CLI, or a text changed after the sync, leaves old texts there.
    #[test]
    fn manifest_is_in_sync() {
        let manifest: Value = serde_json::from_str(include_str!("../manifest.json")).unwrap();
        let schema: Value = serde_json::from_str(&schema_json()).unwrap();
        assert_eq!(manifest["tool"]["parameters"], schema, "run quick.sh, then sync-tool-manifest.py");
        // The attribute exists only in the WASM build, so its texts are compared as source.
        for (key, text) in [("description", &manifest["tool"]["description"]), ("summary", &manifest["summary"])] {
            assert!(include_str!("lib.rs").contains(&format!("{key} = {text},")), "{key} in manifest.json is not the one in src/lib.rs");
        }
        assert!(include_str!("../wafer.toml").contains(&format!("\nsummary = {}\n", manifest["summary"])));
    }

    // The examples in the descriptions. 167 comes from the task, the rest is added up by hand.
    #[test]
    fn described_examples() {
        let r = call(json!({ "games": "X 7/ 9- X -8 8/ -6 X X X81" })).unwrap();
        let g = &r["games"][0];
        assert_eq!((&r["summary"], &g["finished"], &g["final_score"]), (&json!("Final score 167"), &json!(true), &json!(167)));
        assert!(g.get("score_so_far").is_none() && g.get("highest_possible").is_none() && g.get("name").is_none());
        assert_eq!(g["frames"][9], json!({ "frame": 10, "rolls": "X81", "pins": [10, 8, 1], "working": "10 + 8 + 1 = 19", "points": 19, "running_total": 167 }));

        // 20 + 19 + 9, then seven strikes in the frames that are left: 48 + 7 × 30 = 258.
        let r = call(json!({ "games": "10 7 3 9 0" })).unwrap();
        let g = &r["games"][0];
        assert_eq!((&g["score_so_far"], &g["highest_possible"], &g["lowest_possible"], &g["waiting_for_bonus"]), (&json!(48), &json!(258), &json!(48), &json!([])));
        assert_eq!(g["next_roll"], json!({ "frame": 4, "roll": 1, "pins_standing": 10 }));
        assert!(g.get("final_score").is_none());

        let r = call(json!({ "games": "Anna: X 7/ 9-\nBen: X" })).unwrap();
        assert_eq!((&r["games"][0]["name"], &r["games"][1]["line"]), (&json!("Anna"), &json!(2)));
        assert_eq!(r["games"][1]["waiting_for_bonus"], json!([{ "frame": 1, "rolls_needed": 2 }]));
        assert_eq!(r["games"][1]["frames"][0], json!({ "frame": 1, "rolls": "X", "pins": [10], "working": "10 + ? + ?" }));
    }

    #[test]
    fn errors() {
        for (body, message) in [
            (json!({}), "There is no game to score"),
            (json!({ "games": "3 45" }), "only one roll, 3"),
            (json!({ "games": "X 10 9-" }), "is unclear"),
            (json!({ "games": "X 95" }), "Frame 2: 5 pins after 9"),
            (json!({ "rolls": "X" }), "unknown field `rolls`"),
        ] {
            let error = call(body.clone()).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
    }
}
