//! One pan, or several of one size, from text.
use crate::number::show;
use crate::words::{count_word, read, tidy, Shape, Token, Unit, EXAMPLES, MAX_CHARS};
use gizza_ai_number_text::shorten;
use std::f64::consts::PI;

pub const MIN_SIDE_IN: f64 = 1.0;
pub const MAX_SIDE_IN: f64 = 40.0;
pub const MIN_DEPTH_IN: f64 = 0.5;
pub const MAX_DEPTH_IN: f64 = 6.0;
/// A number of pans in digits. More must be in words: "8 8 in square" is unclear.
pub const MAX_DIGIT_COUNT: f64 = 4.0;
/// From here a number without a unit is probably cm.
const PROBABLY_CM: f64 = 20.0;

/// A pan as written. The unit can still be missing.
#[derive(Debug)]
pub struct Raw {
    count: u32,
    shape: Shape,
    a: f64,
    b: f64,
    depth: Option<(f64, Option<Unit>)>,
    pub unit: Option<Unit>,
}

#[derive(Clone, Copy, Debug)]
pub struct Pan {
    pub count: u32,
    pub shape: Shape,
    /// Diameter, or the sides
    pub a: f64,
    pub b: f64,
    pub unit: Unit,
    pub depth: Option<(f64, Unit)>,
}

impl Pan {
    /// Of one pan, in cm²
    pub fn area(&self) -> f64 {
        let square = self.unit.cm() * self.unit.cm();
        match self.shape {
            Shape::Round => PI * self.a * self.a / 4.0 * square,
            _ => self.a * self.b * square,
        }
    }
    pub fn total_area(&self) -> f64 {
        self.area() * f64::from(self.count)
    }
    pub fn depth_cm(&self) -> Option<f64> {
        self.depth.map(|(d, u)| d * u.cm())
    }
    /// Of all pans, in ml
    pub fn volume(&self) -> Option<f64> {
        self.depth_cm().map(|d| d * self.total_area())
    }
    /// `9 × 13 in` or `9 in`
    pub fn size(&self) -> String {
        let (a, unit) = (show(self.a, 6), self.unit.name());
        match self.shape {
            Shape::Round => format!("{a} {unit}"),
            _ => format!("{a} × {} {unit}", show(self.b, 6)),
        }
    }
    pub fn shape_name(&self) -> &'static str {
        match self.shape {
            Shape::Round => "round",
            Shape::Square => "square",
            Shape::Rectangular => "rectangular",
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Number {
    value: f64,
    whole: bool,
    unit: Option<Unit>,
}

impl Number {
    fn can_be_count(&self) -> bool {
        self.whole && self.unit.is_none() && self.value <= MAX_DIGIT_COUNT
    }
}

/// Numbers with x between them.
#[derive(Debug, Default)]
struct Group {
    numbers: Vec<Number>,
    deep: bool,
    after_comma: bool,
}

#[derive(Default)]
struct Parts {
    groups: Vec<Group>,
    count: Option<u32>,
    shape: Option<Shape>,
    springform: bool,
    plural: bool,
}

fn collect(tokens: &[Token]) -> Result<Parts, String> {
    let mut parts = Parts::default();
    let (mut joined, mut next_is_depth) = (false, false);
    let mut before: Option<Token> = None;
    let mut dashed = false;
    for token in tokens {
        match *token {
            Token::Dash => {
                dashed = true;
                continue;
            }
            Token::Number { value, whole } => {
                if dashed && matches!(before, Some(Token::Number { .. })) {
                    return Err(format!("two numbers with a dash are unclear. {EXAMPLES}, and a half as 8 1/2"));
                }
                let number = Number { value, whole, unit: None };
                match parts.groups.last_mut().filter(|_| joined) {
                    Some(group) => group.numbers.push(number),
                    None => parts.groups.push(Group { numbers: vec![number], deep: std::mem::take(&mut next_is_depth), after_comma: before == Some(Token::Comma) }),
                }
                joined = false;
            }
            Token::Times => match before {
                Some(Token::Number { .. } | Token::Unit(_)) => joined = true,
                Some(Token::Count(_)) => {}
                _ => return Err("an x must be between two sizes, such as 9 x 13 in. The number of pans goes in front and the depth gets a word: two 9 in rounds, 2 in deep".into()),
            },
            Token::Unit(unit) => match before {
                Some(Token::Number { .. }) => {
                    if let Some(n) = parts.groups.last_mut().and_then(|g| g.numbers.last_mut()) {
                        n.unit = Some(unit);
                    }
                }
                Some(Token::Shape(Shape::Square)) => return Err("square inches or square cm are an area. Write the side of the pan, such as 8 in square or 8x8 in".into()),
                _ => return Err(format!("there is no number in front of \"{}\". {EXAMPLES}", unit.name())),
            },
            Token::Deep => match (before, parts.groups.last_mut()) {
                (Some(Token::Number { .. } | Token::Unit(_)), Some(group)) => group.deep = true,
                _ => next_is_depth = true,
            },
            Token::Count(n) => {
                if parts.count.is_some() || !parts.groups.is_empty() {
                    return Err("write the number of pans once and in front, such as two 9 in rounds".into());
                }
                parts.count = Some(n);
            }
            Token::Shape(shape) => {
                if parts.shape.is_some_and(|s| s != shape) {
                    return Err("there are two shapes. Write round, square or rectangular".into());
                }
                parts.shape = Some(shape);
            }
            Token::Springform => parts.springform = true,
            Token::Plural => parts.plural = true,
            Token::Comma | Token::Other => {}
        }
        if joined && !matches!(token, Token::Times) {
            return Err("after x comes the next side, such as 9 x 13 in".into());
        }
        dashed = false;
        before = Some(*token);
    }
    if joined {
        return Err("after x comes the next side, such as 9 x 13 in".into());
    }
    if next_is_depth {
        return Err("say how deep the pan is, such as 2 in deep, or leave the word out".into());
    }
    Ok(parts)
}

/// The depth out of its own group (`2 in deep`), or the last number of `9 x 13 x 2 in deep`.
fn take_depth(groups: &mut Vec<Group>) -> Result<Option<Number>, String> {
    let deep: Vec<usize> = (0..groups.len()).filter(|i| groups[*i].deep).collect();
    let i = match deep[..] {
        [] => return Ok(None),
        [i] => i,
        _ => return Err("there are two depths. Write one, such as 2 in deep".into()),
    };
    let found = groups[i].numbers.pop();
    if groups[i].numbers.is_empty() {
        groups.remove(i);
    } else if let (Some(unit), Some(last)) = (found.and_then(|n| n.unit), groups[i].numbers.last_mut()) {
        // 9 x 13 x 2 in deep
        last.unit = last.unit.or(Some(unit));
    }
    Ok(found)
}

/// `name` is "Recipe pan" or "Your pan". Errors are whole sentences.
pub fn parse(text: &str, name: &str, names: &[&str], notes: &mut Vec<String>) -> Result<Raw, String> {
    let fail = |e: String| format!("{name}: {e}.");
    if text.chars().count() > MAX_CHARS {
        return Err(fail(format!("the text is longer than {MAX_CHARS} characters. {EXAMPLES}")));
    }
    let clean = tidy(text, names, notes);
    if clean.is_empty() {
        return Err(fail(format!("enter the shape and size. {EXAMPLES}")));
    }
    let words = read(&clean).map_err(fail)?;
    for (raw, value) in &words.commas {
        notes.push(format!("{name}: {raw} was read as {}, with a decimal comma.", show(*value, 12)));
    }
    understand(&words.tokens, name, notes).map_err(|e| fail(format!("\"{}\": {e}", shorten(&clean, 40))))
}

fn understand(tokens: &[Token], name: &str, notes: &mut Vec<String>) -> Result<Raw, String> {
    let mut parts = collect(tokens)?;
    let mut depth = take_depth(&mut parts.groups)?;
    // 2 9-inch rounds, 2 round 9-inch pans
    if parts.groups.len() == 2 && parts.count.is_none() {
        if let ([n], Some(size)) = (&parts.groups[0].numbers[..], parts.groups[1].numbers.first()) {
            if n.whole && n.unit.is_none() && n.value > MAX_DIGIT_COUNT && n.value <= 12.0 {
                return Err(format!("the numbers are unclear. Write x between two sides, such as 9 x 13 in, or the number of pans as a word, such as {} 8 in rounds", count_word(n.value as u32)));
            }
            if n.can_be_count() && n.value <= size.value && !parts.groups[1].after_comma {
                parts.count = Some(n.value as u32);
                parts.groups.remove(0);
            }
        }
    }
    let mut sides = match parts.groups.len() {
        0 => return Err(format!("the size is missing. {EXAMPLES}")),
        1 => parts.groups.remove(0).numbers,
        _ => return Err("there is more than one size. Write one, with x between two sides and a word for the depth, such as 9 x 13 in, 2 in deep".into()),
    };
    if parts.springform && parts.shape.is_none() {
        parts.shape = Some(Shape::Round);
        notes.push(format!("{name}: a springform pan was taken as round."));
    }
    let straight = matches!(parts.shape, Some(Shape::Round | Shape::Square));
    match sides[..] {
        [_] => {}
        [a, b] if straight && !(parts.shape == Some(Shape::Square) && a.value == b.value) => {
            let word = if parts.shape == Some(Shape::Round) { "round" } else { "square" };
            if a.value < b.value && a.can_be_count() && parts.count.is_none() {
                parts.count = Some(a.value as u32);
                sides.remove(0);
                if a.value > 1.0 {
                    notes.push(format!("{name}: {} x {} {word} was read as {} pans. For a depth, write it with the word deep.", show(a.value, 6), show(b.value, 6), count_word(a.value as u32)));
                }
            } else if a.value > b.value && depth.is_none() {
                let unit = b.unit.or(a.unit).unwrap_or(Unit::In);
                let pans = a.whole && a.unit.is_none() && a.value <= 12.0 && parts.count.is_none();
                if pans && (unit != Unit::In || b.value > 3.0) {
                    return Err(format!("this can be {} {word} pans or one pan with its depth. Write for example {} {} {} {word}s, or {} {} {word}, {} {} deep",
                        count_word(a.value as u32), count_word(a.value as u32), show(b.value, 6), unit.name(), show(a.value, 6), unit.name(), show(b.value, 6), unit.name()));
                }
                depth = sides.pop();
                sides[0].unit = sides[0].unit.or(b.unit);
                notes.push(format!("{name}: {} x {} {word} was read as {} across and {} deep.", show(a.value, 6), show(b.value, 6), show(a.value, 6), show(b.value, 6)));
            } else {
                return Err(format!("a {word} pan has one size. Write for example 9 in {word}, and for two different sides 9 x 13 in"));
            }
        }
        [Number { unit: Some(x), .. }, Number { unit: Some(y), .. }] if x != y => {
            return Err("the sides have two units. Write both in inches or both in cm".into());
        }
        [a, b] => {
            let unit = b.unit.or(a.unit).unwrap_or(Unit::In);
            let small = a.value.min(b.value) * unit.cm() / 2.54;
            if parts.shape.is_none() && a.value != b.value && small <= MAX_DIGIT_COUNT {
                return Err("the small number can be a side, a depth or a number of pans. Write for example 4 x 14 in rectangular, 9 in round, 2 in deep, or two 9 in rounds".into());
            }
        }
        [a, b, c] => {
            if parts.shape == Some(Shape::Round) {
                return Err("a round pan has one size. Write for example two 9 in rounds, 2 in deep".into());
            }
            if parts.shape == Some(Shape::Square) && a.value != b.value {
                return Err("a square pan has two equal sides. Write for example two 8 in squares, 2 in deep".into());
            }
            if depth.is_some() {
                return Err("there are too many numbers. Write for example two 9 x 13 in pans, 2 in deep".into());
            }
            if c.value >= a.value.min(b.value) {
                return Err("it is not clear which number is the depth or the number of pans. Write for example 9 x 13 in, 2 in deep, or two 9 x 13 in pans".into());
            }
            if matches!((a.unit, b.unit), (Some(x), Some(y)) if x != y) {
                return Err("the sides have two units. Write both in inches or both in cm".into());
            }
            depth = sides.pop();
            sides[1].unit = sides[1].unit.or(a.unit).or(c.unit);
        }
        _ => return Err("there are too many numbers. Write for example two 9 x 13 in pans, 2 in deep".into()),
    }
    let (a, b) = (sides[0], *sides.last().unwrap_or(&sides[0]));
    let shape = match (parts.shape, sides.len()) {
        (Some(Shape::Rectangular), 1) => return Err("a rectangular pan has two sides. Write for example 9 x 13 in".into()),
        (None, 1) if a.value < MIN_SIDE_IN => return Err("write the size inside the rim, such as 9x13 in or 13x18 in".into()),
        (None, 1) => return Err(format!("is it round or square? Write for example {0} round or {0} square", format_args!("{} {}", show(a.value, 6), a.unit.unwrap_or(Unit::In).name()))),
        (Some(Shape::Round), _) => Shape::Round,
        _ if a.value == b.value => Shape::Square,
        _ => Shape::Rectangular,
    };
    let count = match parts.count {
        Some(n) => n,
        None if parts.plural => return Err("how many pans? Write for example two 9 in rounds, or 9 in round for one".into()),
        None => 1,
    };
    Ok(Raw { count, shape, a: a.value, b: b.value, depth: depth.map(|d| (d.value, d.unit)), unit: a.unit.or(b.unit) })
}

impl Raw {
    /// Settles the unit. `other` is the unit that is written for the other pan.
    pub fn finish(self, other: Option<Unit>, name: &str, notes: &mut Vec<String>) -> Result<Pan, String> {
        let largest = self.a.max(self.b);
        let depth_unit = self.depth.and_then(|(_, u)| u);
        let unit = match self.unit {
            Some(unit) => unit,
            None => {
                let sizes = if self.a == self.b { show(self.a, 6) } else { format!("{} x {}", show(self.a, 6), show(self.b, 6)) };
                if largest >= PROBABLY_CM || other.is_some_and(|u| u != Unit::In) || depth_unit.is_some_and(|u| u != Unit::In) {
                    return Err(format!("{name}: is {sizes} in cm or inches? Write the unit after the number: {sizes} cm or {sizes} in."));
                }
                notes.push(format!("{name}: {sizes} has no unit and was read as inches. For cm, write {sizes} cm."));
                Unit::In
            }
        };
        let inches = |v: f64, u: Unit| v * u.cm() / 2.54;
        let within = |v: f64, low: f64, high: f64| v >= low - 1e-9 && v <= high + 1e-9;
        for side in [self.a, self.b] {
            if !within(inches(side, unit), MIN_SIDE_IN, MAX_SIDE_IN) {
                return Err(format!("{name}: {} {} is not a size this tool takes. A side or diameter must be 1 to 40 in (2.54 to 101.6 cm).", show(side, 6), unit.name()));
            }
        }
        if let Some((depth, None)) = self.depth {
            if self.unit.is_some() {
                notes.push(format!("{name}: the depth has no unit and was read as {} {}.", show(depth, 6), unit.name()));
            }
        }
        let depth = self.depth.map(|(d, u)| (d, u.unwrap_or(unit)));
        if let Some((d, u)) = depth {
            if !within(inches(d, u), MIN_DEPTH_IN, MAX_DEPTH_IN) {
                return Err(format!("{name}: a depth of {} {} is not possible here. It must be 0.5 to 6 in (1.27 to 15.24 cm).", show(d, 6), u.name()));
            }
        }
        Ok(Pan { count: self.count, shape: self.shape, a: self.a, b: self.b, unit, depth })
    }
}
