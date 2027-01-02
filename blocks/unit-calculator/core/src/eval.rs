//! Values with dimensions, and how a tree becomes one.
use crate::lex::lex;
use crate::num::Num;
use crate::parse::{parse, Node};
use crate::units::{Body, Dims, Measures, Scale, Unit, ANGLE, BASE, LENGTH, LIGHT, MASS, NO_DIMS, PREFIXES, TEMP, TIME, UNITS, WHOLE};
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{Signed, ToPrimitive};
use std::collections::HashMap;

/// Units with their exponents in twelfths, in the order in which they were written.
pub type Parts = Vec<(Unit, i32)>;

#[derive(Clone, Debug)]
pub enum Heat {
    None,
    /// °C or °F without a number.
    Bare(Scale),
    /// 20 °C: a point on a scale, not an amount. The number is the one on the scale.
    Reading(Scale, Num),
}

impl Heat {
    pub fn is_none(&self) -> bool {
        matches!(self, Heat::None)
    }
}

#[derive(Clone, Debug)]
pub struct Value {
    /// In the SI base units of `dims`.
    pub num: Num,
    pub dims: Dims,
    pub parts: Parts,
    pub heat: Heat,
}

const MAX_POWER: i32 = 99 * WHOLE;

impl Value {
    pub fn plain(num: Num) -> Value {
        Value { num, dims: NO_DIMS, parts: Vec::new(), heat: Heat::None }
    }

    /// A number without any unit, also without % or rad.
    fn unitless(&self) -> bool {
        self.dims == NO_DIMS && self.parts.is_empty()
    }

    fn times(self, other: Value, divide: bool) -> Result<Value, String> {
        let sign = if divide { -1 } else { 1 };
        let num = if divide { self.num.div(&other.num)? } else { self.num.mul(&other.num)? };
        let mut dims = self.dims;
        dims.iter_mut().zip(other.dims).for_each(|(a, b)| *a += sign * b);
        let mut parts = self.parts;
        for (unit, power) in other.parts {
            match parts.iter_mut().find(|(u, _)| *u == unit) {
                Some((_, p)) => *p += sign * power,
                None => parts.push((unit, sign * power)),
            }
        }
        parts.retain(|(_, p)| *p != 0);
        if dims.iter().any(|d| d.abs() > MAX_POWER) {
            return Err("a unit has a power above 99".into());
        }
        Ok(Value { num, dims, parts, heat: Heat::None })
    }

    fn power(self, n: i64, d: i64) -> Result<Value, String> {
        let scale = |e: i32| -> Option<i32> {
            let top = i64::from(e).checked_mul(n)?;
            (top % d == 0 && (top / d).abs() <= i64::from(MAX_POWER)).then_some((top / d) as i32)
        };
        let mut dims = NO_DIMS;
        for (to, from) in dims.iter_mut().zip(self.dims) {
            *to = scale(from).ok_or("this power or root of a unit has no meaning: units can have powers up to 99, and square and cube roots")?;
        }
        let parts: Option<Parts> = self.parts.iter().map(|(u, p)| Some((*u, scale(*p)?))).collect();
        let parts = parts.unwrap_or_default().into_iter().filter(|(_, p)| *p != 0).collect();
        Ok(Value { num: self.num.power(n, d)?, dims, parts, heat: Heat::None })
    }
}

/// Offset in kelvin on the unit's own scale: K = (value + offset) * size.
fn offset(scale: Scale) -> Num {
    match scale {
        Scale::C => Num::ratio(27315, 100, 0),
        Scale::F => Num::ratio(45967, 100, 0),
    }
}

fn degree(scale: Scale) -> (Num, &'static str) {
    match scale {
        Scale::C => (Num::int(1), "°C"),
        Scale::F => (Num::ratio(5, 9, 0), "°F"),
    }
}

pub fn to_kelvin(scale: Scale, reading: &Num) -> Result<Num, String> {
    let kelvin = reading.add(&offset(scale))?.mul(&degree(scale).0)?;
    if kelvin.is_negative() {
        let lowest = offset(scale).neg().show(None).0;
        return Err(format!("{} {} is below absolute zero ({lowest} {1})", reading.show(None).0, degree(scale).1));
    }
    Ok(kelvin)
}

pub fn from_kelvin(scale: Scale, kelvin: &Num) -> Result<Num, String> {
    if kelvin.is_negative() {
        return Err(format!("{} K is below absolute zero", kelvin.show(None).0));
    }
    kelvin.div(&degree(scale).0)?.sub(&offset(scale))
}

#[derive(Default)]
pub struct Context {
    sizes: HashMap<Unit, (Num, Dims)>,
    pub notes: Vec<String>,
}

impl Context {
    pub fn note(&mut self, note: impl Into<String>) {
        let note = note.into();
        if !self.notes.contains(&note) {
            self.notes.push(note);
        }
    }

    /// The size of a unit in SI base units.
    pub fn size(&mut self, unit: Unit) -> Result<(Num, Dims), String> {
        if let Some(known) = self.sizes.get(&unit) {
            return Ok(known.clone());
        }
        let result = if let Some(p) = unit.prefix {
            let (num, dims) = self.size(Unit { prefix: None, ..unit })?;
            let (_, _, power, base) = PREFIXES[p];
            (num.mul(&Num::int(base).power(power.into(), 1)?)?, dims)
        } else {
            match &UNITS[unit.def].body {
                Body::Base(index, per) => {
                    let mut dims = NO_DIMS;
                    dims[*index] = WHOLE;
                    (Num::ratio(1, *per, 0), dims)
                }
                Body::Is(text) | Body::Scale(_, text) => {
                    let (node, _) = parse(&lex(text, Measures::Us)?.tokens)?;
                    let value = self.eval(&node)?;
                    (value.num, value.dims)
                }
            }
        };
        self.sizes.insert(unit, result.clone());
        Ok(result)
    }

    pub fn eval(&mut self, node: &Node) -> Result<Value, String> {
        match node {
            Node::Num(_, num) => Ok(Value::plain(num.clone())),
            Node::Pi => Ok(Value::plain(Num::pi())),
            Node::Si => Err("“SI” is only used as the target, as in “5 mi in SI”".into()),
            Node::Group(n) => self.eval(n),
            Node::Unit(unit, power) => {
                let (num, dims) = self.size(*unit)?;
                let heat = unit.scale().map_or(Heat::None, Heat::Bare);
                let value = Value { num, dims, parts: vec![(*unit, WHOLE)], heat };
                if *power == 1 { Ok(value) } else { self.difference(value).power(*power, 1) }
            }
            Node::Neg(n) => {
                let mut value = self.eval(n)?;
                if let Heat::Reading(scale, reading) = value.heat {
                    value.heat = Heat::Reading(scale, reading.neg());
                }
                value.num = value.num.neg();
                Ok(value)
            }
            Node::Product(list) => {
                let mut value = self.eval(&list[0])?;
                for n in &list[1..] {
                    let next = self.eval(n)?;
                    value = self.times(value, next, false, node)?;
                }
                Ok(value)
            }
            Node::Chain(list) => {
                let mut value = self.eval(&list[0].1)?;
                for (divide, n) in &list[1..] {
                    let next = self.eval(n)?;
                    value = self.times(value, next, *divide, node)?;
                }
                Ok(value)
            }
            Node::Mixed(list) => self.mixed(list),
            Node::Sum(list) => self.sum(list),
            Node::Power(base, exponent) => {
                let e = self.eval(exponent)?;
                if e.dims != NO_DIMS || !e.heat.is_none() {
                    return Err(format!("the exponent {} has a unit; an exponent must be a plain number", exponent.show()));
                }
                let value = self.eval(base)?;
                if matches!(value.heat, Heat::Reading(..)) {
                    return Err(unclear(&value, &base.show()));
                }
                let value = self.difference(value);
                let simple = e.num.fraction().and_then(|q| Some((q.numer().to_i64()?, q.denom().to_i64()?)));
                match simple {
                    Some((n, d)) if n.abs() < 1 << 53 && d < 1 << 53 => value.power(n, d),
                    _ if value.dims == NO_DIMS => Ok(Value::plain(value.num.power_real(&e.num)?)),
                    _ => Err(format!("the exponent of a unit must be a whole number or a simple fraction, not {}", exponent.show())),
                }
            }
            Node::Func(name, n) => self.function(name, n),
        }
    }

    /// °C and °F next to other units are temperature differences.
    fn difference(&mut self, mut value: Value) -> Value {
        if let Heat::Bare(scale) | Heat::Reading(scale, _) = value.heat {
            let (size, symbol) = degree(scale);
            self.note(format!("{symbol} in a compound unit is a temperature difference: 1 {symbol} is {} K", if size.fraction().is_some_and(BigRational::is_integer) { "1" } else { "5/9" }));
            value.heat = Heat::None;
        }
        value
    }

    fn times(&mut self, a: Value, b: Value, divide: bool, node: &Node) -> Result<Value, String> {
        if a.heat.is_none() && b.heat.is_none() {
            return a.times(b, divide);
        }
        if let (true, false, Heat::Bare(scale)) = (a.unitless(), divide, &b.heat) {
            let (scale, reading) = (*scale, a.num.clone());
            let mut value = a.times(b, false)?;
            value.heat = Heat::Reading(scale, reading);
            return Ok(value);
        }
        // 0.5 °C/W and 10 °C / 5 min are rates; 20 °C * 3 J/K has two readings.
        let rate = divide && !b.unitless();
        if matches!(a.heat, Heat::Reading(..)) && !rate {
            return Err(unclear(&a, &node.show()));
        }
        if matches!(b.heat, Heat::Reading(..)) {
            return Err(unclear(&b, &node.show()));
        }
        let (a, b) = (self.difference(a), self.difference(b));
        a.times(b, divide)
    }

    /// 5 ft 3 in: units of one kind, from large to small.
    fn mixed(&mut self, list: &[Node]) -> Result<Value, String> {
        let mut total = self.eval(&list[0])?;
        let mut size = self.unit_size(&list[0])?;
        for (i, n) in list.iter().enumerate().skip(1) {
            let next = self.eval(n)?;
            let next_size = self.unit_size(n)?;
            let (before, now) = (list[i - 1].show(), n.show());
            if next.dims != total.dims || !next.heat.is_none() || !total.heat.is_none() {
                return Err(format!("an operator such as + or * is missing between {before} and {now}"));
            }
            if !size.sub(&next_size)?.is_negative() && !size.sub(&next_size)?.is_zero() {
                total.num = total.num.add(&next.num)?;
                size = next_size;
            } else {
                return Err(format!("“{before} {now}” is unclear: write “+” to add or “*” to multiply"));
            }
        }
        let parts: Vec<String> = list.iter().map(Node::show).collect();
        self.note(format!("“{}” was read as the sum {}", parts.join(" "), parts.join(" + ")));
        Ok(total)
    }

    fn unit_size(&mut self, node: &Node) -> Result<Num, String> {
        match node {
            Node::Product(list) => Ok(self.eval(&list[list.len() - 1])?.num),
            _ => Err("a number with a unit is expected".into()),
        }
    }

    fn sum(&mut self, list: &[(bool, Node)]) -> Result<Value, String> {
        let mut total: Option<Value> = None;
        for (minus, n) in list {
            let next = self.eval(n)?;
            if n.has_unit() && !n.has_number() {
                return Err(format!("write a number before “{0}”, as in 1 {0}", n.compact()));
            }
            let Some(mut sum) = total else {
                total = Some(next);
                continue;
            };
            if !sum.heat.is_none() || !next.heat.is_none() {
                return Err(self.no_degree_sum(&sum, &next, *minus));
            }
            if sum.dims != next.dims && !same_but_angle(&sum.dims, &next.dims) {
                let (a, b) = (&list[0].1, n);
                return Err(self.cannot_add(a, &sum, b, &next, *minus));
            }
            sum.num = if *minus { sum.num.sub(&next.num)? } else { sum.num.add(&next.num)? };
            total = Some(sum);
        }
        total.ok_or_else(|| "there is nothing to calculate".into())
    }

    fn no_degree_sum(&mut self, a: &Value, b: &Value, minus: bool) -> String {
        let sign = if minus { "-" } else { "+" };
        let advice = match (&a.heat, &b.heat) {
            (Heat::Reading(s, x), Heat::Reading(t, y)) => match (to_kelvin(*s, x), to_kelvin(*t, y)) {
                (Ok(k), Ok(l)) if minus => format!("for their difference write “{} K - {} K”", k.show(None).0, l.show(None).0),
                (Ok(k), Ok(_)) => {
                    let letter = if *t == Scale::C { 'C' } else { 'F' };
                    let target = if *s == Scale::C { 'C' } else { 'F' };
                    format!("if the second one is a difference, write “{} K + {} delta_deg{letter} in deg{target}”", k.show(None).0, y.show(None).0)
                }
                _ => "a temperature is below absolute zero".into(),
            },
            (Heat::Reading(s, x), _) => match to_kelvin(*s, x) {
                Ok(k) => format!("write “{} K” instead of {} {}", k.show(None).0, x.show(None).0, degree(*s).1),
                Err(e) => e,
            },
            (_, Heat::Reading(s, y)) => match to_kelvin(*s, y) {
                Ok(k) => format!("write “{} K” for the temperature, or “{} delta_deg{}” for a difference", k.show(None).0, y.show(None).0, if *s == Scale::C { 'C' } else { 'F' }),
                Err(e) => e,
            },
            _ => "write a number before the unit".into(),
        };
        format!("temperatures in °C or °F cannot be used with “{sign}”, because these scales do not start at zero: {advice}")
    }

    fn cannot_add(&mut self, a: &Node, x: &Value, b: &Node, y: &Value, minus: bool) -> String {
        let (word, link) = if minus { ("subtract", "from") } else { ("add", "to") };
        let mut text = format!("cannot {word} {} ({}) {link} {} ({})", short(b), describe(&y.dims), short(a), describe(&x.dims));
        let percent = |v: &Value| v.dims == NO_DIMS && v.parts.iter().any(|(u, _)| u.is("%"));
        if percent(y) {
            text.push_str(&format!(": to change a value by a percentage, multiply it by (1 {} {})", if minus { '-' } else { '+' }, b.show()));
        } else if x.dims == NO_DIMS || y.dims == NO_DIMS {
            text.push_str(": both sides of + and - need a unit");
        } else if let Some(hint) = hint(&x.dims, &y.dims, &units_of(&[a, b])) {
            text.push_str(&format!(": {hint}"));
        }
        text
    }

    fn function(&mut self, name: &str, node: &Node) -> Result<Value, String> {
        let value = self.eval(node)?;
        if !value.heat.is_none() {
            return Err(unclear(&value, &format!("{name}({})", node.show())));
        }
        match name {
            "sqrt" => return value.power(1, 2),
            "cbrt" => return value.power(1, 3),
            "abs" => return Ok(Value { num: value.num.abs(), ..value }),
            _ => {}
        }
        let mut angle = NO_DIMS;
        angle[ANGLE] = WHOLE;
        let trig = ["sin", "cos", "tan"].contains(&name);
        if trig && value.dims != angle {
            if value.dims != NO_DIMS {
                return Err(format!("{name} needs an angle, but {} is {}", short(node), describe(&value.dims)));
            }
            if !node.any(&|n| matches!(n, Node::Pi)) && !value.num.is_zero() {
                return Err(format!("is {} in degrees or radians? Write {name}({0} deg) or {name}({0} rad)", bracketed(node)));
            }
            self.note(format!("the angle in {name} was read as radians"));
        }
        if !trig && value.dims != NO_DIMS {
            return Err(format!("{name} needs a plain number, but {} is {}", short(node), describe(&value.dims)));
        }
        let num = value.num;
        let unit_circle = |n: &Num| -> Result<(), String> {
            let over = n.abs().sub(&Num::int(1))?;
            if over.is_negative() || over.is_zero() { Ok(()) } else { Err(format!("{name} needs a number from -1 to 1")) }
        };
        let radians = |num: Num| Value { num, dims: angle, parts: radian().map(|u| (u, WHOLE)).into_iter().collect(), heat: Heat::None };
        let positive = || if num.is_zero() || num.is_negative() { Err(format!("{name} needs a number above 0")) } else { Ok(()) };
        Ok(match name {
            "sin" => Value::plain(sine(&num)?),
            "cos" => Value::plain(cosine(&num)?),
            "tan" => {
                let below = cosine(&num)?;
                if below.is_zero() {
                    return Err(format!("tan({}) has no value", node.show()));
                }
                let above = sine(&num)?;
                let turned = num.times_pi().map(|q| q.mod_floor_one());
                match turned {
                    Some(q) if q == quarter(1) => Value::plain(Num::int(1)),
                    Some(q) if q == quarter(3) => Value::plain(Num::int(-1)),
                    _ => Value::plain(above.div(&below)?),
                }
            }
            "asin" => {
                unit_circle(&num)?;
                radians(arcsine(&num)?)
            }
            "acos" => {
                unit_circle(&num)?;
                radians(Num::ratio(1, 2, 1).sub(&arcsine(&num)?)?)
            }
            "atan" => radians(match num.fraction() {
                Some(q) if q.abs() == BigRational::from_integer(1.into()) => Num::ratio(if q.is_negative() { -1 } else { 1 }, 4, 1),
                _ => num.atan()?,
            }),
            "exp" => Value::plain(num.exp()?),
            "ln" => {
                positive()?;
                Value::plain(num.ln()?)
            }
            _ => {
                positive()?;
                Value::plain(num.log10()?)
            }
        })
    }

    /// The unit that a list of parts stands for.
    pub fn size_of(&mut self, parts: &Parts) -> Result<Num, String> {
        let mut total = Num::int(1);
        for (unit, power) in parts {
            let common = power.gcd(&WHOLE).max(1);
            total = total.mul(&self.size(*unit)?.0.power((power / common).into(), (WHOLE / common).into())?)?;
        }
        Ok(total)
    }

    /// Units of the same kind become one unit: mi/h * min is mi, with the first unit of time.
    fn merge(&mut self, parts: &Parts) -> Result<Parts, String> {
        let mut out: Vec<(Unit, i32, Dims)> = Vec::new();
        for (unit, power) in parts {
            let dims = self.size(*unit)?.1;
            if dims == NO_DIMS && parts.len() > 1 && !parts.iter().all(|(u, _)| self.sizes.get(u).is_some_and(|s| s.1 == NO_DIMS)) {
                continue;
            }
            match out.iter_mut().find(|(.., d)| *d == dims) {
                Some((_, p, _)) => *p += power,
                None => out.push((*unit, *power, dims)),
            }
        }
        Ok(out.into_iter().filter(|(_, p, _)| *p != 0).map(|(u, p, _)| (u, p)).collect())
    }

    /// mph becomes mi and h.
    pub fn split(&mut self, parts: &Parts) -> Result<Parts, String> {
        let mut out: Parts = Vec::new();
        for (unit, power) in parts {
            let Body::Is(text) = &UNITS[unit.def].body else {
                out.push((*unit, *power));
                continue;
            };
            if !UNITS[unit.def].parts {
                out.push((*unit, *power));
                continue;
            }
            let (node, _) = parse(&lex(text, Measures::Us)?.tokens)?;
            for (i, (u, p)) in self.eval(&node)?.parts.into_iter().enumerate() {
                let prefix = if i == 0 { unit.prefix } else { u.prefix };
                out.push((Unit { prefix, ..u }, p * power / WHOLE));
            }
        }
        Ok(out)
    }

    /// A unit for a result without a target: a single one that was used, a named SI unit such as
    /// J or an SI base unit such as A, up to four units that were used, or base units.
    pub fn natural(&mut self, value: &Value) -> Result<(String, Num, Dims), String> {
        let mut dims = value.dims;
        let mut parts = value.parts.clone();
        if dims[ANGLE] != 0 && dims[LIGHT] == 0 && (dims[LENGTH] != 0 || dims[MASS] != 0) {
            self.note("the radian counts as 1, so it is not shown in the unit of the result");
            dims[ANGLE] = 0;
            let mut kept = Vec::new();
            for (unit, power) in self.split(&parts)? {
                if self.size(unit)?.1[ANGLE] == 0 {
                    kept.push((unit, power));
                }
            }
            parts = kept;
        }
        let first = self.merge(&parts)?;
        let split = self.split(&parts)?;
        let second = self.merge(&split)?;
        if dims == NO_DIMS {
            let ratio = if first.len() == 1 && first[0].1 == WHOLE && self.size(first[0].0)?.1 == NO_DIMS { first } else { Vec::new() };
            return Ok((name_parts(&ratio), self.size_of(&ratio)?, dims));
        }
        let single = [&first, &second].into_iter().find(|p| p.len() == 1).cloned();
        let chosen = match single {
            Some(parts) => Some(parts),
            None if named(self, &dims)?.is_some() || is_base(&dims) => None,
            None => [first, second].into_iter().filter(|p| (2..=4).contains(&p.len())).min_by_key(Vec::len),
        };
        // A difference of 5 °C would look like a temperature.
        if let Some([(unit, WHOLE)]) = chosen.as_deref() {
            match unit.scale() {
                Some(Scale::C) => return Ok(("K".into(), Num::int(1), dims)),
                Some(Scale::F) => return Ok(("delta_degF".into(), degree(Scale::F).0, dims)),
                None => {}
            }
        }
        // Merging can lose the match when units were left out; then the SI unit is right.
        if let Some(parts) = chosen {
            if self.dims_of(&parts)? == dims {
                let size = self.size_of(&parts)?;
                return Ok((name_parts(&parts), size, dims));
            }
        }
        Ok((self.si_unit(&dims, None)?, Num::int(1), dims))
    }

    fn dims_of(&mut self, parts: &Parts) -> Result<Dims, String> {
        let mut dims = NO_DIMS;
        for (unit, power) in parts {
            let own = self.size(*unit)?.1;
            dims.iter_mut().zip(own).for_each(|(a, b)| *a += b * power / WHOLE);
        }
        Ok(dims)
    }

    /// The coherent SI unit: N, Pa, J ... or a product of base units. `not` is left out.
    pub fn si_unit(&mut self, dims: &Dims, not: Option<&str>) -> Result<String, String> {
        Ok(match named(self, dims)? {
            Some(symbol) if Some(symbol) != not => symbol.into(),
            _ => base_unit(dims),
        })
    }

    /// What a unit is, for the list of units in the result.
    pub fn explain(&mut self, unit: Unit) -> Result<String, String> {
        match UNITS[unit.def].body {
            Body::Scale(Scale::C, _) => return Ok("K = °C + 273.15".into()),
            Body::Scale(Scale::F, _) => return Ok("K = (°F + 459.67) * 5/9".into()),
            _ => {}
        }
        let (num, dims) = self.size(unit)?;
        let symbol = unit.symbol();
        let si = self.si_unit(&dims, Some(&symbol))?;
        if si == symbol {
            return Ok("base unit".into());
        }
        let (text, exact) = num.show(None);
        Ok(format!("{}{text} {si}", if exact { "" } else { "≈ " }).trim_end().to_string())
    }
}

trait ModOne {
    fn mod_floor_one(&self) -> BigRational;
}

impl ModOne for BigRational {
    fn mod_floor_one(&self) -> BigRational {
        self - self.floor()
    }
}

fn quarter(n: i64) -> BigRational {
    BigRational::new(n.into(), 4.into())
}

fn radian() -> Option<Unit> {
    UNITS.iter().position(|d| d.symbols[0] == "rad").map(|def| Unit { def, prefix: None })
}

/// Exact at the multiples of 30 and 90 degrees where the sine is a fraction.
fn sine(num: &Num) -> Result<Num, String> {
    if num.is_zero() {
        return Ok(Num::int(0));
    }
    if let Some(q) = num.times_pi() {
        let two = BigRational::from_integer(2.into());
        let half_turns = (q / &two).mod_floor_one() * &two;
        let twelfths = &half_turns * BigRational::from_integer(6.into());
        if twelfths.is_integer() {
            match twelfths.to_integer().to_i64() {
                Some(0 | 6) => return Ok(Num::int(0)),
                Some(1 | 5) => return Ok(Num::ratio(1, 2, 0)),
                Some(3) => return Ok(Num::int(1)),
                Some(7 | 11) => return Ok(Num::ratio(-1, 2, 0)),
                Some(9) => return Ok(Num::int(-1)),
                _ => {}
            }
        }
        // Close to 0 and to a half turn the sine is taken of the small rest.
        let one = BigRational::from_integer(1.into());
        let near = if half_turns > quarter(6) { half_turns - two } else if half_turns > quarter(2) { one - half_turns } else { half_turns };
        return Num::exact_pi(near).sin();
    }
    if num.to_f64().is_none_or(|v| v.abs() > 1e6) {
        return Err("the angle is too large: use an angle below 1000000 rad".into());
    }
    num.sin()
}

fn cosine(num: &Num) -> Result<Num, String> {
    if num.times_pi().is_some() || num.is_zero() {
        return sine(&num.add(&Num::ratio(1, 2, 1))?);
    }
    if num.to_f64().is_none_or(|v| v.abs() > 1e6) {
        return Err("the angle is too large: use an angle below 1000000 rad".into());
    }
    num.cos()
}

fn arcsine(num: &Num) -> Result<Num, String> {
    if let Some(q) = num.fraction() {
        let sign = if q.is_negative() { -1 } else { 1 };
        if num.is_zero() {
            return Ok(Num::int(0));
        }
        if q.abs() == quarter(4) {
            return Ok(Num::ratio(sign, 2, 1));
        }
        if q.abs() == quarter(2) {
            return Ok(Num::ratio(sign, 6, 1));
        }
    }
    num.asin()
}

fn bracketed(node: &Node) -> String {
    let text = node.show();
    if text.contains(' ') { format!("({text})") } else { text }
}

fn short(node: &Node) -> String {
    let text = node.show();
    if text.chars().count() > 60 { "the expression".into() } else { text }
}

fn unclear(value: &Value, whole: &str) -> String {
    let (Heat::Reading(scale, reading), whole) = (&value.heat, if whole.chars().count() > 80 { "the expression" } else { whole }) else {
        return format!("a number is missing before the temperature unit in {whole}");
    };
    let (_, symbol) = degree(*scale);
    let number = reading.show(None).0;
    match to_kelvin(*scale, reading) {
        Ok(k) => format!(
            "{number} {symbol} in “{whole}” could be a temperature or a difference: write “{} K” for the temperature, or “{number} delta_deg{}” for a difference",
            k.show(None).0,
            if *scale == Scale::C { 'C' } else { 'F' }
        ),
        Err(e) => e,
    }
}

/// Whether two dimensions differ only by the radian, in a quantity where it counts as 1.
fn same_but_angle(a: &Dims, b: &Dims) -> bool {
    a[..ANGLE] == b[..ANGLE] && a[LIGHT] == 0 && (a[LENGTH] != 0 || a[MASS] != 0)
}

pub fn units_of(nodes: &[&Node]) -> Vec<Unit> {
    let list = std::cell::RefCell::new(Vec::new());
    for node in nodes {
        node.any(&|n| {
            if let Node::Unit(unit, _) = n {
                let mut list = list.borrow_mut();
                if !list.contains(unit) {
                    list.push(*unit);
                }
            }
            false
        });
    }
    list.into_inner()
}

fn exponent(e: i32) -> String {
    let common = e.gcd(&WHOLE);
    match (e / common, WHOLE / common) {
        (1, 1) => String::new(),
        (n, 1) => format!("^{n}"),
        (n, d) => format!("^({n}/{d})"),
    }
}

/// kg·m/s^2, kg/(m·s^2), s^-1
fn join(parts: &[(String, i32)]) -> String {
    let side = |sign: i32| -> Vec<String> { parts.iter().filter(|(_, p)| p * sign > 0).map(|(s, p)| format!("{s}{}", exponent(p.abs()))).collect() };
    let (above, below) = (side(1), side(-1));
    if above.is_empty() {
        // 5 s^-1 is clearer than 5 1/s.
        let powers: Vec<String> = parts.iter().map(|(s, p)| format!("{s}{}", exponent(*p))).collect();
        return powers.join("·");
    }
    let top = above.join("·");
    match below.len() {
        0 => top,
        1 => format!("{top}/{}", below[0]),
        _ => format!("{top}/({})", below.join("·")),
    }
}

fn name_parts(parts: &Parts) -> String {
    join(&parts.iter().map(|(u, p)| (u.symbol(), *p)).collect::<Vec<_>>())
}

pub fn base_unit(dims: &Dims) -> String {
    // The usual order is kg, m, A, s.
    let order = [1, 0, 3, 2, 4, 5, 6, 7, 8];
    join(&order.iter().filter(|i| dims[**i] != 0).map(|i| (BASE[*i].to_string(), dims[*i])).collect::<Vec<_>>())
}

/// Without Hz, Bq, Gy and Sv, because their dimensions have two names, and without kat, because
/// mol/s is more usual.
const NAMED: [&str; 14] = ["N", "Pa", "J", "W", "C", "V", "F", "Ω", "S", "Wb", "T", "H", "lm", "lx"];

/// One base unit, such as A, to the power 1.
fn is_base(dims: &Dims) -> bool {
    dims.iter().all(|d| [0, WHOLE].contains(d)) && dims.iter().sum::<i32>() == WHOLE
}

fn named(context: &mut Context, dims: &Dims) -> Result<Option<&'static str>, String> {
    for symbol in NAMED {
        let def = UNITS.iter().position(|d| d.symbols[0] == symbol).unwrap_or(0);
        if context.size(Unit { def, prefix: None })?.1 == *dims {
            return Ok(Some(symbol));
        }
    }
    Ok(None)
}

const fn d(m: i32, kg: i32, s: i32, a: i32, k: i32) -> Dims {
    [m * WHOLE, kg * WHOLE, s * WHOLE, a * WHOLE, k * WHOLE, 0, 0, 0, 0]
}

const fn with(mut dims: Dims, index: usize, power: i32) -> Dims {
    dims[index] = power * WHOLE;
    dims
}

const QUANTITIES: &[(&str, Dims)] = &[
    ("a plain number", NO_DIMS),
    ("length", d(1, 0, 0, 0, 0)),
    ("mass", d(0, 1, 0, 0, 0)),
    ("time", d(0, 0, 1, 0, 0)),
    ("electric current", d(0, 0, 0, 1, 0)),
    ("temperature", d(0, 0, 0, 0, 1)),
    ("amount of substance", with(NO_DIMS, 5, 1)),
    ("luminous intensity", with(NO_DIMS, 6, 1)),
    ("data", with(NO_DIMS, 7, 1)),
    ("angle", with(NO_DIMS, 8, 1)),
    ("solid angle", with(NO_DIMS, 8, 2)),
    ("area", d(2, 0, 0, 0, 0)),
    ("volume", d(3, 0, 0, 0, 0)),
    ("speed", d(1, 0, -1, 0, 0)),
    ("acceleration", d(1, 0, -2, 0, 0)),
    ("frequency", d(0, 0, -1, 0, 0)),
    ("angular speed", with(d(0, 0, -1, 0, 0), 8, 1)),
    ("volume flow", d(3, 0, -1, 0, 0)),
    ("mass flow", d(0, 1, -1, 0, 0)),
    ("density", d(-3, 1, 0, 0, 0)),
    ("momentum", d(1, 1, -1, 0, 0)),
    ("force", d(1, 1, -2, 0, 0)),
    ("energy or torque", d(2, 1, -2, 0, 0)),
    ("power", d(2, 1, -3, 0, 0)),
    ("pressure", d(-1, 1, -2, 0, 0)),
    ("dynamic viscosity", d(-1, 1, -1, 0, 0)),
    ("kinematic viscosity", d(2, 0, -1, 0, 0)),
    ("energy per mass", d(2, 0, -2, 0, 0)),
    ("electric charge", d(0, 0, 1, 1, 0)),
    ("voltage", d(2, 1, -3, -1, 0)),
    ("electric resistance", d(2, 1, -3, -2, 0)),
    ("electric conductance", d(-2, -1, 3, 2, 0)),
    ("capacitance", d(-2, -1, 4, 2, 0)),
    ("inductance", d(2, 1, -2, -2, 0)),
    ("magnetic flux", d(2, 1, -2, -1, 0)),
    ("magnetic flux density", d(0, 1, -2, -1, 0)),
    ("specific heat capacity", d(2, 0, -2, 0, -1)),
    ("heat capacity", d(2, 1, -2, 0, -1)),
    ("thermal conductivity", d(1, 1, -3, 0, -1)),
    ("distance per volume", d(-2, 0, 0, 0, 0)),
    ("concentration", with(d(-3, 0, 0, 0, 0), 5, 1)),
    ("molar mass", with(d(0, 1, 0, 0, 0), 5, -1)),
    ("catalytic activity", with(d(0, 0, -1, 0, 0), 5, 1)),
    ("data rate", with(d(0, 0, -1, 0, 0), 7, 1)),
    ("luminous flux", with(with(NO_DIMS, 6, 1), 8, 2)),
    ("illuminance", with(with(d(-2, 0, 0, 0, 0), 6, 1), 8, 2)),
];

pub fn quantity(dims: &Dims) -> Option<&'static str> {
    QUANTITIES.iter().find(|(_, d)| d == dims).map(|(name, _)| *name)
}

/// "length, m"
pub fn describe(dims: &Dims) -> String {
    match quantity(dims) {
        Some(name) if *dims == NO_DIMS => name.into(),
        Some(name) => format!("{name}, {}", base_unit(dims)),
        None => base_unit(dims),
    }
}

/// Symbols that are often typed for something else, with the dimension that shows it.
const MIXED_UP: &[(&str, Dims, &str)] = &[
    ("C", d(0, 0, 0, 0, 1), "C is the coulomb; for degrees Celsius write degC"),
    ("F", d(0, 0, 0, 0, 1), "F is the farad; for degrees Fahrenheit write degF"),
    ("m", d(0, 0, 1, 0, 0), "m is the metre; for minutes write min"),
    ("min", d(1, 0, 0, 0, 0), "min is the minute; for miles write mi"),
    ("S", d(0, 0, 1, 0, 0), "S is the siemens; for seconds write s"),
    ("H", d(0, 0, 1, 0, 0), "H is the henry; for hours write h"),
    ("T", d(0, 1, 0, 0, 0), "T is the tesla; for tonnes write t"),
    ("deg", d(0, 0, 0, 0, 1), "deg is an angle; for temperatures write degC or degF"),
    ("K", d(0, 1, 0, 0, 0), "K is the kelvin; for kilograms write kg"),
    ("oz", d(3, 0, 0, 0, 0), "oz is a mass; for the volume write fl oz"),
    ("US fl oz", d(0, 1, 0, 0, 0), "fl oz is a volume; for the mass write oz"),
    ("mil", d(3, 0, 0, 0, 0), "mil is 0.001 inch; for millilitres write mL"),
    ("US pt", d(1, 0, 0, 0, 0), "pt is the pint; for the typographic point write point"),
    ("g", d(1, 0, -2, 0, 0), "g is the gram; for standard gravity write gn"),
    ("nm", d(2, 1, -2, 0, 0), "nm is the nanometre; for newton metre write N*m"),
    ("nmi", d(2, 1, -2, 0, 0), "NM is the nautical mile; for newton metre write N*m"),
    ("kn", d(1, 1, -2, 0, 0), "kn is the knot; for kilonewton write kN"),
    ("rad", d(2, 0, -2, 0, 0), "rad is the radian; for the absorbed dose write 0.01 Gy"),
    ("G", d(1, 0, -2, 0, 0), "G is the gauss; for standard gravity write gn"),
    ("bit", d(2, 0, 0, 0, 0), "b is the bit; for the unit of cross sections write barn"),
    ("am", d(0, 0, 1, 0, 0), "am is the attometre; times of day are not supported"),
    ("pm", d(0, 0, 1, 0, 0), "pm is the picometre; times of day are not supported"),
    ("c", d(0, 0, 0, 0, 1), "c is the speed of light; for degrees Celsius write degC"),
];

pub fn hint(a: &Dims, b: &Dims, units: &[Unit]) -> Option<String> {
    let gravity = d(1, 0, -2, 0, 0);
    let apart = |x: &Dims, y: &Dims| (0..9).all(|i| x[i] - y[i] == gravity[i]);
    if apart(a, b) || apart(b, a) {
        for (symbol, force) in [("lb", "lbf"), ("oz", "ozf"), ("kg", "kgf"), ("g", "gf")] {
            if units.iter().any(|u| u.symbol() == symbol) {
                return Some(format!("{symbol} is a mass; for the force write {force}"));
            }
        }
    }
    let used = |symbol: &str| units.iter().any(|u| u.symbol() == symbol);
    let celsius = (used("C") || used("F")) && (used("C") && used("F") || used("deg"));
    if celsius {
        return Some("C is the coulomb and F the farad; for temperatures write degC and degF".into());
    }
    let mixed = MIXED_UP.iter().find(|(symbol, dims, _)| (dims == a || dims == b) && units.iter().any(|u| u.symbol() == *symbol));
    if let Some((_, _, text)) = mixed {
        return Some(text.to_string());
    }
    (*a != NO_DIMS && (0..9).all(|i| a[i] == -b[i])).then(|| "one is the reciprocal of the other; write 1/(...) around the expression to convert it".into())
}

/// Whether a dimension is only a power of time.
pub fn only_time(dims: &Dims) -> bool {
    dims.iter().enumerate().all(|(i, e)| i == TIME || *e == 0)
}

pub fn is_temperature(dims: &Dims) -> bool {
    *dims == d(0, 0, 0, 0, 1) && dims[TEMP] == WHOLE
}
