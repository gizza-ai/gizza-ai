//! The operations. Everything is calculated exactly; only the angle and the shown decimals are rounded.
use crate::num::{exact, root, rounded, to_f64, Rat, Style, Val};
use crate::parse::Num;
use crate::{Item, Named, Value};
use num_bigint::BigInt;
use num_traits::{One, Signed, Zero};

fn dot(a: &[Rat], b: &[Rat]) -> Rat {
    a.iter().zip(b).fold(Rat::zero(), |sum, (x, y)| sum + x * y)
}

fn cross(a: &[Rat], b: &[Rat]) -> Vec<Rat> {
    let at = |i: usize, j: usize| &a[i] * &b[j] - &a[j] * &b[i];
    vec![at(1, 2), at(2, 0), at(0, 1)]
}

fn length(v: &[Rat]) -> Val {
    root(&Rat::one(), dot(v, v))
}

fn ratio(n: i64, d: i64) -> Rat {
    Rat::new(BigInt::from(n), BigInt::from(d))
}

/// A factor in a product: negative numbers, fractions and `3√6` get brackets.
fn factor(text: &str) -> String {
    if text.starts_with('-') || text.contains(['/', '≈']) || (text.contains('√') && !text.starts_with('√')) { format!("({text})") } else { text.to_string() }
}

/// `4 + 10 - 18`
fn sum(terms: &[String]) -> String {
    let mut out = String::new();
    for t in terms {
        match t.strip_prefix('-') {
            _ if out.is_empty() => out += t,
            Some(positive) => out += &format!(" - {positive}"),
            None => out += &format!(" + {t}"),
        }
    }
    out
}

struct Calc {
    style: Style,
    items: Vec<Item>,
}

pub(crate) fn calculate(operation: &str, vectors: &[Named], scalar: Option<&Num>, style: Style, notes: &mut Vec<String>) -> Vec<Item> {
    let mut c = Calc { style, items: Vec::new() };
    let a = &vectors[0];
    let all = operation == "all";
    if all || operation == "magnitude" {
        vectors.iter().for_each(|v| c.magnitude(v));
    }
    if all || operation == "unit" {
        vectors.iter().for_each(|v| c.unit(v));
    }
    if let Some(k) = scalar {
        c.scale(k, a);
    }
    let Some(b) = vectors.get(1).filter(|_| !matches!(operation, "magnitude" | "unit")) else { return c.items };
    if all || operation == "add" {
        c.combine(a, b, '+');
    }
    if all || operation == "subtract" {
        c.combine(a, b, '-');
    }
    if all || operation == "distance" {
        c.distance(a, b);
    }
    if all || operation == "dot" {
        c.dot(a, b);
    }
    if operation == "cross" || (all && a.parts.len() <= 3) {
        c.cross(a, b, all);
    } else if all {
        notes.push("The cross product is left out: it needs vectors of 3 numbers (or 2).".into());
    }
    if all || operation == "angle" {
        c.angle(a, b, notes);
    }
    if all || operation == "projection" {
        c.projection(a, b);
        notes.push("These are projections of a on b. For b on a, swap the two vectors.".into());
    }
    if let Some(v) = vectors.get(2) {
        if a.parts.len() == 3 {
            c.triple(a, b, v);
        } else {
            notes.push("The scalar triple product is left out: it needs vectors of 3 numbers.".into());
        }
    }
    c.items
}

impl Calc {
    fn push(&mut self, name: &str, label: &str, val: &Val, steps: Vec<String>) {
        let text = format!("{label} {}", val.tail(self.style));
        self.items.push(Item { name: name.into(), text, value: Value::Number(val.to_f64()), exact: val.exact(self.style), steps });
    }

    fn push_list(&mut self, name: &str, label: &str, vals: &[Val], steps: Vec<String>) {
        let (text, exact) = self.list(vals);
        let value = Value::List(vals.iter().map(Val::to_f64).collect());
        self.items.push(Item { name: name.into(), text: format!("{label} {text}"), value, exact, steps });
    }

    fn undefined(&mut self, name: &str, label: &str, zero: &Named) {
        let why = format!("{label}: not defined, because {} is the zero vector, which has no direction.", zero.name);
        self.items.push(Item { name: name.into(), text: why.clone(), value: Value::None, exact: None, steps: vec![why] });
    }

    /// `= (1/2, 3) = (0.5, 3)` and the exact form alone.
    fn list(&self, vals: &[Val]) -> (String, Option<String>) {
        let join = |parts: Vec<String>| format!("({})", parts.join(", "));
        let decimals: Vec<(String, bool)> = vals.iter().map(Val::decimal).collect();
        let sign = if decimals.iter().all(|d| d.1) { '=' } else { '≈' };
        let decimal = join(decimals.into_iter().map(|d| d.0).collect());
        match vals.iter().map(|v| v.exact(self.style)).collect::<Option<Vec<_>>>().map(join) {
            None => (format!("{sign} {decimal}"), None),
            Some(e) if e == decimal => (format!("= {e}"), Some(e)),
            Some(e) => (format!("= {e} {sign} {decimal}"), Some(e)),
        }
    }

    fn rats(&self, vals: &[Rat]) -> (String, Option<String>) {
        self.list(&vals.iter().cloned().map(Val::Rat).collect::<Vec<_>>())
    }

    /// Texts of all values, or None if one of them has no short exact form.
    fn texts(&self, vals: &[Rat]) -> Option<Vec<String>> {
        vals.iter().map(|q| exact(q, self.style)).collect()
    }

    /// A value inside a step: exact if that is short, else rounded, as `≈0.3333333333`.
    fn short(&self, val: &Val) -> String {
        val.exact(self.style).unwrap_or_else(|| format!("≈{}", val.decimal().0))
    }

    /// `|a| = √(1² + 2² + 3²) = √(1 + 4 + 9) = √14`
    fn length_step(&self, label: &str, parts: &[String], values: &[Rat]) -> String {
        let squares: Vec<Rat> = values.iter().map(|v| v * v).collect();
        let total: Rat = squares.iter().sum();
        let powers: Vec<String> = parts.iter().map(|p| format!("{}²", factor(p))).collect();
        let mut line = format!("{label} = √({})", powers.join(" + "));
        if let (Some(s), Some(t)) = (self.texts(&squares), exact(&total, self.style)) {
            line += &format!(" = √({}) = √{}", s.join(" + "), if t.contains('/') { format!("({t})") } else { t });
        }
        line
    }

    fn vector_length_step(&self, v: &Named) -> String {
        let parts: Vec<String> = v.parts.iter().map(|p| p.text.clone()).collect();
        self.length_step(&format!("|{}|", v.name), &parts, &v.values())
    }

    fn dot_step(&self, a: &Named, b: &Named) -> String {
        let (x, y) = (a.values(), b.values());
        let pairs: Vec<String> = a.parts.iter().zip(&b.parts).map(|(p, q)| format!("{}×{}", factor(&p.text), factor(&q.text))).collect();
        let products: Vec<Rat> = x.iter().zip(&y).map(|(p, q)| p * q).collect();
        let middle = self.texts(&products).map_or(String::new(), |t| format!(" = {}", sum(&t)));
        format!("{} · {} = {}{middle} {}", a.name, b.name, pairs.join(" + "), Val::Rat(dot(&x, &y)).tail(self.style))
    }

    fn magnitude(&mut self, v: &Named) {
        let steps = vec![self.vector_length_step(v)];
        self.push(&format!("magnitude_{}", v.name), &format!("|{}|", v.name), &length(&v.values()), steps);
    }

    fn unit(&mut self, v: &Named) {
        let (name, label) = (format!("unit_{}", v.name), format!("Unit vector of {}", v.name));
        let values = v.values();
        let square = dot(&values, &values);
        if square.is_zero() {
            return self.undefined(&name, &label, v);
        }
        let parts: Vec<Val> = values.iter().map(|x| root(x, x * x / &square)).collect();
        let size = self.short(&length(&values));
        let steps = vec![self.vector_length_step(v), format!("{} ÷ |{}| = {} ÷ {}", v.name, v.name, v.text(), factor(&size))];
        self.push_list(&name, &label, &parts, steps);
    }

    fn scale(&mut self, k: &Num, a: &Named) {
        let parts: Vec<Val> = a.parts.iter().map(|p| Val::Rat(&p.value * &k.value)).collect();
        let products: Vec<String> = a.parts.iter().map(|p| format!("{}×{}", factor(&k.text), factor(&p.text))).collect();
        let steps = vec![format!("{} × {} = ({})", factor(&k.text), a.name, products.join(", "))];
        self.push_list("scaled", &format!("{} × a", factor(&k.text)), &parts, steps);
    }

    fn difference(&self, a: &Named, b: &Named, sign: char) -> (Vec<Rat>, String) {
        let op = |(p, q): (&Num, &Num)| if sign == '+' { &p.value + &q.value } else { &p.value - &q.value };
        let bracket = |t: &str| if t.starts_with('-') { format!("({t})") } else { t.to_string() };
        let pairs: Vec<String> = a.parts.iter().zip(&b.parts).map(|(p, q)| format!("{} {sign} {}", p.text, bracket(&q.text))).collect();
        (a.parts.iter().zip(&b.parts).map(op).collect(), format!("{} {sign} {} = ({})", a.name, b.name, pairs.join(", ")))
    }

    fn combine(&mut self, a: &Named, b: &Named, sign: char) {
        let (parts, step) = self.difference(a, b, sign);
        let parts: Vec<Val> = parts.into_iter().map(Val::Rat).collect();
        self.push_list(if sign == '+' { "sum" } else { "difference" }, &format!("a {sign} b"), &parts, vec![step]);
    }

    fn distance(&mut self, a: &Named, b: &Named) {
        let (parts, step) = self.difference(a, b, '-');
        let texts: Vec<String> = parts.iter().map(|q| self.short(&Val::Rat(q.clone()))).collect();
        let steps = vec![format!("{step} {}", self.rats(&parts).0), self.length_step("|a - b|", &texts, &parts)];
        self.push("distance", "Distance |a - b|", &length(&parts), steps);
    }

    fn dot(&mut self, a: &Named, b: &Named) {
        let steps = vec![self.dot_step(a, b)];
        self.push("dot_product", "a · b", &Val::Rat(dot(&a.values(), &b.values())), steps);
    }

    /// `2×6 - 3×5 = 12 - 15 = -3`
    fn minor(&self, a: &Named, b: &Named, i: usize, j: usize) -> String {
        let pair = |i: usize, j: usize| format!("{}×{}", factor(&a.parts[i].text), factor(&b.parts[j].text));
        let (first, second) = (&a.parts[i].value * &b.parts[j].value, &a.parts[j].value * &b.parts[i].value);
        let middle = self.texts(&[first.clone(), second.clone()]).map_or(String::new(), |t| {
            format!(" = {} - {}", t[0], if t[1].starts_with('-') { format!("({})", t[1]) } else { t[1].clone() })
        });
        format!("{} - {}{middle} {}", pair(i, j), pair(j, i), Val::Rat(first - second).tail(self.style))
    }

    fn cross_steps(&self, a: &Named, b: &Named) -> Vec<String> {
        [("x", 1, 2), ("y", 2, 0), ("z", 0, 1)].map(|(axis, i, j)| format!("{axis}: {}", self.minor(a, b, i, j))).to_vec()
    }

    fn cross(&mut self, a: &Named, b: &Named, brief: bool) {
        let (x, y) = (a.values(), b.values());
        let (parts, mut steps);
        if x.len() == 2 {
            let z = &x[0] * &y[1] - &x[1] * &y[0];
            steps = vec![format!("z: {}", self.minor(a, b, 0, 1))];
            let val = Val::Rat(z.clone());
            self.push("cross_product_z", "a × b (2D: only the z-component)", &val, Vec::new());
            steps.push(format!("As a 3D vector: a × b {}", self.rats(&[Rat::zero(), Rat::zero(), z.clone()]).0));
            parts = vec![z];
        } else {
            parts = cross(&x, &y);
            steps = self.cross_steps(a, b);
            let vals: Vec<Val> = parts.iter().cloned().map(Val::Rat).collect();
            self.push_list("cross_product", "a × b", &vals, Vec::new());
        }
        let turned: Vec<Rat> = parts.iter().map(|q| -q).collect();
        let turned = if turned.len() == 1 { Val::Rat(turned[0].clone()).tail(self.style) } else { self.rats(&turned).0 };
        steps.push(format!("The order matters: b × a {turned}"));
        if let Some(item) = self.items.last_mut() {
            item.steps = steps;
        }
        let size = length(&parts);
        let texts: Vec<String> = parts.iter().map(|q| self.short(&Val::Rat(q.clone()))).collect();
        let steps = vec![self.length_step("|a × b|", &texts, &parts)];
        self.push("cross_magnitude", "|a × b|, the area of the parallelogram", &size, steps);
        if !brief {
            let half = root(&Rat::one(), dot(&parts, &parts) * ratio(1, 4));
            self.push("triangle_area", "Area of the triangle, half of that", &half, Vec::new());
        }
    }

    fn angle(&mut self, a: &Named, b: &Named, notes: &mut Vec<String>) {
        let label = "Angle between a and b";
        let (x, y) = (a.values(), b.values());
        let (d, aa, bb) = (dot(&x, &y), dot(&x, &x), dot(&y, &y));
        if let Some(zero) = [(a, &aa), (b, &bb)].iter().find(|(_, s)| s.is_zero()).map(|(v, _)| *v) {
            return self.undefined("angle_degrees", label, zero);
        }
        let product = &aa * &bb;
        let square = &d * &d / &product;
        // |a|²|b|² - (a·b)² is exact, so nearly parallel vectors keep all their digits.
        let sine = to_f64(&(&product - &d * &d)).sqrt();
        let radians = sine.atan2(to_f64(&d));
        let cosine = root(&d, square.clone());
        // The only angles of a whole or fractional number of degrees with a rational cos².
        let known = [(ratio(0, 1), 90, 2), (ratio(1, 4), 60, 3), (ratio(1, 2), 45, 4), (ratio(3, 4), 30, 6), (ratio(1, 1), 0, 0)];
        let special = known.iter().find(|k| k.0 == square).map(|(_, degrees, part)| match (degrees, d.is_negative()) {
            (0, false) => (0, "0".to_string()),
            (0, true) => (180, "π".to_string()),
            (n, false) => (*n, format!("π/{part}")),
            (n, true) => (180 - n, ["2π/3", "3π/4", "5π/6"][(60 - n) as usize / 15].to_string()),
        });
        let lengths = format!("{} × {}", factor(&self.short(&length(&x))), factor(&self.short(&length(&y))));
        let steps = vec![
            self.dot_step(a, b),
            self.vector_length_step(a),
            self.vector_length_step(b),
            format!("cos θ = a · b ÷ (|a| × |b|) = {} ÷ ({lengths}) {}", self.short(&Val::Rat(d.clone())), cosine.tail(self.style)),
            "θ = arccos(cos θ), from 0° to 180°".to_string(),
        ];
        let (degrees, exact_degrees, exact_radians) = match &special {
            Some((n, r)) => (f64::from(*n), Some(format!("{n}°")), Some(r.clone())),
            None => (radians.to_degrees(), None, None),
        };
        let text = exact_degrees.clone().map_or_else(|| format!("≈ {}°", rounded(degrees)), |t| format!("= {t}"));
        self.items.push(Item { name: "angle_degrees".into(), text: format!("{label} {text}"), value: Value::Number(degrees), exact: exact_degrees, steps });
        let text = match &exact_radians {
            Some(r) if r == "0" => "= 0".to_string(),
            Some(r) => format!("= {r} ≈ {}", rounded(radians)),
            None => format!("≈ {}", rounded(radians)),
        };
        self.items.push(Item { name: "angle_radians".into(), text: format!("In radians {text}"), value: Value::Number(radians), exact: exact_radians, steps: Vec::new() });
        self.push("cosine", "Cosine of the angle", &cosine, Vec::new());
        match &special {
            Some((0, _)) => notes.push("a and b are parallel and point in the same direction.".into()),
            Some((180, _)) => notes.push("a and b are parallel and point in opposite directions.".into()),
            Some((90, _)) => notes.push("a and b are perpendicular: a · b = 0.".into()),
            None if matches!(rounded(degrees).as_str(), "90" | "180") => {
                notes.push(format!("The angle is not exactly {}°. The difference is too small to show.", rounded(degrees)));
            }
            _ => {}
        }
    }

    fn projection(&mut self, a: &Named, b: &Named) {
        let (x, y) = (a.values(), b.values());
        let (d, bb) = (dot(&x, &y), dot(&y, &y));
        if bb.is_zero() {
            return self.undefined("vector_projection", "Projection of a on b", b);
        }
        let share = &d / &bb;
        let along: Vec<Rat> = y.iter().map(|q| q * &share).collect();
        let across: Vec<Rat> = x.iter().zip(&along).map(|(p, q)| p - q).collect();
        let vals = |v: &[Rat]| v.iter().cloned().map(Val::Rat).collect::<Vec<_>>();
        let top = self.short(&Val::Rat(d.clone()));
        let steps = vec![
            self.dot_step(a, b),
            self.dot_step(b, b),
            format!(
                "(a · b ÷ b · b) × b = {} × {}",
                factor(&self.short(&Val::Rat(share))),
                b.text()
            ),
        ];
        self.push_list("vector_projection", "Projection of a on b", &vals(&along), steps);
        let size = self.short(&length(&y));
        let steps = vec![self.vector_length_step(b), format!("Scalar projection = a · b ÷ |b| = {} ÷ {}", factor(&top), factor(&size))];
        self.push("scalar_projection", "Scalar projection of a on b", &root(&d, &d * &d / &bb), steps);
        let steps = vec!["Part of a perpendicular to b = a - projection of a on b".to_string()];
        self.push_list("perpendicular_part", "Part of a perpendicular to b", &vals(&across), steps);
    }

    fn triple(&mut self, a: &Named, b: &Named, c: &Named) {
        let (x, y, z) = (a.values(), b.values(), c.values());
        let product = cross(&y, &z);
        let value = dot(&x, &product);
        let mut steps = vec!["First b × c:".to_string()];
        steps.extend(self.cross_steps(b, c));
        let texts: Vec<String> = product.iter().map(|q| self.short(&Val::Rat(q.clone()))).collect();
        let pairs: Vec<String> = a.parts.iter().zip(&texts).map(|(p, q)| format!("{}×{}", factor(&p.text), factor(q))).collect();
        steps.push(format!("a · (b × c) = {} {}", pairs.join(" + "), Val::Rat(value.clone()).tail(self.style)));
        self.push("triple_product", "a · (b × c) = (a × b) · c", &Val::Rat(value.clone()), steps);
        self.push("volume", "Volume of the parallelepiped", &Val::Rat(value.abs()), Vec::new());
    }
}
