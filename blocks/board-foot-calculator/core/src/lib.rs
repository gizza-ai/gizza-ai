//! board-foot-calculator core: board feet, cubic metres and cost of lumber, for one board or a
//! list. Shared by the skill block and the page.
mod dimension;
mod nominal;
mod price;
mod read;
mod report;

pub use report::{Outcome, Row};

/// Longest `boards` text, in characters.
pub const MAX_CHARS: usize = 20_000;
/// Most boards (lines) in a list.
pub const MAX_BOARDS: usize = 500;
pub const MAX_QUANTITY: u32 = 100_000;
pub const MAX_WASTE: f64 = 100.0;

/// The arguments as text; an empty text is not given.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input<'a> {
    pub boards: &'a str,
    pub price: &'a str,
    pub waste_percent: &'a str,
}

/// From inches: thickness × width × length ÷ 144.
fn board_feet(thickness: f64, width: f64, length: f64) -> f64 {
    thickness * width * length / 144.0
}

/// 144 cubic inches of 0.0254 m, which is exactly 0.002359737216 m³.
const CUBIC_METRES: f64 = 0.002359737216;

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    let mut notes = Vec::new();
    let boards = read::boards(input.boards, &mut notes)?;
    let price = price::read_price(input.price, &mut notes)?;
    let waste = read::waste(input.waste_percent)?;
    notes.extend(nominal::notes(&boards));
    Ok(report::outcome(&boards, price.as_ref(), waste, notes))
}

#[cfg(test)]
mod tests;
