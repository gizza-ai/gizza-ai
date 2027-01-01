//! The published tables. Each one names where it was copied from.
use crate::dec::Dec;

/// EIA-198 two-character code: the letter and its value × 10. Copied from Vishay Vitramon,
/// "Marking Options", document 45028 (09-Nov-2020), and equal to KEMET CC103_AUTO (7/6/2016),
/// page 288. The digit is a power of ten; 9 means × 0.1. Vishay's table stops at 7. KEMET's goes on
/// to 8, with eight zeros: page 287 explains "KA8" as 100 µF. DigiKey's table of EIA-198 agrees
/// (forum.digikey.com/t/30122: 8 is 100,000,000 and 9 is 0.1). So 8 is not × 0.01 here.
pub const EIA: [(char, u8); 33] = [
    ('A', 10), ('B', 11), ('C', 12), ('D', 13), ('E', 15), ('F', 16), ('G', 18), ('H', 20), ('J', 22), ('K', 24), ('L', 27),
    ('M', 30), ('N', 33), ('P', 36), ('Q', 39), ('R', 43), ('S', 47), ('T', 51), ('U', 56), ('V', 62), ('W', 68), ('X', 75),
    ('Y', 82), ('Z', 91), ('a', 25), ('b', 35), ('d', 40), ('e', 45), ('f', 50), ('m', 60), ('n', 70), ('t', 80), ('y', 90),
];

pub fn eia(letter: char) -> Option<u8> {
    EIA.iter().find(|(l, _)| *l == letter).map(|(_, v)| *v)
}

/// The E24 series of IEC 60063, × 10.
pub const E24: [u8; 24] = [10, 11, 12, 13, 15, 16, 18, 20, 22, 24, 27, 30, 33, 36, 39, 43, 47, 51, 56, 62, 68, 75, 82, 91];

pub const MURATA: &str = "Murata, chip MLCC part numbering";
pub const NICHICON: &str = "Nichicon, CAT.8100M";

/// Rated voltage codes: code, volts × 100, source.
///
/// The ceramic codes are those of Murata, "Part Numbering" for chip multilayer ceramic capacitors,
/// page 4, item 5 (pim.murata.com, SMD-EN_PDF_CERAMICCAPACITORSMD). Codes that Murata does not
/// list are from Nichicon, "Type numbering system", CAT.8100M (e-partnumbering-1.pdf). Where both
/// list a code they agree.
pub const VOLTAGES: [(&str, u32, &str); 33] = [
    ("0D", 200, MURATA), ("0E", 250, MURATA), ("0G", 400, MURATA), ("0L", 550, NICHICON), ("0J", 630, MURATA),
    ("1A", 1000, MURATA), ("1C", 1600, MURATA), ("1D", 2000, NICHICON), ("1E", 2500, MURATA), ("1V", 3500, NICHICON),
    ("1H", 5000, MURATA), ("1J", 6300, MURATA), ("1K", 8000, MURATA), ("2A", 10000, MURATA), ("2Q", 11000, NICHICON),
    ("2B", 12500, NICHICON), ("2C", 16000, NICHICON), ("2Z", 18000, NICHICON), ("2D", 20000, MURATA), ("2P", 22000, NICHICON),
    ("2E", 25000, MURATA), ("2F", 31500, NICHICON), ("2V", 35000, NICHICON), ("2G", 40000, NICHICON), ("2W", 45000, MURATA),
    ("2H", 50000, MURATA), ("2L", 55000, NICHICON), ("2X", 60000, NICHICON), ("2J", 63000, MURATA), ("3A", 100000, MURATA),
    ("3B", 125000, MURATA), ("3D", 200000, MURATA), ("3F", 315000, MURATA),
];

pub fn voltage(code: &str) -> Option<(Dec, &'static str)> {
    let code = code.to_ascii_uppercase();
    VOLTAGES.iter().find(|(c, _, _)| *c == code).map(|(_, v, s)| (Dec::new(u128::from(*v), -2), *s))
}

/// Voltages that are printed without a V after the tolerance letter, as in 104K250.
pub const USUAL_VOLTS: [u32; 31] = [
    16, 25, 35, 40, 50, 63, 80, 100, 125, 160, 200, 250, 275, 300, 305, 310, 350, 400, 440, 450, 500, 600, 630, 800, 1000, 1200, 1250, 1600,
    2000, 3000, 4000,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// Percent below and above.
    Percent(Dec, Dec),
    /// Picofarads below and above.
    Pico(Dec),
}

/// Tolerance letters of IEC 60062, tables 12 to 14, as reproduced in Wikipedia, "RKM code".
/// Below 10 pF the letters B, C, D, F and G are picofarads. W is from the Murata document.
pub fn tolerance(letter: char, pf: Dec) -> Option<Size> {
    let small = pf.order() < 1;
    let d = |m, e| Dec::new(m, e);
    let same = |m, e| Size::Percent(d(m, e), d(m, e));
    Some(match letter {
        'B' if small => Size::Pico(d(1, -1)),
        'C' if small => Size::Pico(d(25, -2)),
        'D' if small => Size::Pico(d(5, -1)),
        'F' if small => Size::Pico(d(1, 0)),
        'G' if small => Size::Pico(d(2, 0)),
        'W' if small => Size::Pico(d(5, -2)),
        'B' => same(1, -1),
        'C' => same(25, -2),
        'D' => same(5, -1),
        'F' => same(1, 0),
        'G' => same(2, 0),
        'H' => same(3, 0),
        'J' => same(5, 0),
        'K' => same(10, 0),
        'M' => same(20, 0),
        'N' => same(30, 0),
        'Q' => Size::Percent(d(10, 0), d(30, 0)),
        'S' => Size::Percent(d(20, 0), d(50, 0)),
        'T' => Size::Percent(d(10, 0), d(50, 0)),
        'Z' => Size::Percent(d(20, 0), d(80, 0)),
        _ => return None,
    })
}

pub const LETTERS: [char; 15] = ['B', 'C', 'D', 'F', 'G', 'H', 'J', 'K', 'M', 'N', 'Q', 'S', 'T', 'W', 'Z'];

/// Temperature characteristics are only named, not explained.
pub fn is_dielectric(text: &str) -> bool {
    let up = text.to_ascii_uppercase();
    if ["C0G", "COG", "NP0", "NPO", "U2J"].contains(&up.as_str()) {
        return true;
    }
    let c: Vec<char> = up.chars().collect();
    c.len() == 3 && "XYZ".contains(c[0]) && "245678".contains(c[1]) && "ACDEFLPRSTUV".contains(c[2])
}
