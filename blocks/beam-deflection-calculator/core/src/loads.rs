//! Reading the list of loads and positions along the beam.
use crate::beam::{Load, Support};
use crate::parse::{clean, key, length, length_unit, number, shorten, sig, FOOT, INCH, MAX_CHARS, MAX_LOAD_CHARS, POUND};

pub const MAX_LOADS: usize = 20;
/// Largest size of a load in N, N/m or N·m, and the smallest that is not zero.
const LARGEST: f64 = 1e12;
const SMALLEST: f64 = 1e-6;
const STANDARD_G: f64 = 9.80665;

/// What positions refer to. Lengths in m, `total` in spans.
pub struct Place {
    pub support: Support,
    pub span: f64,
    pub total: f64,
    /// Unit of positions without a unit: the one of the span.
    pub unit: &'static str,
}

pub struct Loads {
    pub loads: Vec<Load>,
    /// A load is in pounds or kips.
    pub imperial: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum What {
    Force,
    /// Force per length.
    Line,
    Couple,
}

#[derive(Clone, Copy, PartialEq)]
enum Turn {
    Down,
    Up,
    Clockwise,
    Counter,
}

struct Size {
    n: f64,
    unit: Option<(What, f64, bool)>,
    raw: String,
}

pub fn loads(text: &str, place: &Place, notes: &mut Vec<String>) -> Result<Loads, String> {
    let text = clean(&text.replace(['\n', '\r'], ";"), "loads", MAX_LOAD_CHARS)?;
    let items = split(&text);
    if items.is_empty() {
        return Err("loads is empty. Enter for example 10 kN at 2 m, or 5 kN/m for a uniform load.".into());
    }
    if items.len() > MAX_LOADS {
        return Err(format!("There can be at most {MAX_LOADS} loads; these are {}.", items.len()));
    }
    let mut out = Loads { loads: Vec::new(), imperial: false };
    let mut unclear_turn = None;
    for item in &items {
        let (load, imperial, turned) = one(item, place, notes)?;
        out.loads.push(load);
        out.imperial |= imperial;
        if !turned {
            unclear_turn = Some(item);
        }
    }
    if let Some(item) = unclear_turn {
        if items.len() > 1 {
            return Err(format!("load \"{}\": the direction matters together with other loads. Add clockwise or counterclockwise.", shorten(item)));
        }
        notes.push("loads: the moment was read as clockwise. Counterclockwise gives the same sizes with all directions reversed.".into());
    }
    let zero = |l: &Load| matches!(l, Load::Force { p: 0.0, .. } | Load::Couple { m: 0.0, .. } | Load::Spread { w1: 0.0, w2: 0.0, .. });
    if out.loads.iter().all(zero) {
        return Err("The load is 0, so nothing bends. Enter a load such as 10 kN at 2 m.".into());
    }
    Ok(out)
}

/// Loads are separated by ; or a new line, by + and by a comma before a space.
fn split(text: &str) -> Vec<String> {
    let c: Vec<char> = text.chars().collect();
    let mut items = vec![String::new()];
    for (i, &ch) in c.iter().enumerate() {
        let next = c.get(i + 1).copied().unwrap_or(' ');
        // The + in 1e+6 belongs to the number.
        let exponent = i >= 2 && matches!(c[i - 1], 'e' | 'E') && c[i - 2].is_ascii_digit();
        if ch == ';' || (ch == '+' && !exponent) || (ch == ',' && next == ' ') {
            items.push(String::new());
        } else if let Some(last) = items.last_mut() {
            last.push(ch);
        }
    }
    items.into_iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

/// One load, whether it is in imperial units, and whether its direction is clear.
fn one(item: &str, place: &Place, notes: &mut Vec<String>) -> Result<(Load, bool, bool), String> {
    let name = format!("load \"{}\"", shorten(item));
    let spaced = item.replace('@', " at ");
    let mut words: Vec<&str> = spaced.split_whitespace().collect();
    let is = |w: &str, list: &[&str]| list.iter().any(|l| w.eq_ignore_ascii_case(l));
    // The direction can be anywhere.
    let mut turns = Vec::new();
    words.retain(|w| {
        let turn = if is(w, &["down", "downward", "downwards"]) {
            Turn::Down
        } else if is(w, &["up", "upward", "upwards", "uplift"]) {
            Turn::Up
        } else if is(w, &["clockwise", "cw"]) {
            Turn::Clockwise
        } else if is(w, &["counterclockwise", "counter-clockwise", "anticlockwise", "anti-clockwise", "ccw"]) {
            Turn::Counter
        } else {
            return true;
        };
        turns.push(turn);
        false
    });
    let turn = turns.first().copied();
    if turns.iter().any(|t| Some(*t) != turn) {
        return Err(format!("{name} has two directions. Keep one of them."));
    }
    const PLACE: [&str; 7] = ["at", "from", "between", "over", "along", "across", "on"];
    let cut = words.iter().position(|w| is(w, &PLACE)).unwrap_or(words.len());
    let (head, tail) = words.split_at(cut);

    // Take the words around the number out of the first part.
    let (mut expected, mut rest) = (None, Vec::new());
    for w in head {
        let w = w.trim_end_matches(':');
        if is(w, &["point", "concentrated"]) {
            expected = Some(What::Force);
        } else if is(w, &["uniform", "uniformly", "distributed", "udl", "line"]) {
            expected = Some(What::Line);
        } else if is(w, &["moment", "couple", "torque"]) {
            expected = Some(What::Couple);
        } else if is(w, &["triangular", "varying", "trapezoidal"]) {
            if !head.iter().any(|w| is(w, &["to"])) {
                return Err(format!("{name}: it is not clear which end has the full load. Write 0 to 6 kN/m if it grows from left to right, or 6 to 0 kN/m if it gets smaller."));
            }
            expected = Some(What::Line);
        } else if !is(w, &["load", "force", "of", "a", "an", "the", "linear", "linearly"]) {
            rest.push(w);
        }
    }
    let parts: Vec<Vec<&str>> = rest.split(|w| is(w, &["to"])).map(<[&str]>::to_vec).collect();
    if parts.len() > 2 {
        return Err(format!("{name} cannot be read. Write a load that changes as 2 to 6 kN/m from 1 m to 3 m."));
    }
    let mut sizes = Vec::new();
    for p in &parts {
        sizes.push(size(&p.join(" "), &name, notes)?);
    }
    let Some((what, factor, imperial)) = sizes.iter().rev().find_map(|s| s.unit) else {
        let n = &sizes[0].raw;
        return Err(format!("{name} has no unit. Write {n} kN for a point load, {n} kN/m for a uniform load, or {n} kNm for a moment; in imperial units {n} lb, {n} lb/ft or {n} lb-ft."));
    };
    if sizes.iter().any(|s| s.unit.is_some_and(|u| u.0 != what)) {
        return Err(format!("{name}: both values must be loads per length, as in 2 to 6 kN/m."));
    }
    if sizes.len() == 2 && what != What::Line {
        return Err(format!("{name}: only a load per length can change from one value to another, as in 2 to 6 kN/m. Enter point loads one by one, separated by a semicolon."));
    }
    for s in &sizes {
        if s.n < 0.0 {
            let n = s.raw.trim_start_matches('-').trim_start();
            return Err(if what == What::Couple {
                format!("{name}: the meaning of the minus sign is not clear. Write {n} with clockwise or counterclockwise.")
            } else {
                format!("{name}: a minus sign can mean down or up. Write {n} for down, or {n} with the word up.")
            });
        }
    }
    let values: Vec<f64> = sizes.iter().map(|s| s.n * s.unit.map_or(factor, |u| u.1)).collect();
    if values.iter().any(|v| *v > LARGEST || (*v != 0.0 && *v < SMALLEST)) {
        return Err(format!("{name} is not between 0.000001 N and 1000000000 kN."));
    }
    let shown = sizes.iter().map(|s| s.raw.as_str()).collect::<Vec<_>>().join(" to ");
    if let Some(e) = expected.filter(|e| *e != what) {
        return Err(match (e, what) {
            (What::Line, What::Force) => format!(
                "{name}: a uniform load needs a force per length. Write {shown}/m (or /ft) if this is per length. If it is the total, divide it by the loaded length."
            ),
            (What::Force, What::Line) => format!("{name}: a point load needs a force such as 10 kN, not a force per length."),
            (What::Couple, _) => format!("{name}: a moment needs a unit of force times length, such as kNm or lb-ft."),
            _ => format!("{name}: the words and the unit do not fit. kN is a point load, kN/m a uniform load, kNm a moment."),
        });
    }
    let sign = match (turn, what) {
        (None, _) | (Some(Turn::Down), What::Force | What::Line) | (Some(Turn::Clockwise), What::Couple) => 1.0,
        (Some(Turn::Up), What::Force | What::Line) | (Some(Turn::Counter), What::Couple) => -1.0,
        (_, What::Couple) => return Err(format!("{name}: a moment turns clockwise or counterclockwise, not up or down.")),
        _ => return Err(format!("{name}: a force points down or up. For a moment, use a unit such as kNm.")),
    };
    let where_ = tail.join(" ");
    let load = if what == What::Line {
        let (from, to) = stretch(tail, place, &name, notes)?;
        let (w1, w2) = (values[0] * sign * place.span, values.last().copied().unwrap_or(0.0) * sign * place.span);
        Load::Spread { from, to, w1, w2 }
    } else {
        let at = match tail.first() {
            None if what == What::Couple => return Err(format!("{name}: say where the moment acts, for example {shown} at 2 m.")),
            None if place.total > 1.0 => return Err(format!("{name}: say where the load acts, for example {shown} at 2 m or {shown} at end.")),
            None if place.support == Support::Cantilever => {
                notes.push(format!("{name} has no position and was put at the free end."));
                1.0
            }
            None => {
                notes.push(format!("{name} has no position and was put at midspan."));
                0.5
            }
            Some(_) if tail[1..].iter().any(|w| is(w, &["and", "&", "at"])) => {
                return Err(format!("{name}: this looks like more than one load. Separate loads with a semicolon, each with its own size and position, as in 10 kN at 1 m; 10 kN at 3 m."));
            }
            Some(w) if is(w, &["at"]) => place.read(&tail[1..].join(" "), &name, notes)?,
            Some(_) => return Err(format!("{name}: \"{}\" is not clear for a load at one point. Write {shown} at 2 m.", shorten(&where_))),
        };
        if what == What::Force { Load::Force { p: values[0] * sign, at } } else { Load::Couple { m: values[0] * sign / place.span, at } }
    };
    Ok((load, imperial, what != What::Couple || turn.is_some() || values[0] == 0.0))
}

/// A number with a unit of force, force per length or moment.
fn size(text: &str, name: &str, notes: &mut Vec<String>) -> Result<Size, String> {
    let quoted = name.strip_prefix("load ").unwrap_or(name);
    let (n, unit, _) = number(text, "load", notes).map_err(|e| if text.is_empty() { format!("load {quoted} has no number. Write for example 10 kN at 2 m.") } else { format!("{e} (in load {quoted})") })?;
    let unit = unit.trim_end_matches('.');
    let unit = if unit.is_empty() { None } else { Some(force_unit(unit, name, n, notes)?) };
    Ok(Size { n, unit, raw: text.to_string() })
}

fn force_unit(unit: &str, name: &str, n: f64, notes: &mut Vec<String>) -> Result<(What, f64, bool), String> {
    const FORCES: [(&str, f64, bool); 18] = [
        ("kilonewtons", 1e3, false),
        ("kilonewton", 1e3, false),
        ("newtons", 1.0, false),
        ("newton", 1.0, false),
        ("pounds", POUND, true),
        ("pound", POUND, true),
        ("kips", POUND * 1e3, true),
        ("kip", POUND * 1e3, true),
        ("klbf", POUND * 1e3, true),
        ("klb", POUND * 1e3, true),
        ("lbf", POUND, true),
        ("lbs", POUND, true),
        ("lb", POUND, true),
        ("kgf", STANDARD_G, false),
        ("kg", STANDARD_G, false),
        ("kn", 1e3, false),
        ("mn", 1e6, false),
        ("n", 1.0, false),
    ];
    let k = key(unit);
    let separator = |c: char| matches!(c, '·' | '⋅' | '*' | '.' | '-' | '×');
    if unit.starts_with('m') && k.starts_with("mn") {
        return Err(format!("{name}: \"mN\" is millinewtons, but meganewtons may be meant. Write {n} MN or {} N.", sig(n / 1000.0)));
    }
    match k.as_str() {
        "plf" => return Ok((What::Line, POUND / FOOT, true)),
        "klf" => return Ok((What::Line, POUND * 1e3 / FOOT, true)),
        "pli" => return Ok((What::Line, POUND / INCH, true)),
        "t" | "ton" | "tons" | "tonne" | "tonnes" | "t/m" | "tf" | "tonf" => {
            return Err(format!("{name}: tons differ. A metric ton weighs 9.80665 kN, a US short ton 8.8964 kN (2000 lb), a long ton 9.964 kN (2240 lb). Enter the load in kN or lb."));
        }
        "psf" | "ksf" | "psi" | "pa" | "kpa" | "mpa" => return Err(area(name, unit)),
        _ => {}
    }
    // "k" is common for kip in the US.
    if let Some(rest) = k.strip_prefix('k').filter(|r| r.is_empty() || r.starts_with('/') || r.starts_with(separator) || length_unit(r).is_some_and(|u| u.0 == "ft" || u.0 == "in")) {
        if !rest.starts_with(separator) || length_unit(rest.trim_start_matches(separator)).is_some() {
            notes.push(format!("{name}: k was read as kips (1000 pounds)."));
            return force_unit(&format!("kip{rest}"), name, n, notes);
        }
    }
    for (prefix, newtons, imperial) in FORCES {
        let Some(rest) = k.strip_prefix(prefix) else { continue };
        let found = if rest.is_empty() {
            Some((What::Force, newtons))
        } else if let Some(per) = rest.strip_prefix('/').or_else(|| rest.strip_prefix("per")) {
            if per.ends_with('2') {
                return Err(area(name, unit));
            }
            length_unit(per).map(|u| (What::Line, newtons / u.1))
        } else {
            length_unit(rest.trim_start_matches(separator)).map(|u| (What::Couple, newtons * u.1))
        };
        if let Some((what, factor)) = found {
            if prefix == "kg" {
                notes.push(format!("{name}: {} kg was read as its weight, {} N (9.80665 m/s²).", sig(n), sig(n * STANDARD_G)));
            }
            return Ok((what, factor, imperial));
        }
    }
    // ft-lb and in-kip.
    for prefix in ["ft", "foot", "feet", "inch", "in", "m"] {
        let Some(rest) = k.strip_prefix(prefix) else { continue };
        let force = rest.trim_start_matches(separator);
        let force = if force == "k" { "kip" } else { force };
        if let (Some(f), Some(l)) = (FORCES.iter().find(|f| f.0 == force), length_unit(prefix)) {
            return Ok((What::Couple, f.1 * l.1, f.2));
        }
    }
    let hint = if length_unit(&k).is_some() {
        " is a length. If this is a position, put at before it and separate loads with a semicolon."
    } else {
        " cannot be read. Write for example 10 kN at 2 m, 5 kN/m from 1 m to 3 m, or 4 kNm clockwise at 2 m, with a semicolon between loads."
    };
    Err(format!("{name}: \"{}\"{hint}", shorten(unit)))
}

fn area(name: &str, unit: &str) -> String {
    format!("{name}: {} is a load per area. Multiply it by the width that the beam carries, for example 3 kN/m2 x 0.4 m = 1.2 kN/m.", shorten(unit))
}

/// "from 1 m to 3 m", or nothing for the whole beam.
fn stretch(tail: &[&str], place: &Place, name: &str, notes: &mut Vec<String>) -> Result<(f64, f64), String> {
    let is = |w: &str, list: &[&str]| list.iter().any(|l| w.eq_ignore_ascii_case(l));
    let help = || format!("{name}: write where a load per length starts and ends, for example from 1 m to 3 m, or nothing after the load for the whole beam.");
    let Some(first) = tail.first() else {
        if place.total > 1.0 {
            notes.push(format!("{name} was put on the whole beam, with the overhang. For only the part between the supports, add from 0 to L."));
        }
        return Ok((0.0, place.total));
    };
    let words = &tail[1..];
    if is(first, &["over", "along", "across", "on"]) {
        let full = words.iter().all(|w| is(w, &["the", "full", "whole", "entire", "complete", "beam", "span", "length", "of"]));
        let clear = words.iter().any(|w| is(w, &["full", "whole", "entire", "complete", "beam", "span"]));
        if !(full && clear) {
            return Err(help());
        }
        if place.total > 1.0 && words.iter().any(|w| is(w, &["span"])) {
            return Err(format!("{name}: it is not clear if the load is also on the overhang. Add from 0 to L for the part between the supports, or nothing for the whole beam."));
        }
        return Ok((0.0, place.total));
    }
    if !is(first, &["from", "between"]) {
        return Err(help());
    }
    // "from 1 m to 3 m from the left end": the reference is for both.
    let (words, reference) = match words.iter().position(|w| is(w, &["from"])) {
        Some(i) => (&words[..i], Some(place.named_or(&words[i + 1..].join(" "), name)?)),
        None => (words, None),
    };
    let Some(cut) = words.iter().position(|w| is(w, &["to", "and", "until", "-"])) else { return Err(help()) };
    let (a, b) = (words[..cut].join(" "), words[cut + 1..].join(" "));
    if a.is_empty() || b.is_empty() {
        return Err(help());
    }
    // "from 1 to 3 ft" and "from 1 ft to 3": both are in feet.
    let unit = |s: &str| number(s, name, &mut Vec::new()).ok().and_then(|(_, u, _)| length_unit(&key(u))).map(|u| u.0);
    let near = |other: &str| Place { unit: unit(other).unwrap_or(place.unit), ..*place };
    let (mut from, mut to) = (near(&b).raw(&a, name, notes)?, near(&a).raw(&b, name, notes)?);
    if let Some(end) = reference.filter(|r| *r > 0.0) {
        (from, to) = (end - to, end - from);
    }
    let (from, to) = (place.inside(from, name)?, place.inside(to, name)?);
    if to - from < 1e-6 {
        return Err(format!("{name}: the load must end to the right of where it starts, at least a millionth of the span further."));
    }
    Ok((from, to))
}

impl Place {
    /// A position in spans.
    pub fn read(&self, text: &str, name: &str, notes: &mut Vec<String>) -> Result<f64, String> {
        let text = clean(text, name, MAX_CHARS)?;
        let words: Vec<&str> = text.split_whitespace().collect();
        let Some(i) = words.iter().position(|w| w.eq_ignore_ascii_case("from")) else {
            return self.inside(self.raw(&text, name, notes)?, name);
        };
        let distance = self.raw(&words[..i].join(" "), name, notes)?;
        let end = self.named_or(&words[i + 1..].join(" "), name)?;
        self.inside(if end == 0.0 { distance } else { end - distance }, name)
    }

    /// The end of the beam that a distance is measured from.
    fn named_or(&self, text: &str, name: &str) -> Result<f64, String> {
        match self.named(text, name)? {
            Some(x) if x == 0.0 || x == self.total => Ok(x),
            Some(_) => Err(format!("{name}: a distance from \"{}\" could go to either side. Give the distance from the left end.", shorten(text))),
            None => Err(format!("{name}: \"from {}\" is not clear. Give the distance from {}.", shorten(text), self.origin())),
        }
    }

    fn origin(&self) -> &'static str {
        if matches!(self.support, Support::Cantilever | Support::Propped) { "the fixed end" } else { "the left end" }
    }

    /// Points of the beam that have a name.
    fn named(&self, text: &str, name: &str) -> Result<Option<f64>, String> {
        let k: String = text.to_lowercase().chars().filter(|c| !matches!(c, ' ' | '-')).collect();
        let k = k.strip_prefix("the").unwrap_or(&k);
        let fixed_left = matches!(self.support, Support::Cantilever | Support::Propped);
        let (free, over) = (self.support == Support::Cantilever, self.total > 1.0);
        let unclear = |fix: &str| Err(format!("{name}: \"{}\" is not clear for this beam. Write {fix}.", shorten(text)));
        Ok(Some(match k {
            "midspan" => 0.5,
            "mid" | "middle" | "center" | "centre" | "midpoint" | "middleofthebeam" | "centerofthebeam" | "centreofthebeam" => {
                if over {
                    return unclear("midspan for the middle between the supports, or a distance");
                }
                0.5
            }
            "fixedend" | "fixedsupport" | "wall" if fixed_left => 0.0,
            "support" if free => 0.0,
            "freeend" | "tip" if free || over => self.total,
            "end" if free || over => self.total,
            "roller" | "pin" | "pinnedend" | "propped" | "prop" | "propend" | "proppedend" | "pinnedsupport" | "rollersupport" | "simplesupport" if self.support == Support::Propped => 1.0,
            "left" | "leftend" | "leftsupport" | "right" | "rightend" | "rightsupport" if fixed_left => {
                return unclear(if free { "from the fixed end or from the free end" } else { "from the fixed end or from the roller" });
            }
            "left" | "leftend" | "leftsupport" | "start" => 0.0,
            "right" if over => return unclear("right support or right end"),
            "right" | "rightend" => self.total,
            "rightsupport" => 1.0,
            "end" | "support" | "ends" | "supports" => return unclear("left end or right end"),
            _ => return Ok(None),
        }))
    }

    /// A position in spans that may be outside the beam.
    fn raw(&self, text: &str, name: &str, notes: &mut Vec<String>) -> Result<f64, String> {
        if let Some(x) = self.named(text, name)? {
            return Ok(x);
        }
        if let Some(x) = part_of_span(text) {
            return Ok(x);
        }
        if text.is_empty() {
            return Err(format!("{name}: the position is missing. Write for example at 2 m."));
        }
        let q = length(text, "position", Some(self.unit), notes).map_err(|e| if name == "position" { e } else { format!("{e} (in {name})") })?.0;
        if q.given.is_none() {
            bare(q.value, text, self.unit, self.total * self.span).map_err(|e| format!("{name}: {e}"))?;
        }
        Ok(q.value / self.span)
    }

    fn inside(&self, x: f64, name: &str) -> Result<f64, String> {
        // The same point in two units, or 2/3 + 1/3, can differ in the last digit.
        for end in [0.0, 1.0, self.total] {
            if (x - end).abs() < 1e-9 {
                return Ok(end);
            }
        }
        if (0.0..=self.total).contains(&x) {
            return Ok(x);
        }
        let size = length_unit(self.unit).map_or(1.0, |u| u.1);
        let show = |x: f64| format!("{} {}", sig(x * self.span / size), self.unit);
        Err(format!("{name}: {} is outside the beam, which goes from 0 at {} to {}.", show(x), self.origin(), show(self.total)))
    }
}

/// "L/3", "2L/3", "2/3 L" and "0.4 L".
fn part_of_span(text: &str) -> Option<f64> {
    let k = key(text).replace('*', "");
    let (before, after) = k.split_once('l')?;
    let plain = |s: &str| s.bytes().all(|b| b.is_ascii_digit() || b == b'.').then(|| s.parse::<f64>().ok()).flatten();
    let factor = match before.split_once('/') {
        Some((a, b)) => plain(a)? / plain(b)?,
        None if before.is_empty() => 1.0,
        None => plain(before)?,
    };
    let x = if after.is_empty() { factor } else { factor / plain(after.strip_prefix('/')?)? };
    x.is_finite().then_some(x)
}

/// Refuse a number without a unit that fits the beam in the unit of the span,
/// such as mm, and also in m or ft.
pub fn bare(meters: f64, text: &str, unit: &str, most: f64) -> Result<(), String> {
    let (other, size) = match unit {
        "mm" | "cm" => ("m", 1.0),
        "in" => ("ft", FOOT),
        _ => return Ok(()),
    };
    let n = meters / length_unit(unit).map_or(1.0, |u| u.1);
    if n > 0.0 && n * size <= most * (1.0 + 1e-9) {
        let text = text.trim();
        return Err(format!("{text} has no unit and could be {text} {unit} or {text} {other}. Write one of them."));
    }
    Ok(())
}
