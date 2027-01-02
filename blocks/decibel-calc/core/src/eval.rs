//! Calculates what the parser found.
use crate::parse::{Body, Query, Target, Term};
use crate::report::{base, clean, db, linear, sentence};
use crate::units::{Dim, Kind, Level, Linear, Unit, DBM, DBV, LEVELS, SPL};
use crate::{Answer, Combine, Output, Quantity, MAX_LINEAR, MIN_LINEAR};

const SAME_IMPEDANCE: &str = "A voltage ratio in dB equals the power ratio in dB only if both voltages are across the same impedance.";
const INCOHERENT: &str = "As levels: for unrelated (incoherent) sources, whose powers add. Decibels of separate sources are not added like ordinary numbers.";

pub fn in_range(v: f64, unit: &str) -> Result<f64, String> {
    if (MIN_LINEAR..=MAX_LINEAR).contains(&v) {
        Ok(v)
    } else {
        let what = if unit.is_empty() { "a ratio".to_string() } else { format!("a value in {unit}") };
        Err(format!("This gives {what} outside the limits of 1e-300 to 1e300."))
    }
}

/// Rounding noise around zero is zero.
fn level_of(ratio: f64, kind: Kind) -> f64 {
    let l = kind.factor() * ratio.log10();
    if l.abs() < 1e-13 { 0.0 } else { l }
}

fn from_db(l: f64, kind: Kind) -> f64 {
    10f64.powf(l / kind.factor())
}

fn quantity(v: f64, unit: &str, text: String) -> Quantity {
    Quantity { value: clean(v), unit: unit.into(), text }
}

fn in_db(v: f64, unit: &str) -> Quantity {
    quantity(v, unit, format!("{} {unit}", db(v)))
}

fn in_linear(si: f64, l: &Linear) -> Quantity {
    let v = si / l.factor;
    quantity(v, &l.name, if l.factor == 1.0 { base(v, &l.name) } else { format!("{} {}", linear(v), l.name) })
}

fn show(t: &Term) -> String {
    let value = match t.unit {
        Unit::Linear(_) => linear(t.value),
        _ => db(t.value),
    };
    let times = if t.count == 1.0 { String::new() } else { format!("{} × ", linear(t.count)) };
    format!("{times}{value} {}", t.unit.name())
}

/// A long list in a formula is shortened.
fn joined(terms: &[Term], piece: impl Fn(&Term) -> String) -> String {
    let mut s = String::new();
    for (i, t) in terms.iter().enumerate() {
        if terms.len() > 8 && i == 6 {
            return s + &format!(" … ({} terms)", terms.len());
        }
        s += match (i, t.minus) {
            (0, false) => "",
            (0, true) => "-",
            (_, false) => " + ",
            (_, true) => " - ",
        };
        s += &piece(t);
    }
    s
}

struct Value {
    dim: Dim,
    si: f64,
    /// The level it came from, which is exact where `si` is rounded.
    source: Option<&'static Level>,
    /// First part of the formula.
    formula: String,
    /// Names of units that need no mention under "Same value".
    known: Vec<String>,
}

fn level_value(l: &'static Level, value: f64) -> Result<Value, String> {
    let kind = l.dim.kind();
    let unit = l.dim.base();
    let si = in_range(l.reference * from_db(value, kind), &unit.name)?;
    let formula = format!("{} = {} × 10^({} / {}) = {}", l.dim.symbol(), l.reference_text, db(value), kind.factor(), base(si, &unit.name));
    Ok(Value { dim: l.dim, si, source: Some(l), formula, known: vec![l.name.into()] })
}

fn linear_value(l: &Linear, value: f64) -> Value {
    Value { dim: l.dim, si: value * l.factor, source: None, formula: String::new(), known: vec![l.name.clone()] }
}

/// The value in another unit, if the kind of quantity allows it.
fn across(from: Dim, si: f64, to: Dim, impedance: Option<f64>) -> Result<f64, String> {
    let unit = to.base().name;
    match (from, to) {
        (a, b) if a == b => Ok(si),
        (Dim::Power, Dim::Voltage) | (Dim::Voltage, Dim::Power) => {
            let z = impedance.ok_or("Converting between power (W, dBm, dBW) and voltage (V, dBV, dBu) needs the impedance. Add it, such as \"at 50 ohm\" (radio), \"at 75 ohm\" (video, cable TV) or \"at 600 ohm\" (older audio lines), or fill in the impedance field.")?;
            in_range(if from == Dim::Power { si.sqrt() * z.sqrt() } else { si / z * si }, &unit)
        }
        _ => Err(format!("{} cannot be converted to {}.", capital(from.name()), to.name())),
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn convert(v: Value, target: Option<Unit>, impedance: Option<f64>, reading: &str) -> Result<Answer, String> {
    let target = match target {
        Some(t) => t,
        None if v.source.is_some() => Unit::Linear(v.dim.base()),
        None => match v.dim {
            Dim::Power => Unit::Level(&DBM),
            Dim::Voltage => Unit::Level(&DBV),
            Dim::Pressure => Unit::Level(&SPL),
            Dim::Current => return Err("A current has no standard decibel level. For the ratio of two currents write 2 A / 1 A.".into()),
        },
    };
    let to = match &target {
        Unit::Level(l) => l.dim,
        Unit::Linear(l) => l.dim,
        Unit::Db if v.dim == Dim::Pressure => Dim::Pressure,
        Unit::Db => return Err("Plain dB is only a ratio, so a level or value cannot be converted to it. Choose a unit with a reference: dBm or dBW for power, dBV or dBu for voltage, dB SPL for sound pressure. For the ratio of two values write 10 W / 2 W.".into()),
        Unit::Ohm(_) | Unit::Metre(_) => return Err("The unit after \"in\" must be a level or a value, such as W, V, dBm or dBu. Write the impedance as \"at 50 ohm\".".into()),
    };
    let si = across(v.dim, v.si, to, impedance)?;
    let mut steps = Vec::new();
    if !v.formula.is_empty() {
        steps.push(v.formula.clone());
    }
    let z = linear(impedance.unwrap_or(0.0));
    let base_unit = to.base().name;
    if to != v.dim {
        steps.push(if to == Dim::Voltage {
            format!("V = √(P × R) = √({} W × {z} Ω) = {}", linear(v.si), base(si, "V"))
        } else {
            format!("P = V² / R = ({} V)² / {z} Ω = {}", linear(v.si), base(si, "W"))
        });
    }
    let (q, name) = match &target {
        Unit::Linear(l) => {
            in_range(si / l.factor, &l.name)?;
            let q = in_linear(si, l);
            if l.factor != 1.0 || steps.is_empty() {
                steps.push(format!("{} {base_unit} = {} {}", linear(si), linear(si / l.factor), l.name));
            }
            (q, l.name.clone())
        }
        t => {
            let l = if let Unit::Level(l) = t { l } else { &SPL };
            let k = to.kind();
            let value = level_of(si / l.reference, k);
            steps.push(format!("L = {} × log10({} {base_unit} / {}) = {} {}", k.factor(), linear(si), l.reference_text, db(value), l.name));
            (in_db(value, l.name), l.name.to_string())
        }
    };
    let mut known = v.known;
    known.push(name);
    let mut related = Vec::new();
    let others = [Dim::Power, Dim::Voltage].into_iter().filter(|d| *d != v.dim && v.dim != Dim::Pressure && v.dim != Dim::Current);
    for dim in std::iter::once(v.dim).chain(others) {
        let Ok(si) = across(v.dim, v.si, dim, impedance) else { continue };
        if !known.contains(&dim.base().name) {
            related.push(in_linear(si, &dim.base()));
        }
        for l in LEVELS.iter().filter(|l| l.dim == dim && !known.iter().any(|k| k == l.name)) {
            related.push(in_db(level_of(si / l.reference, dim.kind()), l.name));
        }
    }
    let kind = if to == v.dim { to.kind().name() } else { "power and field" };
    Ok(Answer { reading: reading.into(), kind: kind.into(), quantity: q, formula: steps.join("; "), related })
}

fn ratio_to_db(r: f64, shown: &str, kind: Kind, reading: &str) -> Answer {
    let l = level_of(r, kind);
    Answer {
        reading: reading.into(),
        kind: kind.name().into(),
        quantity: in_db(l, "dB"),
        formula: format!("{} × log10({shown}) = {} dB", kind.factor(), db(l)),
        related: vec![],
    }
}

fn ratio_reading(kind: Kind) -> &'static str {
    match kind {
        Kind::Power => "as a power ratio",
        Kind::Field => "as a voltage, current or pressure ratio",
    }
}

fn db_to_ratio(l: f64, kind: Kind) -> Result<Answer, String> {
    let r = in_range(from_db(l, kind), "")?;
    Ok(Answer {
        reading: ratio_reading(kind).into(),
        kind: kind.name().into(),
        quantity: quantity(r, "ratio", format!("ratio {}", linear(r))),
        formula: format!("10^({} / {}) = {}", db(l), kind.factor(), linear(r)),
        related: vec![],
    })
}

/// The total of separate sources, in the unit of the first one.
fn levels(terms: &[Term]) -> Result<Answer, String> {
    let first = &terms[0].unit;
    let own = |t: &Term| match (&t.unit, first) {
        (Unit::Level(a), Unit::Level(b)) if a != b => t.value + level_of(a.reference / b.reference, a.dim.kind()),
        _ => t.value,
    };
    let top = terms.iter().map(own).fold(f64::NEG_INFINITY, f64::max);
    let part = |minus: bool| terms.iter().filter(|t| t.minus == minus).map(|t| t.count * 10f64.powf((own(t) - top) / 10.0)).sum::<f64>();
    let (plus, minus) = (part(false), part(true));
    if plus - minus <= plus * 1e-12 {
        return Err("a level can only be subtracted from a higher one. The part that is subtracted is as large as the rest or larger, so nothing would be left.".into());
    }
    let l = top + level_of(plus - minus, Kind::Power);
    let unit = first.name();
    let piece = |t: &Term| {
        let times = if t.count == 1.0 { String::new() } else { format!("{} × ", linear(t.count)) };
        format!("{times}10^({} / 10)", db(own(t)))
    };
    Ok(Answer {
        reading: "as levels of separate sources".into(),
        kind: "power".into(),
        quantity: in_db(l, unit),
        formula: format!("10 × log10({}) = {} {unit}", joined(terms, piece), db(l)),
        related: vec![],
    })
}

fn sum_db<'a>(terms: impl Iterator<Item = &'a Term>) -> f64 {
    let s: f64 = terms.map(|t| if t.minus { -t.count * t.value } else { t.count * t.value }).sum();
    // 0.1 + 0.2 - 0.3
    if s.abs() < 1e-12 { 0.0 } else { s }
}

fn stage(t: &Term) -> String {
    let value = if t.value < 0.0 { format!("({})", db(t.value)) } else { db(t.value) };
    if t.count == 1.0 { value } else { format!("{} × {value}", linear(t.count)) }
}

/// The total gain of stages in dB, with the ratios that it stands for.
fn gains(terms: &[Term], kind: Option<Kind>, reading: &str) -> Result<Answer, String> {
    let l = sum_db(terms.iter());
    let related = [Kind::Power, Kind::Field]
        .into_iter()
        .filter(|k| kind.is_none_or(|x| x == *k))
        .filter_map(|k| {
            let r = in_range(from_db(l, k), "").ok()?;
            let name = if k == Kind::Power { "power ratio" } else { "voltage ratio" };
            Some(quantity(r, name, format!("{name} {}", linear(r))))
        })
        .collect();
    Ok(Answer {
        reading: reading.into(),
        kind: "gain".into(),
        quantity: in_db(l, "dB"),
        formula: format!("{} = {} dB", joined(terms, stage), db(l)),
        related,
    })
}

/// 30 dBm - 27 dBm = 3 dB
fn difference(terms: &[Term]) -> Option<Answer> {
    let [a, b] = terms else { return None };
    let (Unit::Level(x), Unit::Level(y)) = (&a.unit, &b.unit) else { return None };
    if !b.minus || a.count != 1.0 || b.count != 1.0 {
        return None;
    }
    let kind = x.dim.kind();
    let value = b.value + if x == y { 0.0 } else { level_of(y.reference / x.reference, kind) };
    let l = sum_db([a.clone(), Term { value, ..b.clone() }].iter());
    let r = in_range(from_db(l, kind), "").ok();
    Some(Answer {
        reading: "as the difference (ratio) of the two".into(),
        kind: kind.name().into(),
        quantity: in_db(l, "dB"),
        formula: format!("{} - {} = {} dB", db(a.value), stage(&Term { value, ..b.clone() }), db(l)),
        related: r.map(|r| quantity(r, "ratio", format!("{} ratio {}", if kind == Kind::Power { "power" } else { "voltage or pressure" }, linear(r)))).into_iter().collect(),
    })
}

fn dim(u: &Unit) -> Option<Dim> {
    match u {
        Unit::Level(l) => Some(l.dim),
        Unit::Linear(l) => Some(l.dim),
        _ => None,
    }
}

fn kind_conflict(kind: Option<Kind>, d: Dim) -> Result<(), String> {
    match kind {
        Some(k) if k != d.kind() => Err(format!("{} is a {} quantity ({} × log10), but the kind here is {}. Set kind to auto: the unit already decides it.", capital(d.name()), d.kind().name(), d.kind().factor(), k.name())),
        _ => Ok(()),
    }
}

struct Eval {
    kind: Option<Kind>,
    combine: Option<Combine>,
    sources: bool,
    target: Option<Target>,
    impedance: Option<f64>,
    notes: Vec<String>,
}

impl Eval {
    /// Nothing but dB or a ratio can come out of a ratio.
    fn only_ratio(&self) -> Result<(), String> {
        match &self.target {
            None | Some(Target::Ratio | Target::Unit(Unit::Db)) => Ok(()),
            Some(Target::Unit(u)) => Err(format!("A ratio in plain dB has no reference, so it cannot be converted to {}. Write a level with its reference, such as 30 dBm, 4 dBu or 94 dB SPL, or start from a value: 1 W + 3 dB.", u.name())),
        }
    }

    fn ratio(&mut self, r: f64, shown: &str) -> Result<Vec<Answer>, String> {
        self.only_ratio()?;
        if self.sources {
            self.kind = Some(Kind::Power);
            self.notes.push("Read as a number of equal, unrelated sources: their powers add, so this is the increase compared with one source.".into());
        }
        if self.kind.is_none() {
            self.notes.push("The input does not say whether this is a ratio of powers or of voltages (or currents, pressures), so both are shown.".into());
        }
        if self.kind != Some(Kind::Power) {
            self.notes.push(SAME_IMPEDANCE.into());
        }
        Ok(match self.kind {
            Some(k) => vec![ratio_to_db(r, shown, k, ratio_reading(k))],
            None => [Kind::Power, Kind::Field].map(|k| ratio_to_db(r, shown, k, ratio_reading(k))).into(),
        })
    }

    fn one_db(&mut self, l: f64) -> Result<Vec<Answer>, String> {
        self.only_ratio()?;
        if matches!(self.target, Some(Target::Unit(Unit::Db))) {
            return Err("This value is already in dB. Write \"3 dB in ratio\" for the ratio.".into());
        }
        if self.kind.is_none() {
            self.notes.push("The input does not say whether this is a ratio of powers or of voltages (or currents, pressures), so both are shown.".into());
        }
        if self.kind != Some(Kind::Power) {
            self.notes.push(SAME_IMPEDANCE.into());
        }
        self.notes.push("Plain dB is a ratio without a reference. For a level add it: dBm, dBW, dBV, dBu or dB SPL (sound).".into());
        match self.kind {
            Some(k) => Ok(vec![db_to_ratio(l, k)?]),
            None => [Kind::Power, Kind::Field].into_iter().map(|k| db_to_ratio(l, k)).collect(),
        }
    }

    /// Converts one absolute value to the target, or to the unit people usually want.
    fn absolute(&mut self, v: Value, reading: &str, in_expression: bool) -> Result<Answer, String> {
        let asked = match (&self.target, self.kind) {
            (Some(Target::Ratio), None) => return Err("A level or value with a reference has no single ratio. For the ratio of two write 30 dBm - 27 dBm or 10 W / 2 W.".into()),
            (Some(Target::Ratio), Some(k)) | (None, Some(k)) if k != v.dim.kind() && self.impedance.is_some() => {
                Some(Unit::Linear(if k == Kind::Power { Dim::Power } else { Dim::Voltage }.base()))
            }
            (Some(Target::Ratio), Some(_)) => None,
            (Some(Target::Unit(u)), _) => Some(u.clone()),
            (None, _) => None,
        };
        // 0 dBm at 50 ohm asks for the voltage.
        let asked = asked.or_else(|| match (v.dim, v.source.is_some()) {
            _ if !in_expression => None,
            (Dim::Power, true) => Some(Unit::Linear(Dim::Voltage.base())),
            (Dim::Voltage, true) => Some(Unit::Linear(Dim::Power.base())),
            (Dim::Power, false) => Some(Unit::Level(&DBV)),
            (Dim::Voltage, false) => Some(Unit::Level(&DBM)),
            _ => None,
        });
        if asked.as_ref().and_then(dim).is_none_or(|d| d.kind() != self.kind.unwrap_or(d.kind())) {
            kind_conflict(self.kind, v.dim)?;
        }
        let electric = matches!(v.dim, Dim::Power | Dim::Voltage);
        match self.impedance {
            Some(_) if !electric => self.notes.push("The impedance was not used: it only links power and voltage.".into()),
            Some(z) => self.notes.push(format!("Power and voltage are linked by the stated impedance of {} Ω, taken as purely resistive.", linear(z))),
            None if v.dim == Dim::Power => self.notes.push("For volts, add the impedance, such as \"at 50 ohm\".".into()),
            None if v.dim == Dim::Voltage => self.notes.push("For dBm or watts, add the impedance, such as \"at 600 ohm\".".into()),
            None => {}
        }
        if v.dim == Dim::Voltage || (v.dim == Dim::Power && self.impedance.is_some()) {
            self.notes.push("Voltages are RMS values.".into());
        }
        convert(v, asked, self.impedance, reading)
    }

    fn sum(&mut self, mut terms: Vec<Term>, in_expression: bool) -> Result<Vec<Answer>, String> {
        // 80 dB in Pa can only be a sound pressure level.
        let to_pascal = matches!(&self.target, Some(Target::Unit(u)) if dim(u) == Some(Dim::Pressure));
        if to_pascal && terms.iter().all(|t| t.unit == Unit::Db) {
            self.notes.push("Plain dB was read as dB SPL, relative to 20 µPa in air, because a sound pressure was asked for.".into());
            terms.iter_mut().for_each(|t| t.unit = Unit::Level(&SPL));
        }
        let single = terms.len() == 1 && terms[0].count == 1.0;
        let absolutes = terms.iter().filter(|t| t.unit != Unit::Db).count();
        if single {
            let t = &terms[0];
            return match &t.unit {
                Unit::Level(l) => Ok(vec![self.absolute(level_value(l, t.value)?, "", in_expression)?]),
                Unit::Linear(l) => Ok(vec![self.absolute(linear_value(l, t.value), "", in_expression)?]),
                _ => self.one_db(t.value),
            };
        }
        if absolutes == 0 {
            return self.plain_terms(&terms);
        }
        if absolutes == terms.len() {
            return self.absolute_levels(&terms, in_expression);
        }
        self.level_and_gains(&terms, in_expression)
    }

    /// 80 dB + 85 dB: levels of two sources, or two gains.
    fn plain_terms(&mut self, terms: &[Term]) -> Result<Vec<Answer>, String> {
        let to_ratio = matches!(self.target, Some(Target::Ratio));
        self.only_ratio()?;
        if to_ratio && self.combine != Some(Combine::Levels) {
            let total = gains(terms, self.kind, "")?;
            self.notes.push("Read as gains in a chain, whose decibels simply add, because a ratio was asked for.".into());
            let chain = total.formula;
            let kinds = self.kind.map_or(vec![Kind::Power, Kind::Field], |k| vec![k]);
            return kinds.into_iter().map(|k| db_to_ratio(total.quantity.value, k).map(|a| Answer { formula: format!("{chain}; {}", a.formula), ..a })).collect();
        }
        let mut answers = Vec::new();
        if self.combine != Some(Combine::Gains) && !to_ratio {
            match levels(terms) {
                Ok(a) => {
                    answers.push(a);
                    self.notes.push(INCOHERENT.into());
                    if self.kind == Some(Kind::Field) {
                        self.notes.push("Levels of separate sources combine with 10 × log10 also for voltage and sound pressure, because their squares add.".into());
                    }
                }
                Err(e) if self.combine.is_some() => return Err(capital(&e)),
                Err(e) => self.notes.push(format!("As levels of separate sources there is no answer: {e}")),
            }
        }
        if self.combine != Some(Combine::Levels) {
            let two = terms.len() == 2 && terms[1].minus && terms.iter().all(|t| t.count == 1.0);
            answers.push(gains(terms, self.kind, if two { "as gains in a chain, or as the difference" } else { "as gains in a chain" })?);
            self.notes.push("As gains: for amplifiers, cables and filters one after the other, whose decibels simply add.".into());
        } else if to_ratio {
            return Err("Combined levels have no ratio. Set combine to gains for the total of a chain.".into());
        }
        if answers.len() == 2 {
            self.notes.insert(0, "Plain dB can be levels or gains, so both are shown. Choose one with combine (levels or gains).".into());
        }
        Ok(answers)
    }

    /// 30 dBm + 30 dBm, 90 dB SPL - 85 dB SPL
    fn absolute_levels(&mut self, terms: &[Term], in_expression: bool) -> Result<Vec<Answer>, String> {
        let first = dim(&terms[0].unit);
        if terms.iter().any(|t| matches!(t.unit, Unit::Linear(_))) {
            return Err("Watts, volts and pascals are not added here. Combine levels, such as 30 dBm + 27 dBm, or add a gain in dB: 1 W + 3 dB.".into());
        }
        if terms.iter().any(|t| dim(&t.unit) != first) {
            return Err("These levels are of different kinds (power, voltage or sound pressure) and cannot be combined. Convert them to the same unit first.".into());
        }
        let Some(d) = first else { return Err("These values cannot be combined.".into()) };
        let difference = difference(terms);
        let Unit::Level(l) = &terms[0].unit else { return Err("These values cannot be combined.".into()) };
        if self.combine == Some(Combine::Gains) || matches!(self.target, Some(Target::Ratio | Target::Unit(Unit::Db))) {
            kind_conflict(self.kind, d)?;
            return difference.map(|a| vec![a]).ok_or_else(|| format!("Absolute levels such as {} are not gains and are not added like numbers. Use one level and gains in dB (10 dBm + 20 dB), or set combine to levels.", l.name));
        }
        let mut answers = Vec::new();
        match levels(terms) {
            Ok(mut a) => {
                if d.kind() == Kind::Field {
                    a.formula += " (the squares of the field quantity add, as powers do)";
                }
                // The same total in W, V or Pa, or in the unit asked for.
                let total = a.quantity.value;
                let asked = self.target.is_some() || in_expression;
                let v = level_value(l, total)?;
                let c = self.absolute(v, &a.reading, in_expression)?;
                if asked {
                    answers.push(Answer { formula: format!("{}; {}", a.formula, c.formula), ..c });
                } else {
                    a.related = std::iter::once(c.quantity).chain(c.related).collect();
                    answers.push(a);
                }
                self.notes.push(INCOHERENT.into());
                if self.combine.is_none() && d != Dim::Pressure && terms.iter().any(|t| !t.minus && !std::ptr::eq(t, &terms[0])) {
                    self.notes.push(format!("If one of these numbers is a gain, write it in plain dB: 10 {} + 3 dB = 13 {}.", l.name, l.name));
                }
            }
            Err(e) if self.combine.is_some() || self.target.is_some() || difference.is_none() => return Err(capital(&e)),
            Err(e) => self.notes.push(format!("As levels of separate sources there is no answer: {e}")),
        }
        if self.combine.is_none() && self.target.is_none() {
            if let Some(a) = difference {
                if answers.len() == 1 {
                    self.notes.insert(0, "A difference of levels can mean removing one source or comparing the two, so both are shown. Choose one with combine (levels or gains).".into());
                }
                answers.push(a);
            }
        }
        Ok(answers)
    }

    /// -10 dBm + 20 dB - 3 dB, 2 V + 6 dB
    fn level_and_gains(&mut self, terms: &[Term], in_expression: bool) -> Result<Vec<Answer>, String> {
        let (start, rest): (Vec<&Term>, Vec<&Term>) = terms.iter().partition(|t| t.unit != Unit::Db);
        let &[start] = start.as_slice() else {
            return Err("Use one absolute level and gains in dB, such as -10 dBm + 20 dB - 3 dB. To combine several levels first, calculate them separately.".into());
        };
        if start.minus || start.count != 1.0 {
            return Err("The absolute level must be added once: -10 dBm + 20 dB - 3 dB. Combine equal levels in a separate calculation.".into());
        }
        if self.combine == Some(Combine::Levels) {
            return Err(format!("One value has the unit {} and another is plain dB. To combine levels, write the same unit after every number.", start.unit.name()));
        }
        if let (Some(d), None) = (dim(&start.unit), self.combine) {
            if d == Dim::Pressure && rest.iter().any(|t| !t.minus && t.count * t.value > 20.0) {
                return Err("Is the plain dB value a second sound level or a gain? For two sounds write 80 dB SPL + 85 dB SPL. For a gain set combine to gains.".into());
            }
        }
        let gain = sum_db(rest.iter().copied());
        let n = start.unit.name();
        self.notes.push(format!("Plain dB was read as a gain or loss applied to the {n} value. To combine two sources, write {n} after both."));
        let reading = "after the gains";
        match &start.unit {
            Unit::Level(l) => {
                let total = start.value + gain;
                let total = if total.abs() < 1e-12 { 0.0 } else { total };
                let chain = format!("{} = {} {}", joined(terms, stage), db(total), l.name);
                let asked = self.target.is_some() || in_expression;
                let c = self.absolute(level_value(l, total)?, reading, in_expression)?;
                if asked {
                    return Ok(vec![Answer { formula: format!("{chain}; {}", c.formula), ..c }]);
                }
                Ok(vec![Answer { quantity: in_db(total, l.name), formula: chain, related: std::iter::once(c.quantity).chain(c.related).collect(), ..c }])
            }
            Unit::Linear(l) => {
                let k = l.dim.kind();
                let value = start.value * from_db(gain, k);
                in_range(value * l.factor, &l.dim.base().name)?;
                let chain = format!("{} {n} × 10^({} / {}) = {} {n}", linear(start.value), db(gain), k.factor(), linear(value));
                let asked = self.target.is_some() || in_expression;
                if l.dim == Dim::Current {
                    kind_conflict(self.kind, l.dim)?;
                    if asked {
                        return Err("A current can only be shown in amperes after a gain. Leave out the unit to convert to.".into());
                    }
                    return Ok(vec![Answer { reading: reading.into(), kind: k.name().into(), quantity: in_linear(value * l.factor, l), formula: chain, related: vec![] }]);
                }
                let c = self.absolute(linear_value(l, value), reading, in_expression)?;
                if asked {
                    return Ok(vec![Answer { formula: format!("{chain}; {}", c.formula), ..c }]);
                }
                Ok(vec![Answer { quantity: in_linear(value * l.factor, l), formula: chain, related: std::iter::once(c.quantity).chain(c.related).collect(), ..c }])
            }
            _ => Err("These values cannot be combined.".into()),
        }
    }

    /// 6.02 dB less for twice the distance
    fn distance(&mut self, terms: &[Term], from: f64, to: f64) -> Result<Vec<Answer>, String> {
        let t = match terms {
            [t] if t.count == 1.0 && matches!(&t.unit, Unit::Db) || matches!(&terms[0].unit, Unit::Level(l) if l.dim == Dim::Pressure) && terms.len() == 1 && terms[0].count == 1.0 => t,
            _ => return Err("The distance rule takes one sound level, such as 100 dB SPL at 1 m to 8 m.".into()),
        };
        if self.target.is_some() {
            return Err("With two distances the result is a level at the second distance. Leave out the unit to convert to.".into());
        }
        kind_conflict(self.kind, Dim::Pressure)?;
        let l = t.value - level_of(to / from, Kind::Field);
        let unit = t.unit.name();
        self.notes.push("Free-field rule for a point source: 6.02 dB less for twice the distance. This is an idealisation without reflections, ground or air absorption. In rooms and close to large sources the level falls less.".into());
        if self.impedance.is_some() {
            self.notes.push("The impedance was not used: it only links power and voltage.".into());
        }
        Ok(vec![Answer {
            reading: format!("at {} m", linear(to)),
            kind: "field".into(),
            quantity: in_db(l, unit),
            formula: format!("{} - 20 × log10({} m / {} m) = {} {unit}", db(t.value), linear(to), linear(from), db(l)),
            related: vec![],
        }])
    }
}

pub fn evaluate(q: Query, in_expression: bool) -> Result<Output, String> {
    let mut e = Eval { kind: q.kind, combine: q.combine, sources: q.sources, target: q.target, impedance: q.impedance, notes: q.notes };
    let impedance_unused = |e: &mut Eval| {
        if e.impedance.is_some() {
            e.notes.push("The impedance was not used: it only links power and voltage.".into());
        }
    };
    if q.distance.is_some() && !matches!(q.body, Body::Sum(_)) {
        return Err("The distance rule takes one sound level, such as 100 dB SPL at 1 m to 8 m.".into());
    }
    let (read_as, answers) = match q.body {
        Body::Ratio(r) => {
            let shown = linear(r);
            let a = e.ratio(r, &shown)?;
            impedance_unused(&mut e);
            (format!("ratio {shown}"), a)
        }
        Body::Quotient(a, b) => {
            let (Unit::Linear(x), Unit::Linear(y)) = (&a.unit, &b.unit) else { return Err("These values have no ratio.".into()) };
            if x.dim != y.dim {
                return Err("The two values of a ratio must be of the same kind, such as 10 W / 2 W or 5 V / 1 V.".into());
            }
            kind_conflict(e.kind, x.dim)?;
            e.kind = Some(x.dim.kind());
            let r = in_range(a.value / b.value * (x.factor / y.factor), "")?;
            let shown = format!("{} / {}", show(&a), show(&b));
            let answers = e.ratio(r, &shown)?;
            impedance_unused(&mut e);
            (format!("{shown} = ratio {}", linear(r)), answers)
        }
        Body::Sum(terms) => {
            for (name, big, small) in [("MW", "megawatts", "mW"), ("MV", "megavolts", "mV"), ("MPa", "megapascals", "mPa"), ("MA", "megaamperes", "mA")] {
                if terms.iter().any(|t| t.unit.name() == name) {
                    e.notes.push(format!("{name} means {big}. For the small unit write {small}."));
                }
            }
            let mut shown = joined(&terms, show);
            let plain = terms.iter().all(|t| t.unit == Unit::Db);
            let a = match q.distance {
                Some((from, to)) => {
                    shown += &format!(" at {} m", linear(from));
                    e.distance(&terms, from, to)?
                }
                None => {
                    let a = e.sum(terms, in_expression)?;
                    if plain && a.iter().all(|a| a.quantity.unit == "dB" || a.quantity.unit == "ratio") {
                        impedance_unused(&mut e);
                    }
                    a
                }
            };
            (shown, a)
        }
    };
    let mut notes: Vec<String> = Vec::new();
    for n in e.notes {
        if !notes.contains(&n) {
            notes.push(n);
        }
    }
    let mut out = Output { result: String::new(), read_as, answers, notes };
    out.result = sentence(&out);
    Ok(out)
}
