//! Fat-free mass index and lean body mass. With a body-fat percentage they are
//! calculated; without one the lean mass is estimated by three published formulas.
mod parse;
mod show;
#[cfg(test)]
mod tests;

pub use parse::{Range, BODY_FAT, HEIGHT, KG_PER_LB, MAX_CHARS, WEIGHT};
pub use show::{round2, tidy};

/// Kouri et al. 1995: "a slight correction of 6.3 x (1.80 m - height)".
pub const NORMALIZING_FACTOR: f64 = 6.3;
/// Points of body fat up and down, to show what an error in it does.
pub const BODY_FAT_ERROR: f64 = 3.0;
/// Outside it a mistake in the units is more likely than such a person.
pub const USUAL_BMI: [f64; 2] = [15.0, 50.0];
/// Outside it the input is refused. Within it at least one formula always has a value.
pub const BMI: Range = Range { min: 10.0, max: 100.0 };

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sex {
    Male,
    Female,
}

impl Sex {
    /// The first one is the default.
    pub const KEYS: [&'static str; 3] = ["unspecified", "male", "female"];

    pub fn key(self) -> &'static str {
        match self {
            Sex::Male => "male",
            Sex::Female => "female",
        }
    }

    pub fn people(self) -> &'static str {
        match self {
            Sex::Male => "men",
            Sex::Female => "women",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Formula {
    Boer,
    James,
    Hume,
}

impl Formula {
    pub const ALL: [Formula; 3] = [Formula::Boer, Formula::James, Formula::Hume];

    pub fn name(self) -> &'static str {
        ["Boer", "James", "Hume"][self as usize]
    }

    pub fn year(self) -> u16 {
        [1984, 1976, 1966][self as usize]
    }

    /// Lean mass in kg, from kg and cm.
    fn lean(self, sex: Sex, w: f64, h: f64) -> f64 {
        match (self, sex) {
            (Formula::Boer, Sex::Male) => 0.407 * w + 0.267 * h - 19.2,
            (Formula::Boer, Sex::Female) => 0.252 * w + 0.473 * h - 48.3,
            (Formula::James, _) => {
                let (a, b) = james(sex);
                a * w - b * (w / h).powi(2)
            }
            (Formula::Hume, Sex::Male) => 0.32810 * w + 0.33929 * h - 29.5336,
            (Formula::Hume, Sex::Female) => 0.29569 * w + 0.41813 * h - 43.2933,
        }
    }
}

/// a and b of a × W − b × (W ÷ H)².
fn james(sex: Sex) -> (f64, f64) {
    match sex {
        Sex::Male => (1.1, 128.0),
        Sex::Female => (1.07, 148.0),
    }
}

/// The BMI at which the James formula has its highest lean mass: where its slope,
/// a − 2b × W ÷ H², is zero. 42.97 for men and 36.15 for women.
pub fn james_peak_bmi(sex: Sex) -> f64 {
    let (a, b) = james(sex);
    a / (2.0 * b) * 10_000.0
}

/// All fields as text, blank if not given.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub weight: &'a str,
    pub height: &'a str,
    pub body_fat: &'a str,
    pub sex: &'a str,
}

/// The index for another body-fat percentage.
#[derive(Debug)]
pub struct Nearby {
    pub body_fat: f64,
    pub ffmi: f64,
    pub normalized: f64,
}

#[derive(Debug)]
pub struct Ffmi {
    pub body_fat: f64,
    pub lean_kg: f64,
    pub fat_kg: f64,
    pub ffmi: f64,
    pub normalized: f64,
    /// Three points less and three points more body fat.
    pub nearby: [Nearby; 2],
}

#[derive(Debug)]
pub struct Estimate {
    pub sex: Sex,
    pub formula: Formula,
    /// Or why there is none.
    pub lean_kg: Result<f64, String>,
}

#[derive(Debug)]
pub enum Basis {
    BodyFat(Ffmi),
    /// For one sex, or for both if none was given.
    Estimates(Vec<Estimate>),
}

#[derive(Debug)]
pub struct Outcome {
    pub weight_kg: f64,
    pub weight_entered: f64,
    /// The weight was given in lb, so masses are shown in lb too.
    pub in_lb: bool,
    pub height_cm: f64,
    pub height_entered: String,
    pub bmi: f64,
    pub sex: Option<Sex>,
    pub basis: Basis,
    pub notes: Vec<String>,
}

/// Lean mass, FFMI and normalized FFMI.
fn index(weight_kg: f64, height_m: f64, body_fat: f64) -> (f64, f64, f64) {
    let lean = weight_kg * (1.0 - body_fat / 100.0);
    let ffmi = lean / (height_m * height_m);
    (lean, ffmi, ffmi + NORMALIZING_FACTOR * (1.8 - height_m))
}

pub fn calculate(input: &Input) -> Result<Outcome, String> {
    let blank = |s: &str| s.trim().is_empty();
    if blank(input.weight) {
        return Err("Missing: weight. Write it with its unit, such as 80 kg or 176 lb.".into());
    }
    if blank(input.height) {
        return Err("Missing: height. Write it with its unit, such as 180 cm or 5 ft 11 in.".into());
    }
    let mut notes = Vec::new();
    let (weight_kg, weight_entered, in_lb) = parse::weight(input.weight, &mut notes)?;
    let (height_cm, height_entered) = parse::height(input.height, &mut notes)?;
    let sex = parse::sex(input.sex)?;
    let m = height_cm / 100.0;
    let bmi = weight_kg / (m * m);
    if !(BMI.min..=BMI.max).contains(&bmi) {
        return Err(format!("weight and height do not fit together: {} kg at {} cm is a BMI of {}, and the tool takes {} to {}. Check both numbers and their units.", round2(weight_kg), round2(height_cm), show::fixed2(bmi), BMI.min, BMI.max));
    }

    let basis = if !blank(input.body_fat) {
        let body_fat = parse::body_fat(input.body_fat, &mut notes)?;
        let (lean_kg, ffmi, normalized) = index(weight_kg, m, body_fat);
        let nearby = [(body_fat - BODY_FAT_ERROR).max(0.0), body_fat + BODY_FAT_ERROR].map(|p| {
            let (_, ffmi, normalized) = index(weight_kg, m, p);
            Nearby { body_fat: p, ffmi, normalized }
        });
        notes.push(match sex {
            Some(Sex::Female) => "The often quoted FFMI limit of 25 and the height correction come from a study of male athletes (Kouri et al. 1995). This tool has no limit for women.".into(),
            _ => "The often quoted limit of 25 comes from one sample of 157 male athletes (Kouri et al. 1995): the normalized FFMI of the 74 who had not used steroids went up to 25.0. It is not a proven limit, and a value above or below it does not show whether someone used steroids.".into(),
        });
        Basis::BodyFat(Ffmi { body_fat, lean_kg, fat_kg: weight_kg - lean_kg, ffmi, normalized, nearby })
    } else {
        let sexes = sex.map_or(vec![Sex::Male, Sex::Female], |s| vec![s]);
        let all = sexes.into_iter().flat_map(|sex| Formula::ALL.map(|formula| Estimate { sex, formula, lean_kg: estimate(formula, sex, weight_kg, height_cm, bmi) })).collect();
        if sex.is_none() {
            notes.push("The formulas differ by sex and none was chosen, so both results are shown.".into());
        }
        notes.push("These are estimates from weight, height and sex only. They cannot see how muscular someone is, so there is no FFMI here: enter the body-fat percentage for that.".into());
        Basis::Estimates(all)
    };
    if !(USUAL_BMI[0]..=USUAL_BMI[1]).contains(&bmi) {
        notes.push(format!("This weight and height give a BMI of {}, which is rare. Check both numbers and their units.", show::fixed2(bmi)));
    }
    Ok(Outcome { weight_kg, weight_entered, in_lb, height_cm, height_entered, bmi, sex, basis, notes })
}

fn estimate(formula: Formula, sex: Sex, weight_kg: f64, height_cm: f64, bmi: f64) -> Result<f64, String> {
    let peak = james_peak_bmi(sex);
    if formula == Formula::James && bmi > peak {
        return Err(format!("Above a BMI of {} for {} this formula wrongly gives less lean mass for more weight.", show::fixed2(peak), sex.people()));
    }
    let lean = formula.lean(sex, weight_kg, height_cm);
    if lean > weight_kg * (1.0 - BODY_FAT.min / 100.0) {
        return Err(format!("This formula leaves less than {}% body fat, so it does not work for so low a weight.", BODY_FAT.min));
    }
    Ok(lean)
}
