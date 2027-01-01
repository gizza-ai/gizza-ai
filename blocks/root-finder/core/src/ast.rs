//! The formula as a reader sees it, written as text.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum F {
    Sin, Cos, Tan, Sec, Csc, Cot,
    Asin, Acos, Atan, Asec, Acsc, Acot,
    Sinh, Cosh, Tanh, Sech, Csch, Coth,
    Asinh, Acosh, Atanh, Asech, Acsch, Acoth,
    Ln, Abs, Sqrt, Cbrt, Exp, Log10, Log2,
}

const NAMES: [(F, &str); 31] = [
    (F::Sin, "sin"), (F::Cos, "cos"), (F::Tan, "tan"), (F::Sec, "sec"), (F::Csc, "csc"), (F::Cot, "cot"),
    (F::Asin, "asin"), (F::Acos, "acos"), (F::Atan, "atan"), (F::Asec, "asec"), (F::Acsc, "acsc"), (F::Acot, "acot"),
    (F::Sinh, "sinh"), (F::Cosh, "cosh"), (F::Tanh, "tanh"), (F::Sech, "sech"), (F::Csch, "csch"), (F::Coth, "coth"),
    (F::Asinh, "asinh"), (F::Acosh, "acosh"), (F::Atanh, "atanh"), (F::Asech, "asech"), (F::Acsch, "acsch"), (F::Acoth, "acoth"),
    (F::Ln, "ln"), (F::Abs, "abs"), (F::Sqrt, "sqrt"), (F::Cbrt, "cbrt"), (F::Exp, "exp"), (F::Log10, "log10"), (F::Log2, "log2"),
];

impl F {
    pub fn name(self) -> &'static str {
        NAMES.iter().find(|n| n.0 == self).map_or("", |n| n.1)
    }

    pub fn find(name: &str) -> Option<F> {
        if let Some((f, _)) = NAMES.iter().find(|n| n.1 == name) {
            return Some(*f);
        }
        // arcsin, arsinh, arcsinh, cosec, arccosec
        if name == "cosec" {
            return Some(F::Csc);
        }
        let rest = name.strip_prefix("arc").or_else(|| name.strip_prefix("ar").filter(|r| r.ends_with('h')))?;
        let rest = if rest == "cosec" { "csc" } else { rest };
        NAMES[6..24].iter().find(|n| n.1.strip_prefix('a') == Some(rest)).map(|n| n.0)
    }

    pub fn takes_angle(self) -> bool {
        matches!(self, F::Sin | F::Cos | F::Tan | F::Sec | F::Csc | F::Cot)
    }

    pub fn gives_angle(self) -> bool {
        matches!(self, F::Asin | F::Acos | F::Atan | F::Asec | F::Acsc | F::Acot)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Num {
    pub v: f64,
    /// False if the number had to be rounded to a floating-point number, such as 0.1.
    pub exact: bool,
    /// The exact fraction, if it is short: 0.25 is 1/4.
    pub frac: Option<(i64, i64)>,
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs().max(1) } else { gcd(b, a % b) }
}

pub fn fraction(p: i64, q: i64) -> Option<(i64, i64)> {
    if q == 0 || p == i64::MIN || q == i64::MIN {
        return None;
    }
    let g = gcd(p, q) * q.signum();
    Some((p / g, q / g))
}

impl Num {
    /// `digits` without a point, times 10^shift.
    pub fn new(digits: &str, shift: i64) -> Num {
        let v: f64 = format!("{digits}e{shift}").parse().unwrap_or(f64::NAN);
        let n = digits.trim_start_matches('0');
        let short = n.len() <= 15;
        let frac = n.parse::<i64>().ok().or(n.is_empty().then_some(0)).filter(|_| short && (-15..=3).contains(&shift)).and_then(|n| {
            let ten = 10i64.checked_pow(shift.unsigned_abs() as u32)?;
            if shift < 0 { fraction(n, ten) } else { fraction(n.checked_mul(ten)?, 1) }
        });
        // Halves, quarters and so on, and whole numbers.
        let exact = v == 0.0 || (v.abs() < 9e15 && (v * 1_048_576.0).fract() == 0.0 && short);
        Num { v, exact, frac }
    }

    pub fn int(n: i64) -> Num {
        Num { v: n as f64, exact: true, frac: Some((n, 1)) }
    }

    pub fn is_integer(&self) -> bool {
        self.v.fract() == 0.0
    }

    fn text(&self) -> String {
        let v = self.v;
        if v == 0.0 || (1e-6..1e15).contains(&v.abs()) {
            return format!("{v}");
        }
        let t = format!("{v:e}");
        let (m, x) = t.split_once('e').unwrap_or((&t, "0"));
        let x = if x.starts_with('-') { format!("({x})") } else { x.to_string() };
        if m == "1" { format!("10^{x}") } else { format!("{m}*10^{x}") }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ast {
    Num(Num),
    Pi,
    E,
    Var(String),
    Neg(Box<Ast>),
    /// True: subtracted.
    Sum(Vec<(bool, Ast)>),
    /// True: divided by.
    Prod(Vec<(bool, Ast)>),
    Pow(Box<Ast>, Box<Ast>),
    Call(F, Box<Ast>),
}

const SUM: u8 = 1;
const PRODUCT: u8 = 2;
const POWER: u8 = 3;
const ATOM: u8 = 4;

impl Ast {
    fn level(&self) -> u8 {
        match self {
            Ast::Num(n) => {
                let t = n.text();
                if t.contains('*') { PRODUCT } else if t.contains('^') { POWER } else { ATOM }
            }
            Ast::Neg(_) | Ast::Sum(_) => SUM,
            // -2*x
            Ast::Prod(fs) if matches!(fs.first(), Some((false, Ast::Neg(_)))) => SUM,
            Ast::Prod(_) => PRODUCT,
            Ast::Pow(..) => POWER,
            Ast::Pi | Ast::E | Ast::Var(_) | Ast::Call(..) => ATOM,
        }
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    /// In brackets if it binds less than `level`.
    fn inside(&self, level: u8, out: &mut String) {
        if self.level() < level {
            out.push('(');
            self.write(out);
            out.push(')');
        } else {
            self.write(out);
        }
    }

    fn write(&self, out: &mut String) {
        match self {
            Ast::Num(n) => out.push_str(&n.text()),
            Ast::Pi => out.push_str("pi"),
            Ast::E => out.push('e'),
            Ast::Var(v) => out.push_str(v),
            Ast::Neg(a) => {
                out.push('-');
                a.inside(PRODUCT, out);
            }
            Ast::Sum(ts) => {
                for (i, (minus, t)) in ts.iter().enumerate() {
                    out.push_str(match (i, minus) {
                        (0, false) => "",
                        (0, true) => "-",
                        (_, false) => " + ",
                        _ => " - ",
                    });
                    t.inside(if i == 0 && !minus { SUM } else { PRODUCT }, out);
                }
            }
            Ast::Prod(fs) => {
                for (i, (under, f)) in fs.iter().enumerate() {
                    if i > 0 {
                        out.push(if *under { '/' } else { '*' });
                    }
                    let first = i == 0 && matches!(f, Ast::Neg(_));
                    f.inside(if first { SUM } else if *under { POWER } else { PRODUCT }, out);
                }
            }
            Ast::Pow(b, x) => {
                b.inside(ATOM, out);
                out.push('^');
                x.inside(ATOM, out);
            }
            Ast::Call(f, u) => {
                out.push_str(f.name());
                out.push('(');
                u.write(out);
                out.push(')');
            }
        }
    }

    pub fn visit(&self, f: &mut dyn FnMut(&Ast)) {
        f(self);
        match self {
            Ast::Num(_) | Ast::Pi | Ast::E | Ast::Var(_) => {}
            Ast::Neg(a) | Ast::Call(_, a) => a.visit(f),
            Ast::Sum(ts) | Ast::Prod(ts) => ts.iter().for_each(|(_, t)| t.visit(f)),
            Ast::Pow(a, b) => {
                a.visit(f);
                b.visit(f);
            }
        }
    }

    pub fn any(&self, test: impl Fn(&Ast) -> bool) -> bool {
        let mut found = false;
        self.visit(&mut |a| found |= test(a));
        found
    }

    pub fn has_var(&self) -> bool {
        self.any(|a| matches!(a, Ast::Var(_)))
    }

    /// The names of all variables, in the order in which they appear.
    pub fn vars(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        self.visit(&mut |a| {
            if let Ast::Var(v) = a {
                if !out.contains(v) {
                    out.push(v.clone());
                }
            }
        });
        out
    }

    /// The exact fraction, for a number such as -2/3.
    pub fn rational(&self) -> Option<(i64, i64)> {
        match self {
            Ast::Num(n) => n.frac,
            Ast::Neg(a) => a.rational().map(|(p, q)| (-p, q)),
            Ast::Prod(fs) => fs.iter().try_fold((1i64, 1i64), |(p, q), (under, f)| {
                let (a, b) = f.rational()?;
                let (a, b) = if *under { (b, a) } else { (a, b) };
                fraction(p.checked_mul(a)?, q.checked_mul(b)?)
            }),
            Ast::Sum(ts) => ts.iter().try_fold((0i64, 1i64), |(p, q), (minus, t)| {
                let (a, b) = t.rational()?;
                let a = if *minus { -a } else { a };
                fraction(p.checked_mul(b)?.checked_add(a.checked_mul(q)?)?, q.checked_mul(b)?)
            }),
            Ast::Pow(b, x) => match (b.rational()?, x.rational()?) {
                ((p, q), (n @ 0..=60, 1)) if p != 0 => Some((p.checked_pow(n as u32)?, q.checked_pow(n as u32)?)),
                _ => None,
            },
            _ => None,
        }
    }

    /// The fraction, if it is written as one: 1/3, but not 0.2. Whole numbers count in any case.
    pub fn written_fraction(&self) -> Option<(i64, i64)> {
        self.rational().filter(|(_, q)| *q == 1 || !self.any(|a| matches!(a, Ast::Num(n) if !n.is_integer())))
    }

    /// The degree, if it is a polynomial with whole powers.
    pub fn degree(&self) -> Option<i64> {
        if !self.has_var() {
            return Some(0);
        }
        match self {
            Ast::Var(_) => Some(1),
            Ast::Neg(a) => a.degree(),
            Ast::Sum(ts) => ts.iter().try_fold(0, |m, (_, t)| t.degree().map(|d| m.max(d))),
            Ast::Prod(fs) => fs.iter().try_fold(0i64, |s, (under, f)| match f.degree()? {
                0 => Some(s),
                d if !*under => s.checked_add(d),
                _ => None,
            }),
            Ast::Pow(b, x) => match x.rational() {
                Some((n, 1)) if n >= 0 => b.degree()?.checked_mul(n),
                _ => None,
            },
            _ => None,
        }
    }
}
