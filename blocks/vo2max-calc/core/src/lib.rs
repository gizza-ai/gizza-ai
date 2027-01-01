//! VO2 max from three field tests, with the percentile for age and sex:
//! the Cooper 12-minute run, the 1.5-mile run and the Rockport one-mile walk.
mod parse;
mod table;
#[cfg(test)]
mod tests;

pub use parse::{Limits, AGE, COOPER_DISTANCE, HEART_RATE, MAX_CHARS, RUN_TIME, WALK_TIME, WEIGHT};
pub use table::{AGES as TABLE_AGES, SOURCE as TABLE_SOURCE};

pub const METERS_PER_MILE: f64 = 1609.344;
const KG_PER_LB: f64 = 0.453_592_37;

/// About one standard error in ml/kg/min. Cooper: differences to the treadmill had an SD
/// of 5.05 in 104 adults (Lee et al. 2025, Healthcare 13:722). 1.5-mile run: SEE 5.3 in 114
/// people (Trinh, IJESAB 2(11)) and 4.1 in 38 women (Zwiren et al. 1991). One-mile walk:
/// SEE 4.6 in those 38 women, 4.7 for the walk model of Pober et al. 2002.
pub const TYPICAL_ERROR: f64 = 5.0;

/// Results of the walk formula outside this are not believable: the people it was made
/// with had 37.0 with an SD of 10.7.
pub const WALK_RESULTS: [f64; 2] = [10.0, 75.0];
/// Ages in the study of the walk (Kline et al. 1987) and of the 12-minute run (Cooper 1968).
pub const WALK_AGES: [u32; 2] = [30, 69];
pub const COOPER_AGES: [u32; 2] = [17, 52];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Test {
    Cooper,
    Run,
    Rockport,
}

impl Test {
    pub const KEYS: [&'static str; 3] = ["cooper", "run_1_5_mile", "rockport"];

    pub fn key(self) -> &'static str {
        Self::KEYS[self as usize]
    }

    pub fn name(self) -> &'static str {
        ["Cooper 12-minute run", "1.5-mile run", "Rockport one-mile walk"][self as usize]
    }

    pub fn formula(self) -> &'static str {
        [
            "(distance in m − 504.9) ÷ 44.73",
            "3.5 + 483 ÷ time in min",
            "132.853 − 0.0769 × weight in lb − 0.3877 × age + 6.315 (men only) − 3.2649 × time in min − 0.1565 × heart rate at the end",
        ][self as usize]
    }

    pub fn source(self) -> &'static str {
        [
            "Cooper 1968, JAMA 203:201-204",
            "ACSM's Guidelines for Exercise Testing and Prescription",
            "Kline et al. 1987, Med Sci Sports Exerc 19:253-259",
        ][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sex {
    Male,
    Female,
}

impl Sex {
    /// The first one is the default: nobody is taken for a man without saying so.
    pub const KEYS: [&'static str; 3] = ["unspecified", "male", "female"];

    pub fn key(self) -> &'static str {
        ["male", "female"][self as usize]
    }

    fn people(self) -> &'static str {
        ["men", "women"][self as usize]
    }
}

/// All fields as text, blank if not given.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub test: &'a str,
    pub distance: &'a str,
    pub time: &'a str,
    pub age: &'a str,
    pub sex: &'a str,
    pub weight: &'a str,
    pub heart_rate: &'a str,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Percentile {
    /// "between the 40th and 50th percentile"
    pub text: String,
    /// The published percentiles around the result; none below the 10th or from the 90th up.
    pub from: Option<u8>,
    pub to: Option<u8>,
    /// "men aged 40 to 49"
    pub group: String,
    /// The same with the typical error.
    pub with_error: String,
}

/// Everything rounded for display.
#[derive(Debug)]
pub struct Estimate {
    pub summary: String,
    pub test: Test,
    pub vo2max: f64,
    pub likely: [f64; 2],
    pub mets: f64,
    pub percentile: Option<Percentile>,
    /// Why there is no percentile.
    pub no_percentile: Option<String>,
    pub read_as: String,
    pub calculation: String,
    pub notes: Vec<String>,
}

/// Half up. The small extra hides noise such as 1.005 × 100 = 100.49999999999999.
pub(crate) fn round(v: f64, decimals: i32) -> f64 {
    let scale = 10_f64.powi(decimals);
    (v * scale + 0.5 + 1e-9).floor() / scale
}

/// Up to 4 decimals, without zeros at the end.
pub(crate) fn plain(v: f64) -> String {
    round(v, 4).to_string()
}

fn cooper(meters: f64) -> f64 {
    (meters - 504.9) / 44.73
}

fn run(minutes: f64) -> f64 {
    3.5 + 483.0 / minutes
}

fn rockport(pounds: f64, age: f64, sex: Sex, minutes: f64, heart_rate: f64) -> f64 {
    let men = if sex == Sex::Male { 6.315 } else { 0.0 };
    132.853 - 0.0769 * pounds - 0.3877 * age + men - 3.2649 * minutes - 0.1565 * heart_rate
}

/// What the chosen test still needs, for a page that is only half filled in.
pub fn missing(input: &Input) -> Result<Option<String>, String> {
    let test = parse::test(input.test)?;
    let sex_missing = parse::sex(input.sex)?.is_none();
    let blank = |s: &str| s.trim().is_empty();
    let mut names = Vec::new();
    let mut need = |absent: bool, name| {
        if absent {
            names.push(name);
        }
    };
    let hint = match test {
        Test::Cooper => {
            need(blank(input.distance), "distance (covered in 12 minutes, such as 2400 m or 1.5 miles)");
            "For a timed 1.5-mile run or a one-mile walk choose that test."
        }
        Test::Run => {
            need(blank(input.time), "time (for 1.5 miles, such as 12:30)");
            "For the distance run in 12 minutes choose the Cooper test."
        }
        Test::Rockport => {
            need(blank(input.time), "time (for one mile, such as 15:20)");
            need(blank(input.heart_rate), "heart_rate (beats per minute at the end of the walk)");
            need(blank(input.weight), "weight (with its unit, such as 70 kg or 155 lb)");
            need(blank(input.age), "age");
            need(sex_missing, "sex (male or female)");
            "The Rockport formula uses all of them."
        }
    };
    Ok((!names.is_empty()).then(|| format!("Missing for the {}: {}. {hint}", test.name(), names.join(", "))))
}

pub fn calculate(input: &Input) -> Result<Estimate, String> {
    if let Some(message) = missing(input)? {
        return Err(message);
    }
    let mut notes = Vec::new();
    let test = parse::test(input.test)?;
    let sex = parse::sex(input.sex)?;
    let blank = |s: &str| s.trim().is_empty();
    let age = if blank(input.age) { None } else { Some(parse::age(input.age)?) };

    let mut read_as = Vec::new();
    let (exact, calculation) = match test {
        Test::Cooper => {
            let meters = parse::distance(input.distance, &COOPER_DISTANCE, &mut notes)?;
            if !blank(input.time) {
                parse::check_twelve_minutes(input.time)?;
            }
            read_as.push(format!("{} m in 12 minutes", plain(round(meters, 1))));
            (cooper(meters), format!("({} − 504.9) ÷ 44.73", plain(round(meters, 1))))
        }
        Test::Run => {
            let seconds = parse::time(input.time, &RUN_TIME, &mut notes)?;
            if !blank(input.distance) {
                parse::check_distance(input.distance, test, 1.5, &mut notes)?;
            }
            // 8 km/h; below it the formula's cost of running is not the cost of walking.
            if seconds > 1080.0 {
                notes.push("This is slower than 8 km/h (5 mph). If you walked much of it, the result is probably too high, because the formula is for running.".into());
            }
            read_as.push(format!("1.5 miles in {}", parse::clock(seconds)));
            (run(seconds / 60.0), format!("3.5 + 483 ÷ {}", plain(seconds / 60.0)))
        }
        Test::Rockport => {
            let seconds = parse::time(input.time, &WALK_TIME, &mut notes)?;
            if !blank(input.distance) {
                parse::check_distance(input.distance, test, 1.0, &mut notes)?;
            }
            let weight = parse::weight(input.weight, &mut notes)?;
            let heart_rate = parse::heart_rate(input.heart_rate)?;
            let (Some(age), Some(sex)) = (age, sex) else {
                return Err("Missing: age and sex.".into());
            };
            let minutes = seconds / 60.0;
            let exact = rockport(weight.pounds, f64::from(age), sex, minutes, heart_rate);
            read_as.push(format!("1 mile in {}, heart rate {} at the end, weight {}", parse::clock(seconds), plain(heart_rate), weight.shown));
            if !(WALK_RESULTS[0]..=WALK_RESULTS[1]).contains(&round(exact, 1)) {
                return Err(format!(
                    "These values give {} ml/kg/min, and the Rockport formula does not work outside {} to {}. They were read as: {}, {}, age {age}. Check the time, the heart rate and the unit of the weight.",
                    round(exact, 1), WALK_RESULTS[0], WALK_RESULTS[1], read_as[0], sex.key()
                ));
            }
            if seconds < 600.0 {
                notes.push("One mile in under 10 minutes is very fast for a walk. If you jogged, this formula does not apply.".into());
            }
            if heart_rate < 100.0 {
                notes.push(format!("A heart rate of {} is low for the end of a fast walk. The formula needs the rate right at the end; a resting heart rate, a slow walk or medicine that slows the heart, such as beta blockers, makes the result too high.", plain(heart_rate)));
            }
            if age < WALK_AGES[0] {
                notes.push(format!("The formula was made with people aged {} to {}. In a study of college students (Dolgener et al. 1994) it gave 16 to 23% too much, so this is probably too high.", WALK_AGES[0], WALK_AGES[1]));
            } else if age > WALK_AGES[1] {
                notes.push(format!("The formula was made with people aged {} to {}, so it is less certain at {age}.", WALK_AGES[0], WALK_AGES[1]));
            }
            let men = if sex == Sex::Male { " + 6.315" } else { "" };
            (exact, format!("132.853 − 0.0769 × {} − 0.3877 × {age}{men} − 3.2649 × {} − 0.1565 × {}", plain(round(weight.pounds, 2)), plain(minutes), plain(heart_rate)))
        }
    };
    if test == Test::Cooper && (sex == Some(Sex::Female) || age.is_some_and(|a| !(COOPER_AGES[0]..=COOPER_AGES[1]).contains(&a))) {
        notes.push(format!("Cooper's study had only men, aged {} to {}, so the result is less certain for you.", COOPER_AGES[0], COOPER_AGES[1]));
    }
    if test != Test::Rockport {
        let unused: Vec<&str> = [("weight", input.weight), ("heart rate", input.heart_rate)].iter().filter(|(_, v)| !blank(v)).map(|(name, _)| *name).collect();
        if !unused.is_empty() {
            notes.push(format!("Not used: {}. The formula for this test does not need it.", unused.join(" and ")));
        }
    }

    let vo2max = round(exact, 1);
    let likely = [round(vo2max - TYPICAL_ERROR, 1), round(vo2max + TYPICAL_ERROR, 1)];
    let (percentile, no_percentile) = match (age, sex) {
        (Some(age), Some(sex)) => match table::percentile(sex, age, vo2max, likely) {
            Some(p) => (Some(p), None),
            None => (None, Some(format!("No percentile: the table covers ages {} to {}, and {age} is outside it.", TABLE_AGES[0], TABLE_AGES[1]))),
        },
        (None, None) => (None, Some("No percentile: it needs your age and sex.".to_string())),
        (None, _) => (None, Some("No percentile: it also needs your age.".to_string())),
        (_, None) => (None, Some("No percentile: it also needs your sex, because the table has separate values for men and women.".to_string())),
    };
    if let Some(age) = age {
        read_as.push(format!("age {age}"));
    }
    if let Some(sex) = sex {
        read_as.push(sex.key().into());
    }
    Ok(Estimate {
        summary: format!("Estimated VO2 max: {vo2max} ml/kg/min ({}).", test.name()),
        test,
        vo2max,
        likely,
        mets: round(exact / 3.5, 1),
        percentile,
        no_percentile,
        read_as: read_as.join(", "),
        calculation: format!("{calculation} = {vo2max}"),
        notes,
    })
}

impl Estimate {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let mut lines = vec![self.summary.clone()];
        lines.push(format!("Typical error about ±{TYPICAL_ERROR}: for roughly two of three people a lab test would give {} to {}.", self.likely[0], self.likely[1]));
        if let Some(p) = &self.percentile {
            lines.push(format!("Fitness: {} for {}. With the typical error: {}.", p.text, p.group, p.with_error));
        }
        lines.extend(self.no_percentile.clone());
        lines.push(format!("That is {} METs (1 MET = 3.5 ml/kg/min).", self.mets));
        lines.push(String::new());
        lines.push(format!("Read as: {}.", self.read_as));
        lines.push(format!("Formula: {}", self.test.formula()));
        lines.push(self.calculation.clone());
        lines.push(format!("Source: {}.", self.test.source()));
        if self.percentile.is_some() {
            lines.push(format!("Percentiles: {TABLE_SOURCE}."));
        }
        lines.extend(self.notes.iter().map(|n| format!("Note: {n}")));
        lines.join("\n")
    }
}
