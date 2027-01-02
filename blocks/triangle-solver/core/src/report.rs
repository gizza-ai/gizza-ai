//! The result as text.
use crate::show::Style;
use crate::solve::{Case, Triangle, ANGLES, SIDES};
use crate::steps::steps;

pub struct Outcome {
    /// The parts as they were read.
    pub given: String,
    pub case: Case,
    /// One, or two for some SSA inputs.
    pub triangles: Vec<Triangle>,
    pub notes: Vec<String>,
    pub(crate) style: Style,
}

fn round(text: &str) -> f64 {
    text.parse().unwrap_or(f64::NAN)
}

impl Outcome {
    /// The unit of the sides, or empty.
    pub fn unit(&self) -> &'static str {
        self.style.unit
    }

    /// As the text shows it.
    pub fn round(&self, v: f64) -> f64 {
        round(&self.style.number(v))
    }

    pub fn round_degrees(&self, v: f64) -> f64 {
        round(&self.style.degrees(v))
    }

    pub fn kind(&self, t: &Triangle) -> String {
        t.kind(self.style)
    }

    pub fn steps(&self, t: &Triangle) -> Vec<String> {
        steps(self.case, t, self.triangles.len() == 2, self.style)
    }

    pub fn case_text(&self) -> String {
        let words = match self.case.name() {
            "SSS" => "three sides",
            "SAS" => "two sides and the angle between them",
            "ASA" => "two angles and the side between them",
            "AAS" => "two angles and a side opposite one of them",
            _ => "two sides and an angle opposite one of them",
        };
        format!("{}, {words}", self.case.name())
    }

    fn brief(&self, t: &Triangle) -> String {
        let s = self.style;
        let sides: Vec<String> = (0..3).map(|i| format!("{} = {}", SIDES[i], s.length(t.sides[i]))).collect();
        let angles: Vec<String> = (0..3).map(|i| format!("{} = {}", ANGLES[i], s.angle(t.angles[i]))).collect();
        format!("{}; {}; area {}; perimeter {}", sides.join(", "), angles.join(", "), s.area(t.area), s.length(t.perimeter()))
    }

    /// One line for the answer.
    pub fn result(&self) -> String {
        match self.triangles.as_slice() {
            [one, two] => format!("Two triangles fit. 1: {}. 2: {}", self.brief(one), self.brief(two)),
            all => all.iter().map(|t| self.brief(t)).collect(),
        }
    }

    fn full(&self, t: &Triangle) -> String {
        let s = self.style;
        let mut lines = Vec::new();
        for i in 0..3 {
            lines.push(format!("Side {} = {}", SIDES[i], s.length(t.sides[i])));
        }
        for i in 0..3 {
            let (degrees, radians) = (format!("{}°", s.degrees(t.angles[i])), format!("{} rad", s.radians(t.angles[i])));
            let (first, second) = if s.radians { (radians, degrees) } else { (degrees, radians) };
            lines.push(format!("Angle {} = {first} ({second})", ANGLES[i]));
        }
        lines.push(format!("Area = {}", s.area(t.area)));
        lines.push(format!("Perimeter = {}", s.length(t.perimeter())));
        let three = |v: [f64; 3]| (0..3).map(|i| format!("{} on {}", s.length(v[i]), SIDES[i])).collect::<Vec<_>>().join(", ");
        lines.push(format!("Heights = {}", three(t.heights())));
        lines.push(format!("Medians = {}", three(t.medians())));
        lines.push(format!("Inscribed circle radius = {}", s.length(t.inradius())));
        lines.push(format!("Circumscribed circle radius = {}", s.length(t.circumradius())));
        lines.push(format!("Type = {}", t.kind(s)));
        lines.join("\n")
    }

    pub fn report(&self) -> String {
        let steps = |t: &Triangle| self.steps(t).iter().enumerate().map(|(i, s)| format!("\n{}. {s}", i + 1)).collect::<String>();
        let mut out = format!("Given: {} ({})\n", self.given, self.case_text());
        match self.triangles.as_slice() {
            [one, two] => {
                out += "Two different triangles fit.\n";
                for (n, t) in [one, two].into_iter().enumerate() {
                    out += &format!("\nTriangle {}\n{}\n", n + 1, self.full(t));
                }
                out += &format!("\nSteps for triangle 1:{}\n\nSteps for triangle 2:{}", steps(one), steps(two));
            }
            all => {
                for t in all {
                    out += &format!("\n{}\n\nSteps:{}", self.full(t), steps(t));
                }
            }
        }
        if !self.notes.is_empty() {
            out += "\n\nNotes:";
            for note in &self.notes {
                out += &format!("\n- {note}");
            }
        }
        out
    }
}
