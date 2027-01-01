//! Open Location Code in exact integers. Angles are whole ticks, and every edge of every cell is
//! a whole number of ticks, so there is no rounding at the edges.

/// Ticks in one degree: seconds of arc with 20 decimals. Divisible by the smallest cells
/// (1/25,000,000° and 1/8,192,000°) and their halves.
pub const DEG: i128 = 3600 * 10i128.pow(20);
const ALPHABET: &[u8; 20] = b"23456789CFGHJMPQRVWX";
/// Digits after the 15th are allowed and ignored, as in the reference implementation.
pub const MAX_DIGITS: usize = 15;
const PAIR_DIGITS: usize = 10;
/// Digits before the plus sign in a full code.
const BEFORE_PLUS: usize = 8;

fn value(c: char) -> Option<i128> {
    ALPHABET.iter().position(|a| *a as char == c.to_ascii_uppercase()).map(|i| i as i128)
}

pub fn is_digit(c: char) -> bool {
    value(c).is_some()
}

/// The south-west corner (north and east positive) and the size, in ticks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub south: i128,
    pub west: i128,
    pub height: i128,
    pub width: i128,
}

impl Cell {
    pub fn center(&self) -> (i128, i128) {
        (self.south + self.height / 2, self.west + self.width / 2)
    }
}

/// Height and width of a cell with this many digits.
fn cell_size(digits: usize) -> (i128, i128) {
    if digits <= PAIR_DIGITS {
        let side = 20 * DEG / 20i128.pow(digits as u32 / 2 - 1);
        return (side, side);
    }
    let grid = (digits - PAIR_DIGITS) as u32;
    (DEG / 8000 / 5i128.pow(grid), DEG / 8000 / 4i128.pow(grid))
}

/// Latitude is clipped and longitude wrapped, as the specification says. Only the digits,
/// without padding and plus sign.
fn encode_digits(lat: i128, lon: i128, digits: usize) -> String {
    let y = (lat + 90 * DEG).clamp(0, 180 * DEG - 1);
    let x = (lon + 180 * DEG).rem_euclid(360 * DEG);
    let mut out = String::new();
    for pair in 1..=digits.min(PAIR_DIGITS) / 2 {
        let (side, _) = cell_size(2 * pair);
        out.push(ALPHABET[(y / side % 20) as usize] as char);
        out.push(ALPHABET[(x / side % 20) as usize] as char);
    }
    for n in PAIR_DIGITS + 1..=digits {
        let (height, width) = cell_size(n);
        out.push(ALPHABET[(y / height % 5 * 4 + x / width % 4) as usize] as char);
    }
    out
}

/// The digits with padding and plus sign.
fn write(digits: &str) -> String {
    let (before, after) = digits.split_at(digits.len().min(BEFORE_PLUS));
    format!("{before:0<8}+{after}")
}

pub fn encode(lat: i128, lon: i128, digits: usize) -> String {
    write(&encode_digits(lat, lon, digits))
}

/// A valid code: upper case, without plus sign and padding, at most 15 digits.
#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    /// How many digits are missing at the start; 0 for a full code.
    pub missing: usize,
    padded: bool,
    /// Digits after the 15th that were left out.
    pub extra: usize,
}

impl Code {
    /// `text` has a plus sign and no spaces. The error completes "<text> is not a valid Plus Code: ".
    pub fn parse(text: &str) -> Result<Code, String> {
        if let Some(c) = text.chars().find(|c| !is_digit(*c) && !matches!(c, '+' | '0')) {
            return Err(format!("it contains {c:?}. Codes only use 2 to 9 and the letters C F G H J M P Q R V W X, so check for a mistyped character"));
        }
        let (before, after) = text.split_once('+').ok_or("it has no +")?;
        if after.contains('+') {
            return Err("it has more than one +".into());
        }
        if before.is_empty() && after.is_empty() {
            return Err("it has no digits".into());
        }
        if before.len() > BEFORE_PLUS || before.len() % 2 == 1 {
            return Err(format!("it has {} characters before the +. A full code has 8, a short code 0, 2, 4 or 6", before.len()));
        }
        if after.len() == 1 {
            return Err("it has only one character after the +. There must be none, or at least two".into());
        }
        let digits = before.trim_end_matches('0');
        let padded = digits.len() < before.len();
        if digits.contains('0') || after.contains('0') || padded && (before.len() < BEFORE_PLUS || !after.is_empty() || digits.is_empty() || digits.len() % 2 == 1) {
            return Err("0 is only used to fill up a code of 2, 4 or 6 digits to eight characters before the +, such as 8FVC0000+. If a letter O was meant, codes have no O either".into());
        }
        let missing = BEFORE_PLUS - before.len();
        let all = format!("{digits}{after}").to_ascii_uppercase();
        let keep = all.len().min(MAX_DIGITS - missing);
        let code = Code { digits: all[..keep].to_string(), missing, padded, extra: all.len() - keep };
        if missing == 0 {
            let mut first = code.digits.chars();
            if first.next().and_then(value) > Some(8) {
                return Err("the first character would be north of the North Pole. In a full code it is 2 to 9 or C".into());
            }
            if first.next().and_then(value) > Some(17) {
                return Err("the second character would be east of 180°. In a full code it is not W or X".into());
            }
        }
        Ok(code)
    }

    pub fn is_full(&self) -> bool {
        self.missing == 0
    }

    /// As people write it.
    pub fn text(&self) -> String {
        if self.is_full() {
            return write(&self.digits);
        }
        let (before, after) = self.digits.split_at(BEFORE_PLUS - self.missing);
        format!("{before}+{after}")
    }

    /// Of a full code.
    pub fn cell(&self) -> Cell {
        let (height, width) = cell_size(self.digits.len());
        let (mut south, mut west) = (-90 * DEG, -180 * DEG);
        for (i, v) in self.digits.chars().filter_map(value).enumerate() {
            let (h, w) = cell_size(if i < PAIR_DIGITS { i / 2 * 2 + 2 } else { i + 1 });
            match (i < PAIR_DIGITS, i % 2) {
                (true, 0) => south += v * h,
                (true, _) => west += v * w,
                _ => {
                    south += v / 4 * h;
                    west += v % 4 * w;
                }
            }
        }
        Cell { south, west, height, width }
    }

    /// The full code nearest to the reference point that ends in this short code.
    pub fn recover(&self, lat: i128, lon: i128) -> Code {
        if self.is_full() {
            return self.clone();
        }
        let lon = (lon + 180 * DEG).rem_euclid(360 * DEG) - 180 * DEG;
        let prefix = &encode_digits(lat, lon, PAIR_DIGITS)[..self.missing];
        let full = |digits| Code { digits, missing: 0, padded: false, extra: self.extra };
        let (mut y, mut x) = full(format!("{prefix}{}", self.digits)).cell().center();
        let (step, _) = cell_size(self.missing);
        if y > lat + step / 2 && y - step >= -90 * DEG {
            y -= step;
        } else if y < lat - step / 2 && y + step <= 90 * DEG {
            y += step;
        }
        if x > lon + step / 2 {
            x -= step;
        } else if x < lon - step / 2 {
            x += step;
        }
        full(encode_digits(y, x, self.missing + self.digits.len()))
    }

    /// The short codes that a point this near to the cell allows, longest first. The reference
    /// implementation gives the last one. As there, the distance is at most 0.3 of the cell that
    /// is left out, so that a slightly different reference point still finds the code.
    pub fn shorten(&self, lat: i128, lon: i128) -> Vec<Code> {
        if !self.is_full() || self.padded {
            return Vec::new();
        }
        let (y, x) = self.cell().center();
        let east = (x - lon).rem_euclid(360 * DEG);
        let distance = (y - lat).abs().max(east.min(360 * DEG - east));
        [4, 6, 8]
            .into_iter()
            .filter(|missing| self.digits.len() > *missing && distance * 10 < cell_size(*missing).0 * 3)
            .map(|missing| Code { digits: self.digits[missing..].to_string(), missing, padded: false, extra: 0 })
            .filter(|short| short.recover(lat, lon).digits == self.digits)
            .collect()
    }
}

/// How far from the reference point the center of a short code can be, in ticks.
pub fn reach(missing: usize) -> i128 {
    cell_size(missing).0 / 2
}
