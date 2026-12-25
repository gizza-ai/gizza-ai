//! Body fat from circumferences: the U.S. Navy method of Hodgdon and Beckett (1984).
//! It exists as two sets of coefficients, one for centimeters and one for inches. They
//! differ by up to about a point (more at the extremes), so the set of the entered units is the result and the
//! other one is shown next to it. Lengths are never put into the set of the other unit.
mod parse;
#[cfg(test)]
mod table;
#[cfg(test)]
mod tests;

pub use parse::{Range, HEIGHT, HIP, MAX_CHARS, NECK, WAIST, WEIGHT};

/// Below it the equations left the range of living people; above it they mean nothing.
pub const MIN_PERCENT: f64 = 2.0;
pub const MAX_PERCENT: f64 = 70.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sex {
    Male,
    Female,
}

impl Sex {
    pub const KEYS: [&'static str; 2] = ["male", "female"];

    pub fn key(self) -> &'static str {
        Self::KEYS[self as usize]
    }

    fn people(self) -> &'static str {
        ["men", "women"][self as usize]
    }

    /// Standard error of estimate against underwater weighing, in points of body fat:
    /// Hodgdon and Beckett, NHRC reports 84-11 (men) and 84-29 (women).
    pub fn standard_error(self) -> f64 {
        [3.52, 3.72][self as usize]
    }

    /// The published tables ("Guide 4, The Body Composition Assessment", January 2016):
    /// heights in inches and percentages.
    fn table(self) -> ([f64; 2], [f64; 2]) {
        match self {
            Sex::Male => ([60.0, 79.5], [9.0, 32.0]),
            Sex::Female => ([58.0, 77.5], [21.0, 43.0]),
        }
    }
}

/// For numbers without a unit.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Units {
    Metric,
    Imperial,
}

impl Units {
    pub const KEYS: [&'static str; 2] = ["metric", "imperial"];
}

/// Which set of coefficients.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Equation {
    Centimeters,
    Inches,
}

impl Equation {
    pub fn key(self) -> &'static str {
        ["centimeters", "inches"][self as usize]
    }

    fn other(self) -> Self {
        match self {
            Equation::Centimeters => Equation::Inches,
            Equation::Inches => Equation::Centimeters,
        }
    }

    /// `girth` is waist - neck for men and waist + hip - neck for women, in the unit of
    /// this equation, as is the height.
    fn percent(self, sex: Sex, girth: f64, height: f64) -> f64 {
        let (g, h) = (girth.log10(), height.log10());
        match (self, sex) {
            // Body density, then Siri's 495 / density - 450.
            (Equation::Centimeters, Sex::Male) => 495.0 / (1.0324 - 0.19077 * g + 0.15456 * h) - 450.0,
            (Equation::Centimeters, Sex::Female) => 495.0 / (1.29579 - 0.35004 * g + 0.22100 * h) - 450.0,
            // Department of Defense form, straight to percent.
            (Equation::Inches, Sex::Male) => 86.010 * g - 70.041 * h + 36.76,
            (Equation::Inches, Sex::Female) => 163.205 * g - 97.684 * h - 78.387,
        }
    }

    fn calculation(self, sex: Sex, girth: &str, height: &str) -> String {
        match (self, sex) {
            (Equation::Centimeters, Sex::Male) => format!("495 ÷ (1.0324 − 0.19077 × log10({girth}) + 0.15456 × log10({height})) − 450"),
            (Equation::Centimeters, Sex::Female) => format!("495 ÷ (1.29579 − 0.35004 × log10({girth}) + 0.221 × log10({height})) − 450"),
            (Equation::Inches, Sex::Male) => format!("86.01 × log10({girth}) − 70.041 × log10({height}) + 36.76"),
            (Equation::Inches, Sex::Female) => format!("163.205 × log10({girth}) − 97.684 × log10({height}) − 78.387"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Length {
    pub cm: f64,
    pub inches: f64,
    /// As entered: feet and inches, or meters and centimeters.
    pub imperial: bool,
}

impl Length {
    fn in_unit(self, equation: Equation) -> f64 {
        match equation {
            Equation::Centimeters => self.cm,
            Equation::Inches => self.inches,
        }
    }

    fn shown(self) -> String {
        if self.imperial {
            format!("{} in", plain(self.inches))
        } else {
            format!("{} cm", plain(self.cm))
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Weight {
    pub value: f64,
    pub unit: &'static str,
}

/// All fields as text, blank if not given.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub sex: &'a str,
    pub height: &'a str,
    pub neck: &'a str,
    pub waist: &'a str,
    pub hip: &'a str,
    pub weight: &'a str,
    pub units: &'a str,
}

/// Everything rounded for display.
#[derive(Debug)]
pub struct BodyFat {
    /// One line with the answer.
    pub summary: String,
    pub sex: Sex,
    pub percent: f64,
    pub equation: Equation,
    /// From the coefficients for the other unit.
    pub other_percent: f64,
    /// One standard error down and up.
    pub likely: [f64; 2],
    /// Range on the chart of the American Council on Exercise.
    pub category: &'static str,
    pub category_range: &'static str,
    pub height: Length,
    pub neck: Length,
    pub waist: Length,
    pub hip: Option<Length>,
    pub weight: Option<Weight>,
    /// Fat and lean mass in the unit of the weight.
    pub masses: Option<(f64, f64)>,
    pub calculation: String,
    pub notes: Vec<String>,
}

/// Half up. The small extra hides noise such as 1.005 × 100 = 100.49999999999999.
fn round(v: f64, decimals: i32) -> f64 {
    let scale = 10_f64.powi(decimals);
    (v * scale + 0.5 + 1e-9).floor() / scale
}

/// Up to 4 decimals, without zeros at the end.
fn plain(v: f64) -> String {
    round(v, 4).to_string()
}

/// The chart has whole percentages, so the percentage is rounded to one first.
fn category(sex: Sex, percent: f64) -> (&'static str, &'static str) {
    let p = round(percent, 0);
    let (limits, ranges) = match sex {
        Sex::Male => ([2.0, 6.0, 14.0, 18.0, 25.0], ["under 2%", "2 to 5%", "6 to 13%", "14 to 17%", "18 to 24%", "25% and more"]),
        Sex::Female => ([10.0, 14.0, 21.0, 25.0, 32.0], ["under 10%", "10 to 13%", "14 to 20%", "21 to 24%", "25 to 31%", "32% and more"]),
    };
    let i = limits.iter().filter(|limit| p >= **limit).count();
    (["below essential fat", "essential fat", "athletes", "fitness", "average", "obese"][i], ranges[i])
}

pub fn calculate(input: &Input) -> Result<BodyFat, String> {
    let mut notes = Vec::new();
    let sex = parse::sex(input.sex)?;
    let units = parse::units(input.units)?;
    let female = sex == Sex::Female;
    let blank = |s: &str| s.trim().is_empty();
    let missing: Vec<&str> = [("height", input.height), ("neck", input.neck), ("waist", input.waist)].iter().filter(|(_, v)| blank(v)).map(|(name, _)| *name).collect();
    if !missing.is_empty() {
        return Err(format!("Missing: {}. Enter it with a unit, such as 90 cm or 35.5 in.", missing.join(", ")));
    }
    if female && blank(input.hip) {
        return Err("Missing: hip. For women the equation also needs the hip circumference at its widest point, such as 98 cm or 38.5 in.".into());
    }

    let mut lengths = vec![parse::length(&HEIGHT, input.height, units, &mut notes)?, parse::length(&NECK, input.neck, units, &mut notes)?, parse::length(&WAIST, input.waist, units, &mut notes)?];
    if female {
        lengths.push(parse::length(&HIP, input.hip, units, &mut notes)?);
    } else if !blank(input.hip) {
        notes.push("The hip was not used: the equation for men has only height, neck and waist.".into());
    }
    let weight = if blank(input.weight) { None } else { Some(parse::weight(input.weight, units, &mut notes)?) };
    parse::check_units(units, &[&HEIGHT, &NECK, &WAIST, &HIP], &lengths, weight.as_ref())?;

    let lengths: Vec<Length> = lengths.into_iter().map(|(l, _)| l).collect();
    let (height, neck, waist, hip) = (lengths[0], lengths[1], lengths[2], lengths.get(3).copied());
    if waist.cm <= neck.cm {
        return Err(format!("The waist ({}) must be larger than the neck ({}). Check that the two are not swapped and that their units are right.", waist.shown(), neck.shown()));
    }
    if let Some(hip) = hip.filter(|hip| hip.cm <= neck.cm) {
        return Err(format!("The hip ({}) must be larger than the neck ({}). Check that the two are not swapped and that their units are right.", hip.shown(), neck.shown()));
    }

    let equation = if lengths.iter().all(|l| l.imperial) { Equation::Inches } else { Equation::Centimeters };
    if equation == Equation::Centimeters && lengths.iter().any(|l| l.imperial) {
        notes.push("The lengths have different units, so all were converted to centimeters (1 in = 2.54 cm) for the equation for centimeters.".into());
    }
    let percent_by = |e: Equation| e.percent(sex, waist.in_unit(e) + hip.map_or(0.0, |h| h.in_unit(e)) - neck.in_unit(e), height.in_unit(e));
    let exact = percent_by(equation);
    let percent = round(exact, 1);
    if !(MIN_PERCENT..=MAX_PERCENT).contains(&percent) {
        let used = [("height", Some(height)), ("neck", Some(neck)), ("waist", Some(waist)), ("hip", hip)];
        let used: Vec<String> = used.iter().filter_map(|(name, l)| l.map(|l| format!("{name} {}", l.shown()))).collect();
        let lean = if percent < MIN_PERCENT { " It also gives too little for very lean people." } else { "" };
        return Err(format!("These measurements give {percent}% body fat, which is outside the {MIN_PERCENT} to {MAX_PERCENT}% where the equation can be right. They were read as {}. Check the numbers, their units and the sex.{lean}", used.join(", ")));
    }

    let (heights, percents) = sex.table();
    let whole = round(percent, 0);
    if !(heights[0]..=heights[1]).contains(&height.inches) || !(percents[0]..=percents[1]).contains(&whole) {
        notes.push(format!("This is outside the Navy's printed table for {}, which has heights of {} to {} in ({} to {} cm) and {} to {}% body fat, so the estimate is less certain than usual.", sex.people(), heights[0], heights[1], round(heights[0] * 2.54, 0), round(heights[1] * 2.54, 0), percents[0], percents[1]));
    }
    let (category, category_range) = category(sex, percent);
    if category != self::category(sex, percent.floor()).0 {
        notes.push(format!("The chart has whole percentages, so {percent}% counts as {whole}%."));
    }
    if category == "below essential fat" {
        notes.push("Women need about 10 to 13% essential fat, so this result is probably too low. Measure again.".into());
    }

    let e = |l: Length| plain(l.in_unit(equation));
    let girth = match hip {
        Some(hip) => format!("{} + {} − {}", e(waist), e(hip), e(neck)),
        None => format!("{} − {}", e(waist), e(neck)),
    };
    let calculation = format!("{} = {percent}%", equation.calculation(sex, &girth, &e(height)));
    let likely = [round((exact - sex.standard_error()).max(0.0), 1), round(exact + sex.standard_error(), 1)];
    let masses = weight.map(|(w, _)| {
        let fat = round(w.value * exact / 100.0, 1);
        (fat, round(w.value - fat, 1))
    });
    Ok(BodyFat {
        summary: format!("Estimated body fat: {percent}% (U.S. Navy circumference method, {}).", sex.people()),
        sex,
        percent,
        equation,
        other_percent: round(percent_by(equation.other()), 1),
        likely,
        category,
        category_range,
        height,
        neck,
        waist,
        hip,
        weight: weight.map(|(w, _)| w),
        masses,
        calculation,
        notes,
    })
}

impl BodyFat {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let mut lines = vec![self.summary.clone()];
        lines.push(format!("Typical error ±{:.1} points: for about two of three people the real value is between {}% and {}%.", self.sex.standard_error(), self.likely[0], self.likely[1]));
        lines.push(format!("ACE chart for {}: {} ({}).", self.sex.people(), self.category, self.category_range));
        if let (Some((fat, lean)), Some(w)) = (self.masses, self.weight) {
            lines.push(format!("Of {} {u}: {fat} {u} fat and {lean} {u} lean mass.", plain(w.value), u = w.unit));
        }
        lines.push(String::new());
        let hip = self.hip.map_or(String::new(), |h| format!(", hip {}", h.shown()));
        lines.push(format!("Read as: {}, height {}, neck {}, waist {}{hip}.", self.sex.key(), self.height.shown(), self.neck.shown(), self.waist.shown()));
        lines.push(self.calculation.clone());
        lines.push(format!("The published equation for {} gives {}%.", self.equation.other().key(), self.other_percent));
        lines.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        lines.join("\n")
    }
}
