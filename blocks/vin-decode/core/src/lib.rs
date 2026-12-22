//! vin-decode core: split a 17-character VIN into country, manufacturer, model
//! year and serial, and check its check digit. Tables only, no lookups; pure.
//!
//! Sources:
//! - Check digit, year codes and the position-7 rule: 49 CFR 565.15, Tables III to VII.
//! - Country ranges: ISO 3780 "WMI Country Code Distribution" chart, revised 2021-04-13
//!   (standards.iso.org/iso/3780).
//! - Manufacturers: `wmi.tsv`, see its header.

mod country;

/// Longest input accepted. A VIN is 17 characters; the rest is room for separators.
pub const MAX_INPUT_CHARS: usize = 100;
const EXAMPLE: &str = "1HGCM82633A004352";
const WMI_TABLE: &str = include_str!("wmi.tsv");
/// Year codes in order from 1980; the cycle repeats every 30 years (Table VII).
const YEAR_CODES: &str = "ABCDEFGHJKLMNPRSTVWXY123456789";
/// Table IV: weight of each position.
const WEIGHTS: [u32; 17] = [8, 7, 6, 5, 4, 3, 2, 10, 0, 9, 8, 7, 6, 5, 4, 3, 2];
/// The year this table was built: a clock that reads earlier than this is wrong.
const BUILD_YEAR: u16 = 2026;

/// Makes whose trucks are mostly under 10,000 lb GVWR, where the position-7 rule applies.
const LIGHT_TRUCK_MAKES: &[&str] = &[
    "Acura", "Cadillac", "Chevrolet", "Chrysler", "Dodge", "Ford", "GMC", "Honda", "Hummer",
    "Hyundai", "Ineos", "Infiniti", "Jeep", "Lincoln", "Mazda", "Mercury", "Mitsubishi", "Nissan",
    "Plymouth", "Subaru", "Suzuki", "Toyota", "Volkswagen",
];
/// Makes whose "multipurpose" vehicles are buses, motorhomes or heavy trucks.
const HEAVY_MPV_MAKES: &[&str] =
    &["AM General", "Blue Bird", "Freightliner", "Orion Bus", "Winnebago"];
/// First model year of makes younger than the year codes, to rule out earlier readings.
/// Rivian and Tesla: the first years NHTSA vPIC has VIN patterns for; the others: the
/// year of the first car in the make's Wikipedia article.
const FIRST_MODEL_YEAR: &[(&str, u16)] = &[
    ("Acura", 1986),
    ("Genesis", 2017),
    ("Infiniti", 1990),
    ("Leapmotor", 2019),
    ("Lexus", 1990),
    ("Li Auto", 2019),
    ("Lucid", 2022),
    ("Rivian", 2022),
    ("Saturn", 1991),
    ("Tesla", 2008),
    ("Togg", 2022),
    ("VinFast", 2019),
    ("XPeng", 2018),
    ("Xiaomi", 2024),
];
/// Years in which makes that NHTSA lists sold no cars in the US, so that their VINs
/// from those years follow no US rule. Peugeot and Daihatsu: last US cars 1991 and 1992
/// (Wikipedia, Peugeot 405 and Daihatsu Charade); Renault: the 1988 Medallion was the last
/// under its own name. Opels were sold in the US only under other makes' names.
const NOT_SOLD_IN_US: &[(&str, u16, u16)] = &[
    ("Alfa Romeo", 1996, 2007),
    ("Daihatsu", 1993, 2039),
    ("Fiat", 1984, 2010),
    ("Opel", 1980, 2039),
    ("Peugeot", 1993, 2039),
    ("Renault", 1990, 2039),
];
/// Codes from outside North America that are used only for vehicles sold there. Wikibooks:
/// WMI list, "for North America", and Chrysler page, cars imported for Dodge, Eagle and
/// Plymouth. Acura and Geo are North American brands.
const NORTH_AMERICA_ONLY: &[&str] = &[
    "J81", "JA3", "JA4", "JA7", "JAE", "JB3", "JB4", "JB7", "JE3", "JE4", "JG1", "JGC", "JH4",
    "JJ3", "JP3", "JP4", "JP7", "W1W", "W1X", "W1Y", "W1Z", "WD3", "WD4", "WDA", "WDZ",
];
/// Makes that write the three-digit model series at positions 4-6 outside North America.
const CHASSIS_NUMBER_MAKES: &[&str] = &["Mercedes-Benz", "Maybach", "smart"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YearStatus {
    /// Only one year fits, or the US position-7 rule for passenger cars settles it.
    Certain,
    /// The most probable year; `model_year_note` says what could make it wrong.
    Likely,
    /// Two years fit and the VIN alone cannot decide.
    Ambiguous,
    /// Position 10 may not be a year at all: the check digit fails, or it passes on a
    /// vehicle that nothing ties to a market where position 10 has to be the year.
    Unconfirmed,
    /// Position 10 is not a year code, or stands for no year that is possible.
    None,
}

impl YearStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            YearStatus::Certain => "certain",
            YearStatus::Likely => "likely",
            YearStatus::Ambiguous => "ambiguous",
            YearStatus::Unconfirmed => "unconfirmed",
            YearStatus::None => "none",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoded {
    pub vin: String,
    pub check_digit_valid: bool,
    /// Position 9 as written.
    pub check_digit: char,
    /// What position 9 has to be for the check to pass.
    pub expected_check_digit: char,
    pub check_digit_note: String,
    /// Set only when the status is `Certain` or `Likely`.
    pub model_year: Option<u16>,
    pub model_year_status: YearStatus,
    /// Every year the code can stand for, the one position 7 points to first.
    pub model_year_candidates: Vec<u16>,
    pub model_year_note: String,
    pub region: Option<&'static str>,
    pub country: Option<&'static str>,
    pub manufacturer: Option<&'static str>,
    /// More than one when several makes share the manufacturer code.
    pub makes: Vec<&'static str>,
    pub vehicle_type: Option<&'static str>,
    pub wmi: String,
    pub vds: String,
    pub vis: String,
    pub plant_code: char,
    pub serial_number: String,
    pub notes: Vec<String>,
}

struct Make {
    name: &'static str,
    /// Model years in which the code was used for this make.
    from: u16,
    to: u16,
}

struct Maker {
    kind: &'static str,
    makes: Vec<Make>,
    name: &'static str,
}

impl Maker {
    fn has(&self, list: &[&str]) -> bool {
        self.makes.iter().any(|m| list.contains(&m.name))
    }

    /// Whether NHTSA's records and the make's sales history allow a US vehicle of that year.
    fn sold_in_us(&self, year: u16) -> bool {
        self.kind != "-"
            && !self.makes.iter().any(|m| {
                NOT_SOLD_IN_US.iter().any(|(n, from, to)| *n == m.name && (*from..=*to).contains(&year))
            })
    }

    /// The first year any of the makes existed; 0 if one of them is older than the codes.
    fn first_year(&self) -> u16 {
        self.makes
            .iter()
            .map(|m| FIRST_MODEL_YEAR.iter().find(|(n, _)| *n == m.name).map_or(0, |(_, y)| *y))
            .min()
            .unwrap_or(0)
    }
}

/// One entry of the makes column: `Name` or `Name@from-to`.
fn parse_make(entry: &'static str) -> Option<Make> {
    let Some((name, years)) = entry.split_once('@') else {
        return Some(Make { name: entry, from: 0, to: u16::MAX });
    };
    let (from, to) = years.split_once('-')?;
    Some(Make { name, from: from.parse().ok()?, to: to.parse().ok()? })
}

fn find_maker(code: &str) -> Option<Maker> {
    WMI_TABLE.lines().filter(|l| !l.starts_with('#')).find_map(|line| {
        let mut f = line.split('\t');
        if f.next() != Some(code) {
            return None;
        }
        let (kind, makes, name) = (f.next()?, f.next()?, f.next()?);
        let makes = makes.split('|').filter(|m| *m != "-").filter_map(parse_make).collect();
        Some(Maker { kind, makes, name })
    })
}

/// Chrysler group codes are shared by all its brands from 2012; position 5 then names the
/// brand. Up to 2011 the car and MPV codes were for the Chrysler brand alone.
/// Source: Wikibooks, "Vehicle Identification Numbers (VIN codes)/Chrysler/VIN Codes".
fn chrysler_group_makes(vin: &[char], year: u16) -> &'static [&'static str] {
    let shared = match vin[..3] {
        ['1'..='3', 'C', '3' | '4' | '6' | '7'] => true,
        ['Z', 'A', 'C'] | ['Z', 'F', 'B'] => false,
        _ => return &[],
    };
    if year < 2012 {
        return if shared && matches!(vin[2], '3' | '4') { &["Chrysler"] } else { &[] };
    }
    match vin[4] {
        'C' => &["Chrysler"],
        // 2012 trucks still have Dodge's letter, although Ram was already its own brand.
        'D' if matches!(vin[2], '6' | '7') => &["Ram", "Dodge"],
        'D' => &["Dodge"],
        'F' => &["Fiat"],
        'J' => &["Jeep"],
        'L' => &["Lancia"],
        'R' => &["Ram"],
        'V' => &["Volkswagen"],
        _ => &[],
    }
}

/// The makes this VIN can belong to, given the model years that are possible.
fn makes_of(vin: &[char], maker: &Maker, years: &[u16]) -> Vec<&'static str> {
    let mut found: Vec<&'static str> = Vec::new();
    for year in years {
        for make in chrysler_group_makes(vin, *year) {
            if !found.contains(make) {
                found.push(make);
            }
        }
    }
    if !found.is_empty() {
        return found;
    }
    let names = |keep: &dyn Fn(&Make) -> bool| -> Vec<&'static str> {
        maker.makes.iter().filter(|m| keep(m)).map(|m| m.name).collect()
    };
    // Without a year, only the makes that are not limited to certain years.
    found = names(&|m| {
        (m.from == 0 && m.to == u16::MAX) || years.iter().any(|y| (m.from..=m.to).contains(y))
    });
    if found.is_empty() { names(&|_| true) } else { found }
}

/// Table III: the number each character stands for. I, O and Q have none.
fn char_value(c: char) -> Option<u32> {
    Some(match c {
        '0'..='9' => c as u32 - '0' as u32,
        'A'..='H' => c as u32 - 'A' as u32 + 1,
        'J'..='N' => c as u32 - 'J' as u32 + 1,
        'P' => 7,
        'R' => 9,
        'S'..='Z' => c as u32 - 'S' as u32 + 2,
        _ => return None,
    })
}

/// The check digit the other 16 characters require. `None` if a character is not allowed.
fn compute_check_digit(vin: &[char]) -> Option<char> {
    let mut sum = 0;
    for (c, w) in vin.iter().zip(WEIGHTS) {
        sum += char_value(*c)? * w;
    }
    Some(char::from_digit(sum % 11, 10).unwrap_or('X'))
}

/// Calendar year (UTC) of a Unix timestamp in seconds.
pub fn year_from_unix(secs: u64) -> u16 {
    let mut days = secs / 86_400;
    let mut year = 1970u16;
    loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let len = if leap { 366 } else { 365 };
        if days < len || year >= 9999 {
            return year;
        }
        days -= len;
        year += 1;
    }
}

fn is_separator(c: char) -> bool {
    c.is_whitespace()
        || matches!(c, '-' | '*' | '\u{2010}'..='\u{2015}' | '\u{2212}')
        || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}' | '\u{feff}')
}

fn strip_word(vin: &mut Vec<char>, word: &str) -> bool {
    let word: Vec<char> = word.chars().collect();
    let found = vin.starts_with(&word);
    if found {
        vin.drain(..word.len());
    }
    found
}

/// Remove a leading "VIN:", "VIN number", "VIN no." or "Vehicle Identification Number".
fn strip_label(vin: &mut Vec<char>) {
    // "I" and "O" never occur in a VIN, so these can't be the start of one.
    if !strip_word(vin, "VEHICLEIDENTIFICATIONNUMBER") && !strip_word(vin, "VIN") {
        return;
    }
    strip_word(vin, "(VIN)");
    // NUMBER and NR could be: leave them if that makes 17 characters.
    if !strip_word(vin, "NO") && vin.len() != 17 && !strip_word(vin, "NUMBER") {
        strip_word(vin, "NR");
    }
    while matches!(vin.first(), Some(':' | '#' | '=' | '.')) {
        vin.remove(0);
    }
}

/// Strip separators and an optional "VIN" label, upper-case, and check length and characters.
fn normalize(input: &str) -> Result<Vec<char>, String> {
    if input.chars().take(MAX_INPUT_CHARS + 1).count() > MAX_INPUT_CHARS {
        return Err(format!(
            "The input is longer than {MAX_INPUT_CHARS} characters. Enter one 17-character VIN, for example {EXAMPLE}."
        ));
    }
    let whole_vins: Vec<&str> = input
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '|'))
        .filter(|t| t.chars().filter(char::is_ascii_alphanumeric).count() == 17)
        .collect();
    if whole_vins.len() > 1 {
        return Err("Enter one VIN at a time: this input has more than one.".into());
    }
    let mut vin: Vec<char> =
        input.chars().filter(|c| !is_separator(*c)).map(|c| c.to_ascii_uppercase()).collect();
    strip_label(&mut vin);
    if vin.is_empty() {
        return Err(format!("Enter a 17-character VIN, for example {EXAMPLE}."));
    }
    let clean = vin.len() == 17 && vin.iter().all(char::is_ascii_alphanumeric);
    if let (false, [whole]) = (clean, &whole_vins[..]) {
        let whole: String = whole.chars().filter(|c| !is_separator(*c)).collect::<String>().to_ascii_uppercase();
        if whole.len() == 17 && !whole.starts_with("VIN") {
            return Err(format!("The input has other text besides the VIN. Enter only the 17 characters {whole}."));
        }
    }
    if let Some((i, c)) = vin.iter().enumerate().find(|(_, c)| !c.is_ascii_alphanumeric()) {
        return Err(format!(
            "Character {} is {c:?}, but a VIN has only the digits 0-9 and the letters A-Z without I, O and Q. Remove or correct it.",
            i + 1
        ));
    }
    if vin.len() != 17 {
        return Err(format!(
            "A VIN has exactly 17 characters, but this has {}. Check for a missing or extra character. Vehicles from before 1981 have shorter numbers with no common format, so they can't be decoded.",
            vin.len()
        ));
    }
    let bad: Vec<String> = vin
        .iter()
        .enumerate()
        .filter(|(_, c)| matches!(c, 'I' | 'O' | 'Q'))
        .map(|(i, c)| format!("'{c}' at position {}", i + 1))
        .collect();
    if !bad.is_empty() {
        let fixed: Vec<char> = vin
            .iter()
            .map(|c| match c {
                'I' => '1',
                'O' | 'Q' => '0',
                c => *c,
            })
            .collect();
        let passes = compute_check_digit(&fixed) == Some(fixed[8]);
        return Err(format!(
            "A VIN never contains the letters I, O or Q, but this has {}. They are usually a misread 1 or 0: compare with the vehicle and try {}{}.",
            bad.join(", "),
            fixed.iter().collect::<String>(),
            if passes { " (its check digit is correct)" } else { "" }
        ));
    }
    Ok(vin)
}

struct Year {
    status: YearStatus,
    /// Most probable first.
    candidates: Vec<u16>,
    note: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    Passes,
    /// Fails although the country requires it: probably a typo.
    Wrong,
    /// Fails, but this market often has no check digit.
    NotUsed,
}

/// Three of the same filler character within positions 4-8. Makers put it where a market
/// asks for no vehicle details (WAUZZZ8V...), which US rules never allow.
fn has_filler(vin: &[char]) -> bool {
    vin[3..8].windows(3).any(|w| matches!(w[0], 'Z' | 'X' | '0') && w[1] == w[0] && w[2] == w[0])
}

/// Read position 10. `country` is that of the manufacturer code.
///
/// The US rules (49 CFR 565.15) only bind vehicles built for the US. A code from North
/// America is taken as such unless it has filler. For other codes a passing check digit
/// proves little: 1 in 11 passes by chance, and European Audis have had one since 2002
/// (Wikibooks, "Vehicle Identification Numbers (VIN codes)/Audi/VIN Codes").
fn model_year(
    vin: &[char],
    maker: Option<&Maker>,
    country: Option<&str>,
    check: Check,
    current_year: u16,
) -> Year {
    let code = vin[9];
    let undated = |note: String| Year { status: YearStatus::None, candidates: vec![], note };
    let north_american = is_north_american(country);
    if maker.is_some_and(|m| m.has(CHASSIS_NUMBER_MAKES)) && vin[3..6].iter().all(char::is_ascii_digit) {
        let series: String = vin[3..6].iter().collect();
        return undated(format!("Not in this VIN: positions 4-6 are the model series ({series}), the format Mercedes-Benz uses outside North America. Position 10 is then the steering side (1 = left-hand drive, 2 = right-hand drive), not the year."));
    }
    let Some(offset) = YEAR_CODES.chars().position(|c| c == code) else {
        let why = if north_american {
            "every vehicle made for the US or Canada has one, so recheck this character"
        } else {
            "common on vehicles made for markets outside North America"
        };
        return undated(format!("Position 10 is '{code}', which is not a year code: {why}."));
    };
    let early = 1980 + offset as u16;
    // Next year's models are already on sale; anything later can't exist yet.
    let latest = current_year.max(BUILD_YEAR) + 1;
    let first = maker.map_or(0, Maker::first_year);
    let mut candidates: Vec<u16> =
        [early, early + 30].into_iter().filter(|y| *y <= latest && *y >= first).collect();
    let unconfirmed = |candidates: Vec<u16>, why: &str| Year {
        status: YearStatus::Unconfirmed,
        note: format!("Year code '{code}' at position 10. Unconfirmed: {why}."),
        candidates,
    };

    if candidates.is_empty() {
        return undated(format!("Year code '{code}' at position 10 means {early} or {}, but this make's first model year was {first}. A character is probably wrong: compare the VIN with the vehicle.", early + 30));
    }
    match check {
        Check::Passes => {}
        Check::Wrong => {
            return unconfirmed(candidates, "the check digit is wrong, so a character may be mistyped");
        }
        Check::NotUsed => {
            return unconfirmed(candidates, "this VIN does not follow the North American format, and some makers then use position 10 for something else");
        }
    }
    let filler = has_filler(vin);
    let sold_in_us = |year: u16| maker.is_some_and(|m| m.sold_in_us(year));
    // Volkswagen group VINs with ZZZ do have the year at position 10.
    let dated = north_american
        || country == Some("China")
        || vin[3..6] == ['Z', 'Z', 'Z']
        || candidates.iter().any(|y| sold_in_us(*y));
    if !dated {
        return unconfirmed(candidates, "the check digit passes, which 1 in 11 VINs do by chance, but this manufacturer code is not known from vehicles sold in the US at that time, and other markets may use position 10 for something else");
    }

    let letter = vin[6].is_ascii_alphabetic();
    let p7 = format!("position 7 is a {} ('{}')", if letter { "letter" } else { "digit" }, vin[6]);
    let kind = maker.map_or("-", |m| m.kind);
    // Vehicles up to 10,000 lb GVWR, or mostly so: the ones the position-7 rule covers.
    let light = match kind {
        "car" => true,
        "mpv" => maker.is_some_and(|m| !m.has(HEAVY_MPV_MAKES)),
        "truck" => maker.is_some_and(|m| m.has(LIGHT_TRUCK_MAKES)),
        _ => false,
    };

    if let [only] = candidates[..] {
        let (status, tail) = if !north_american {
            (
                YearStatus::Likely,
                "if the vehicle was made for the US or Canada; other markets may not put the year there".to_string(),
            )
        } else if filler {
            (YearStatus::Likely, "and only this year fits, but the VIN has the format used for other markets".to_string())
        } else if light && kind != "truck" && letter != (only >= 2010) {
            (YearStatus::Likely, format!("and only this year is possible, but {p7}, which doesn't match it: recheck both characters"))
        } else {
            (YearStatus::Certain, "and only this year fits".to_string())
        };
        return Year {
            status,
            candidates,
            note: format!("Year code '{code}' at position 10 means {only}, {tail}."),
        };
    }

    // Two years, 30 apart. 49 CFR 565.15, note to Table VII: for cars and light trucks
    // position 7 is a digit up to 2009 and a letter from 2010.
    let base = format!("Year code '{code}' at position 10 means {early} or {}", early + 30);
    let wmi: String = vin[..3].iter().collect();
    let us_rule = !filler && (north_american || NORTH_AMERICA_ONLY.contains(&wmi.as_str()));
    // On other codes a digit says nothing: it is a US car up to 2009 or any later car for
    // another market. A letter is on every US car from 2010, and rare before.
    let probable = !filler && letter && (sold_in_us(early + 30) || country == Some("China"));
    if letter || (light && !us_rule) {
        candidates.reverse();
    }
    let (pick, other) = (candidates[0], candidates[1]);
    let (status, tail) = if !light {
        (
            YearStatus::Ambiguous,
            format!("the VIN alone can't settle it. If this is a car or light truck (up to 10,000 lb GVWR) made for the US or Canada, {p7}, so it is {}; a motorcycle, trailer, bus or heavy truck can be either", if letter { early + 30 } else { early }),
        )
    } else if us_rule && kind == "car" {
        let status = if north_american { YearStatus::Certain } else { YearStatus::Likely };
        (status, format!("{p7}, which for passenger cars means {pick}"))
    } else if us_rule {
        (
            YearStatus::Likely,
            format!("{p7}, which means {pick} up to 10,000 lb GVWR; a heavier vehicle could be {other}"),
        )
    } else if probable {
        (YearStatus::Likely, format!("{p7}, as on every car or light truck made for the US or Canada from 2010"))
    } else {
        let why = if filler {
            "the filler characters at positions 4-8 show that this one was made for another market"
        } else {
            "this manufacturer code is also used for other markets"
        };
        (
            YearStatus::Ambiguous,
            format!("the VIN alone can't settle it. Position 7 tells the two apart only on vehicles made for the US or Canada, and {why}"),
        )
    };
    Year { status, candidates, note: format!("{base}; {tail}.") }
}

fn is_north_american(country: Option<&str>) -> bool {
    matches!(country, Some("United States" | "Canada" | "Mexico"))
}

fn vehicle_type(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "car" => "Passenger car",
        "mpv" => "Multipurpose passenger vehicle (SUV, van or similar)",
        "truck" => "Truck",
        "incomplete" => "Incomplete vehicle (chassis finished by another builder)",
        "trailer" => "Trailer",
        "motorcycle" => "Motorcycle",
        "bus" => "Bus",
        "lsv" => "Low-speed vehicle",
        "offroad" => "Off-road vehicle",
        _ => return None,
    })
}

/// Decode one VIN. `current_year` rules out model years that can't exist yet.
pub fn decode(input: &str, current_year: u16) -> Result<Decoded, String> {
    let vin = normalize(input)?;
    let text = |r: std::ops::Range<usize>| vin[r].iter().collect::<String>();
    let wmi = text(0..3);

    let place = country::find(&wmi);
    let country = place.and_then(|p| p.country);
    let north_american = is_north_american(country);

    let mut notes = Vec::new();
    let low_volume = vin[2] == '9';
    let maker = if low_volume {
        find_maker(&format!("{wmi}{}", text(11..14))).or_else(|| find_maker(&wmi))
    } else {
        find_maker(&wmi)
    };
    if maker.is_none() {
        notes.push(if low_volume {
            format!("Manufacturer {wmi} + {} is not in the built-in table. A 9 at position 3 marks a low-volume maker, identified by positions 1-3 together with 12-14.", text(11..14))
        } else {
            format!("Manufacturer code {wmi} is not in the built-in table, which covers about 2,100 codes. That does not make the VIN invalid.")
        });
    }
    match (country, place.is_some_and(|p| p.superseded)) {
        (None, _) => notes.push(format!("Country code {} is not assigned in the ISO 3780 chart (April 2021).", text(0..2))),
        (Some(name), true) => notes.push(format!("Country code {} is not in the current ISO 3780 chart (April 2021). {name} is what earlier lists or registrations with NHTSA give.", text(0..2))),
        _ => {}
    }

    let expected = compute_check_digit(&vin).ok_or("The VIN has a character that is not allowed.")?;
    let actual = vin[8];
    let check_ok = actual == expected;
    let check = match country {
        _ if check_ok => Check::Passes,
        Some("United States" | "Canada" | "Mexico" | "China") => Check::Wrong,
        _ => Check::NotUsed,
    };
    let check_digit_note = if check_ok {
        "Position 9 matches the other characters. This catches most typing errors; it does not prove that the vehicle exists.".to_string()
    } else {
        let found = if actual.is_ascii_digit() || actual == 'X' {
            format!("Position 9 is '{actual}', but the other characters need '{expected}'")
        } else {
            format!("Position 9 is '{actual}', which can't be a check digit (0-9 or X; here it would be '{expected}')")
        };
        if check == Check::Wrong {
            format!("{found}. Vehicles sold in the US, Canada and China must pass, so a character is probably wrong: compare the VIN with the vehicle.")
        } else {
            format!("{found}. Many makers outside North America and China do not use a check digit, so this alone does not make the VIN wrong.")
        }
    };

    let year = model_year(&vin, maker.as_ref(), country, check, current_year);
    if north_american && !vin[13..].iter().all(char::is_ascii_digit) {
        notes.push(format!("The last four characters are '{}', but on vehicles made for the US or Canada they are always digits. Recheck them.", text(13..17)));
    }

    let model_year = matches!(year.status, YearStatus::Certain | YearStatus::Likely)
        .then(|| year.candidates[0]);
    // A failed check digit rarely means a wrong position 7, so the first year still counts.
    let years = match (model_year, &year.candidates[..]) {
        (Some(y), _) => vec![y],
        (None, [first, ..]) if north_american && year.status == YearStatus::Unconfirmed => vec![*first],
        (None, all) => all.to_vec(),
    };

    Ok(Decoded {
        check_digit_valid: check_ok,
        check_digit: actual,
        expected_check_digit: expected,
        check_digit_note,
        model_year,
        model_year_status: year.status,
        model_year_candidates: year.candidates,
        model_year_note: year.note,
        region: place.map(|p| p.region),
        country,
        vehicle_type: maker.as_ref().and_then(|m| vehicle_type(m.kind)),
        manufacturer: maker.as_ref().map(|m| m.name),
        makes: maker.as_ref().map(|m| makes_of(&vin, m, &years)).unwrap_or_default(),
        vds: text(3..9),
        vis: text(9..17),
        plant_code: vin[10],
        serial_number: if low_volume { text(14..17) } else { text(11..17) },
        wmi,
        vin: vin.iter().collect(),
        notes,
    })
}

/// Plain-text report for the page.
pub fn report(d: &Decoded) -> String {
    let years: Vec<String> = d.model_year_candidates.iter().map(u16::to_string).collect();
    let year = match (d.model_year_status, d.model_year) {
        (YearStatus::Certain, Some(y)) => y.to_string(),
        (_, Some(y)) => format!("{y} (likely)"),
        (YearStatus::Unconfirmed, _) if !years.is_empty() => {
            format!("{} (unconfirmed)", years.join(" or "))
        }
        (YearStatus::Ambiguous, _) => years.join(" or "),
        _ => "not known".into(),
    };
    let country = match (d.country, d.region) {
        (Some(c), Some(r)) => format!("{c} ({r})"),
        (None, Some(r)) => format!("not assigned ({r})"),
        _ => "not assigned".into(),
    };
    let mut lines = vec![
        format!("VIN: {}", d.vin),
        format!("Model year: {year}"),
        format!("Country: {country}"),
    ];
    if !d.makes.is_empty() {
        lines.push(format!("Make: {}", d.makes.join(", ")));
    }
    lines.push(format!("Manufacturer: {}", d.manufacturer.unwrap_or("not in the table")));
    if let Some(t) = d.vehicle_type {
        lines.push(format!("Vehicle type: {t}"));
    }
    lines.push(if d.check_digit_valid {
        format!("Check digit: VALID ({})", d.check_digit)
    } else {
        format!("Check digit: DOES NOT MATCH (found {}, expected {})", d.check_digit, d.expected_check_digit)
    });
    lines.push(String::new());
    lines.push(format!("Manufacturer code (1-3): {}", d.wmi));
    lines.push(format!("Vehicle details (4-9): {}", d.vds));
    lines.push(format!("Vehicle identifier (10-17): {}", d.vis));
    lines.push(format!("Plant code (11): {}", d.plant_code));
    lines.push(format!("Serial number: {}", d.serial_number));
    lines.push(String::new());
    lines.push(format!("About the year: {}", d.model_year_note));
    lines.push(format!("About the check digit: {}", d.check_digit_note));
    lines.extend(d.notes.iter().map(|n| format!("Note: {n}")));
    lines.join("\n")
}

#[cfg(test)]
mod tests;
