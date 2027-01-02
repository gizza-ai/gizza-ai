//! Scales a recipe from one baking pan to another: by area, or by volume if both depths are
//! known. 1 in = 2.54 cm.
mod amounts;
mod number;
mod pan;
mod report;
mod words;

pub use amounts::{Line, MAX_CHARS as MAX_AMOUNTS_CHARS, MAX_LINES};
pub use pan::{MAX_DEPTH_IN, MAX_SIDE_IN, MIN_DEPTH_IN, MIN_SIDE_IN};
pub use words::{MAX_CHARS as MAX_PAN_CHARS, MAX_COUNT};
use pan::Pan;
use serde::Serialize;

/// Up to this difference the recipe can be used as it is.
pub const AS_IS: f64 = 0.05;

pub struct Input<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub amounts: &'a str,
}

/// Areas and volumes are of all pans together.
#[derive(Debug, Serialize)]
pub struct PanOut {
    pub count: u32,
    pub shape: &'static str,
    /// Of one pan: `9 × 13 in`, or the diameter
    pub size: String,
    pub depth: Option<String>,
    pub area_sq_in: f64,
    pub area_sq_cm: f64,
    pub volume_cu_in: Option<f64>,
    pub volume_ml: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub text: String,
    pub factor: f64,
    /// `area` or `volume`
    pub factor_by: &'static str,
    pub factor_fraction: Option<String>,
    pub use_as_is: bool,
    pub area_factor: f64,
    pub volume_factor: Option<f64>,
    pub recipe_pan: PanOut,
    pub your_pan: PanOut,
    pub amounts: Vec<Line>,
    pub notes: Vec<String>,
}

fn rounded(value: f64, decimals: usize) -> f64 {
    // 420.375 and not the 420.37499… of the calculation
    let value = gizza_ai_number_text::plain(value, 12).parse().unwrap_or(value);
    gizza_ai_number_text::fixed(value, decimals).parse().unwrap_or(value)
}

fn pan_out(pan: &Pan) -> PanOut {
    PanOut {
        count: pan.count,
        shape: pan.shape_name(),
        size: pan.size(),
        depth: pan.depth.map(|(d, u)| format!("{} {}", number::show(d, 6), u.name())),
        area_sq_in: rounded(pan.total_area() / 6.4516, 2),
        area_sq_cm: rounded(pan.total_area(), 2),
        volume_cu_in: pan.volume().map(|v| rounded(v / 16.387064, 1)),
        volume_ml: pan.volume().map(|v| rounded(v, 0)),
    }
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    let mut notes = Vec::new();
    let from = pan::parse(input.from, "Recipe pan", &["from", "recipe pan", "recipe", "original pan", "pan"], &mut notes)?;
    let to = pan::parse(input.to, "Your pan", &["to", "your pan", "my pan", "new pan", "pan"], &mut notes)?;
    let (from_unit, to_unit) = (from.unit, to.unit);
    let from = from.finish(to_unit, "Recipe pan", &mut notes)?;
    let to = to.finish(from_unit, "Your pan", &mut notes)?;
    let area = to.total_area() / from.total_area();
    let volume = to.volume().zip(from.volume()).map(|(t, f)| t / f);
    let factor = volume.unwrap_or(area);
    let lines = amounts::scale(input.amounts, factor)?;
    let text = report::text(&from, &to, area, volume, &lines, &mut notes);
    let five = |v: f64| number::show(v, report::DIGITS).parse().unwrap_or(v);
    Ok(Outcome {
        text,
        factor: five(factor),
        factor_by: if volume.is_some() { "volume" } else { "area" },
        factor_fraction: number::handy(factor).map(|(t, _)| t),
        use_as_is: report::as_is(factor),
        area_factor: five(area),
        volume_factor: volume.map(five),
        recipe_pan: pan_out(&from),
        your_pan: pan_out(&to),
        amounts: lines.into_iter().flatten().collect(),
        notes,
    })
}

#[cfg(test)]
mod tests;
