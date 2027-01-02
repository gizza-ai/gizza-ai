//! Geohash cells in exact integer arithmetic, so a point on an edge lands in the right cell.

pub const ALPHABET: &[u8; 32] = b"0123456789bcdefghjkmnpqrstuvwxyz";
pub const MAX_LENGTH: usize = 12;
/// Ticks per degree. One second of arc has 24 decimals, and the edges of every cell up to
/// 12 characters are whole numbers of ticks.
pub const DEG: i128 = 3600 * 10i128.pow(24);

/// The directions of `Cell::neighbor`, clockwise from north: name, rows up, columns right.
pub const DIRECTIONS: [(&str, i64, i64); 8] =
    [("N", 1, 0), ("NE", 1, 1), ("E", 0, 1), ("SE", -1, 1), ("S", -1, 0), ("SW", -1, -1), ("W", 0, -1), ("NW", 1, -1)];

/// The value of a character, upper or lower case.
pub fn digit(c: char) -> Option<usize> {
    let c = u8::try_from(c).ok()?.to_ascii_lowercase();
    ALPHABET.iter().position(|a| *a == c)
}

/// A cell by its row from the south pole and its column from 180° west.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub row: i64,
    pub column: i64,
    /// Characters, 1 to `MAX_LENGTH`.
    pub length: usize,
}

/// Bits of latitude and of longitude. Longitude comes first, so it has the odd one.
fn bits(length: usize) -> (u32, u32) {
    let all = 5 * length as u32;
    (all / 2, all - all / 2)
}

impl Cell {
    /// The point in ticks: latitude -90 to 90, longitude -180 to 180 degrees.
    /// A point on an edge belongs to the cell north and east of it. 90° north has no such
    /// cell and goes to the one below; 180° east is 180° west.
    pub fn at(lat: i128, lon: i128, length: usize) -> Cell {
        let (rows, columns) = bits(length);
        let row = (lat + 90 * DEG) / (180 * DEG >> rows);
        let column = (lon + 180 * DEG) / (360 * DEG >> columns);
        Cell { row: (row as i64).min((1 << rows) - 1), column: column as i64 % (1 << columns), length }
    }

    /// None if a character is not in the alphabet or the length is not 1 to 12.
    pub fn parse(text: &str) -> Option<Cell> {
        let digits: Option<Vec<usize>> = text.chars().map(digit).collect();
        let digits = digits.filter(|d| (1..=MAX_LENGTH).contains(&d.len()))?;
        let (mut row, mut column) = (0, 0);
        for i in 0..5 * digits.len() {
            let bit = (digits[i / 5] >> (4 - i % 5) & 1) as i64;
            if i % 2 == 0 {
                column = column * 2 + bit;
            } else {
                row = row * 2 + bit;
            }
        }
        Some(Cell { row, column, length: digits.len() })
    }

    pub fn text(&self) -> String {
        let (mut rows, mut columns) = bits(self.length);
        let mut value = 0;
        let mut out = String::with_capacity(self.length);
        for i in 0..5 * self.length {
            let (number, left) = if i % 2 == 0 { (self.column, &mut columns) } else { (self.row, &mut rows) };
            *left -= 1;
            value = value * 2 + (number >> *left & 1) as usize;
            if i % 5 == 4 {
                out.push(ALPHABET[value] as char);
                value = 0;
            }
        }
        out
    }

    /// Height and width in ticks.
    pub fn size(&self) -> (i128, i128) {
        let (rows, columns) = bits(self.length);
        (180 * DEG >> rows, 360 * DEG >> columns)
    }

    /// The south and west edges in ticks.
    pub fn south_west(&self) -> (i128, i128) {
        let (height, width) = self.size();
        (i128::from(self.row) * height - 90 * DEG, i128::from(self.column) * width - 180 * DEG)
    }

    /// Wraps at 180°. None beyond a pole.
    pub fn neighbor(&self, up: i64, right: i64) -> Option<Cell> {
        let (rows, columns) = bits(self.length);
        let row = self.row + up;
        (0..1 << rows).contains(&row).then(|| Cell { row, column: (self.column + right).rem_euclid(1 << columns), length: self.length })
    }
}

/// WGS84: equatorial radius in meters and first eccentricity squared.
const RADIUS: f64 = 6_378_137.0;
const E2: f64 = 0.006_694_379_990_141_32;

/// Meters from south to north between two latitudes in degrees, on the WGS84 ellipsoid.
pub fn north_south(south: f64, north: f64) -> f64 {
    let curvature = |lat: f64| RADIUS * (1.0 - E2) / (1.0 - E2 * lat.to_radians().sin().powi(2)).powf(1.5);
    // Simpson's rule; 16 steps are far more exact than the three digits that are shown.
    let step = (north - south) / 16.0;
    let sum: f64 = (0..=16).map(|i| curvature(south + step * f64::from(i)) * if i == 0 || i == 16 { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 }).sum();
    sum * step.to_radians() / 3.0
}

/// Meters along the parallel at this latitude, for a difference in longitude in degrees.
pub fn east_west(lat: f64, width: f64) -> f64 {
    let (sin, cos) = lat.to_radians().sin_cos();
    RADIUS * cos / (1.0 - E2 * sin * sin).sqrt() * width.to_radians()
}
