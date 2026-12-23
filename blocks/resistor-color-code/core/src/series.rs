//! Preferred values of IEC 60063, as three-digit numbers from 100 to 988.
use crate::number::Ohms;

// Both tables are the official values listed in Wikipedia, "E series of preferred
// numbers", read on 2026-12-22. E3, E6 and E12 are every 8th, 4th and 2nd value of
// E24; E48 and E96 are every 4th and 2nd value of E192.
const E24: [u16; 24] = [
    100, 110, 120, 130, 150, 160, 180, 200, 220, 240, 270, 300, 330, 360, 390, 430,
    470, 510, 560, 620, 680, 750, 820, 910,
];
const E192: [u16; 192] = [
    100, 101, 102, 104, 105, 106, 107, 109, 110, 111, 113, 114, 115, 117, 118, 120,
    121, 123, 124, 126, 127, 129, 130, 132, 133, 135, 137, 138, 140, 142, 143, 145,
    147, 149, 150, 152, 154, 156, 158, 160, 162, 164, 165, 167, 169, 172, 174, 176,
    178, 180, 182, 184, 187, 189, 191, 193, 196, 198, 200, 203, 205, 208, 210, 213,
    215, 218, 221, 223, 226, 229, 232, 234, 237, 240, 243, 246, 249, 252, 255, 258,
    261, 264, 267, 271, 274, 277, 280, 284, 287, 291, 294, 298, 301, 305, 309, 312,
    316, 320, 324, 328, 332, 336, 340, 344, 348, 352, 357, 361, 365, 370, 374, 379,
    383, 388, 392, 397, 402, 407, 412, 417, 422, 427, 432, 437, 442, 448, 453, 459,
    464, 470, 475, 481, 487, 493, 499, 505, 511, 517, 523, 530, 536, 542, 549, 556,
    562, 569, 576, 583, 590, 597, 604, 612, 619, 626, 634, 642, 649, 657, 665, 673,
    681, 690, 698, 706, 715, 723, 732, 741, 750, 759, 768, 777, 787, 796, 806, 816,
    825, 835, 845, 856, 866, 876, 887, 898, 909, 920, 931, 942, 953, 965, 976, 988,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Series {
    E24,
    E96,
    E192,
}

impl Series {
    pub fn name(self) -> &'static str {
        match self {
            Series::E24 => "E24",
            Series::E96 => "E96",
            Series::E192 => "E192",
        }
    }

    fn values(self) -> impl DoubleEndedIterator<Item = u16> {
        let (table, step): (&[u16], usize) = match self {
            Series::E24 => (&E24, 1),
            Series::E96 => (&E192, 2),
            Series::E192 => (&E192, 1),
        };
        (0..table.len() / step).map(move |i| table[i * step])
    }

    /// The values of this series directly below and above `value` (above zero,
    /// and not itself in the series).
    pub fn around(self, value: Ohms) -> (Ohms, Ohms) {
        // value = lead.rest x 10^decade, with a lead of three digits.
        let decade = value.digits() as i32 + value.exp - 3;
        let step = |v: u16| Ohms::new(v.into(), decade);
        let below = self.values().rev().map(step).find(|s| s <= &value);
        let above = self.values().map(step).find(|s| s > &value);
        (below.unwrap_or(step(100)), above.unwrap_or(step(1000)))
    }
}

/// Every series that contains the value.
pub fn containing(value: Ohms) -> Vec<&'static str> {
    let three = match value.digits() {
        n @ 1..=3 => value.mant as u16 * 10u16.pow(3 - n as u32),
        _ => return Vec::new(),
    };
    let in_24 = E24.iter().position(|v| *v == three);
    let in_192 = E192.iter().position(|v| *v == three);
    [("E3", in_24, 8), ("E6", in_24, 4), ("E12", in_24, 2), ("E24", in_24, 1), ("E48", in_192, 4), ("E96", in_192, 2), ("E192", in_192, 1)]
        .into_iter()
        .filter(|(_, at, step)| at.is_some_and(|i| i % step == 0))
        .map(|(name, ..)| name)
        .collect()
}
