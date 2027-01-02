//! The named sizes, built by the rule of ISO 216 and ISO 269.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Series {
    A,
    B,
    C,
    Dl,
    Us,
}

/// A named size, portrait, in tenths of a millimeter: every size here is a whole number of those.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub name: String,
    pub series: Series,
    pub short: u32,
    pub long: u32,
}

impl Named {
    pub fn short_mm(&self) -> f64 {
        f64::from(self.short) / 10.0
    }

    pub fn long_mm(&self) -> f64 {
        f64::from(self.long) / 10.0
    }

    pub fn standard(&self) -> &'static str {
        match self.series {
            Series::A | Series::B => "ISO 216",
            Series::C | Series::Dl => "ISO 269",
            Series::Us => "North American",
        }
    }
}

pub const LARGEST: u32 = 10;

/// Halve the longer side and round down to a whole millimeter, 10 times.
fn series(letter: char, series: Series, mut short: u32, mut long: u32) -> Vec<Named> {
    (0..=LARGEST)
        .map(|n| {
            let size = Named { name: format!("{letter}{n}"), series, short: short * 10, long: long * 10 };
            (short, long) = (long / 2, short);
            size
        })
        .collect()
}

pub fn all() -> Vec<Named> {
    let one = |name: &str, series, short, long| Named { name: name.into(), series, short, long };
    let mut sizes = series('A', Series::A, 841, 1189);
    sizes.extend(series('B', Series::B, 1000, 1414));
    sizes.extend(series('C', Series::C, 917, 1297));
    sizes.extend([
        one("DL", Series::Dl, 1100, 2200),
        // 1 in = 25.4 mm: 8.5 x 11, 8.5 x 14 and 11 x 17 in
        one("Letter", Series::Us, 2159, 2794),
        one("Legal", Series::Us, 2159, 3556),
        one(TABLOID, Series::Us, 2794, 4318),
    ]);
    sizes
}

pub const TABLOID: &str = "Tabloid/Ledger";
