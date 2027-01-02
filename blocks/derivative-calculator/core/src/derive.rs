//! The rules, applied to the expression as it was written, with one line for every step.
use crate::ast::{Ast, F};
use crate::ex::{add, add_all, div, fun, int, mul, mul_all, neg, pow, ratio, sub, Ex, Node};
use crate::simplify::{present, Style};


/// More steps than this are only counted.
pub const MAX_STEPS: usize = 40;
const MAX_LINE: usize = 400;

pub struct Walk<'a> {
    pub style: Style<'a>,
    pub steps: Vec<String>,
    /// Steps that are not in the list.
    pub hidden: usize,
}

/// The derivative of f(u) for u.
fn outer(f: F, u: &Ex) -> Ex {
    let g = |f: F| fun(f, u);
    let square = pow(u, &Ex::int(2));
    let one = Ex::one();
    let root = |e: &Ex| pow(e, &Ex::num(ratio(-1, 2)));
    let under = |e: &Ex| pow(e, &Ex::int(-1));
    let size = under(&g(F::Abs));
    match f {
        F::Sin => g(F::Cos),
        F::Cos => neg(&g(F::Sin)),
        F::Tan => pow(&g(F::Sec), &Ex::int(2)),
        F::Sec => mul(&g(F::Sec), &g(F::Tan)),
        F::Csc => neg(&mul(&g(F::Csc), &g(F::Cot))),
        F::Cot => neg(&pow(&g(F::Csc), &Ex::int(2))),
        F::Asin => root(&sub(&one, &square)),
        F::Acos => neg(&root(&sub(&one, &square))),
        F::Atan => under(&add(&square, &one)),
        F::Acot => neg(&under(&add(&square, &one))),
        F::Asec => mul(&size, &root(&sub(&square, &one))),
        F::Acsc => neg(&mul(&size, &root(&sub(&square, &one)))),
        F::Sinh => g(F::Cosh),
        F::Cosh => g(F::Sinh),
        F::Tanh => pow(&g(F::Sech), &Ex::int(2)),
        F::Sech => neg(&mul(&g(F::Sech), &g(F::Tanh))),
        F::Csch => neg(&mul(&g(F::Csch), &g(F::Coth))),
        F::Coth => neg(&pow(&g(F::Csch), &Ex::int(2))),
        F::Asinh => root(&add(&square, &one)),
        F::Acosh => root(&sub(&square, &one)),
        F::Atanh | F::Acoth => under(&sub(&one, &square)),
        F::Asech => neg(&mul(&under(u), &root(&sub(&one, &square)))),
        F::Acsch => neg(&mul(&size, &root(&add(&square, &one)))),
        F::Ln => under(u),
        F::Abs => div(&g(F::Abs), u),
        F::Sqrt => mul(&Ex::num(ratio(1, 2)), &root(u)),
        F::Cbrt => mul(&Ex::num(ratio(1, 3)), &pow(u, &Ex::num(ratio(-2, 3)))),
        F::Exp => g(F::Exp),
        F::Log10 | F::Log2 => under(&mul(u, &fun(F::Ln, &Ex::int(if f == F::Log2 { 2 } else { 10 })))),
    }
}

impl Walk<'_> {
    fn step(&mut self, rule: &str, of: &Ast, gives: &Ex) {
        if self.steps.len() >= MAX_STEPS {
            self.hidden += 1;
            return;
        }
        let x = self.style.variable;
        // Every part has at least one character, and writing takes time.
        if gives.size() > 2 * MAX_LINE {
            self.steps.push(format!("{rule} (too long to show)"));
            return;
        }
        let line = format!("{rule}: d/d{x} [{}] = {}", of.text(), present(gives, self.style).text());
        self.steps.push(if line.chars().count() > MAX_LINE { format!("{rule} (too long to show)") } else { line });
    }

    fn constant(&self, a: &Ast) -> bool {
        !a.has_var(self.style.variable)
    }

    fn is_variable(&self, a: &Ast) -> bool {
        matches!(a, Ast::Var(v) if &**v == self.style.variable)
    }

    /// " with the chain rule, u = 2*x", if there is something inside.
    fn chain(&self, u: &Ast) -> String {
        if self.is_variable(u) {
            return String::new();
        }
        let text = u.text();
        format!(" with the chain rule, {} = {}", self.inner(), if text.chars().count() > 80 { "the inside" } else { &text })
    }

    /// A letter for the inner function that is not the variable.
    fn inner(&self) -> &'static str {
        if self.style.variable == "u" { "w" } else { "u" }
    }

    /// The expression and its derivative.
    pub fn diff(&mut self, a: &Ast) -> (Ex, Ex) {
        if self.constant(a) {
            return (a.to_ex(), Ex::zero());
        }
        match a {
            Ast::Num(..) | Ast::Pi | Ast::E | Ast::Var(_) => (a.to_ex(), Ex::one()),
            Ast::Neg(b) => {
                let (v, d) = self.diff(b);
                let d = neg(&d);
                self.step("Constant multiple rule", a, &d);
                (neg(&v), d)
            }
            Ast::Sum(ts) => {
                let (mut vs, mut ds) = (Vec::new(), Vec::new());
                for (minus, t) in ts {
                    let sign = int(if *minus { -1 } else { 1 });
                    let (v, d) = self.diff(t);
                    vs.push((sign.clone(), v));
                    ds.push((sign, d));
                }
                let d = add_all(ds);
                self.step("Sum rule, term by term", a, &d);
                (add_all(vs), d)
            }
            Ast::Prod(fs) => self.product(a, fs),
            Ast::Pow(b, x) => self.power(a, b, x),
            Ast::Call(f, u) => {
                let (v, d) = self.diff(u);
                // The rule for x^(1/3) divides by zero for (x - x)^(1/3), but that is constant.
                let out = if d.is_zero() { Ex::zero() } else { mul(&outer(*f, &v), &d) };
                let w = Ex::var(self.inner());
                let mut rule = format!("Derivative of {}", f.name());
                if !self.is_variable(u) {
                    let inside = present(&outer(*f, &w), Style { decimals: false, ..self.style });
                    let w = self.inner();
                    rule = format!("{rule}, {}({w})' = {}*{w}',{}", f.name(), if matches!(inside, Ast::Neg(_)) { format!("({})", inside.text()) } else { inside.text() }, self.chain(u).trim_start_matches(" with the chain rule,"));
                    rule = rule.replacen("Derivative of", "Chain rule and derivative of", 1);
                }
                self.step(&rule, a, &out);
                (fun(*f, &v), out)
            }
        }
    }

    fn product(&mut self, a: &Ast, fs: &[(bool, Ast)]) -> (Ex, Ex) {
        let numbers: Vec<(bool, Ast)> = fs.iter().filter(|(_, f)| self.constant(f)).cloned().collect();
        let up: Vec<Ast> = fs.iter().filter(|(under, f)| !under && !self.constant(f)).map(|(_, f)| f.clone()).collect();
        let down: Vec<Ast> = fs.iter().filter(|(under, f)| *under && !self.constant(f)).map(|(_, f)| f.clone()).collect();
        let (top, bottom) = (self.factors(&up), self.factors(&down));
        let (shown, v, d) = match (top, bottom) {
            (Some(u), None) => u,
            (None, Some((shown, v, dv))) => {
                let of = Ast::Prod(vec![(true, shown)]);
                let d = neg(&mul(&dv, &pow(&v, &Ex::int(-2))));
                self.step("Reciprocal rule, (1/v)' = -v'/v^2", &of, &d);
                (of, pow(&v, &Ex::int(-1)), d)
            }
            (Some((su, u, du)), Some((sv, v, dv))) => {
                let of = Ast::Prod(vec![(false, su), (true, sv)]);
                let top = sub(&mul(&du, &v), &mul(&u, &dv));
                let d = mul(&top, &pow(&v, &Ex::int(-2)));
                self.step("Quotient rule, (u/v)' = (u'*v - u*v')/v^2", &of, &d);
                (of, div(&u, &v), d)
            }
            (None, None) => (Ast::int(1), Ex::one(), Ex::zero()),
        };
        if numbers.is_empty() {
            return (v, d);
        }
        let c = Ast::Prod(numbers).to_ex();
        let d = mul(&c, &d);
        self.step(if matches!(shown, Ast::Var(_)) { "Constant multiple rule with x' = 1" } else { "Constant multiple rule" }.replace("x'", &format!("{}'", self.style.variable)).as_str(), a, &d);
        (mul(&c, &v), d)
    }

    /// The product rule, one factor after the other.
    fn factors(&mut self, fs: &[Ast]) -> Option<(Ast, Ex, Ex)> {
        let mut fs = fs.iter();
        let first = fs.next()?;
        let (mut v, mut d) = self.diff(first);
        let mut shown = first.clone();
        let mut seen = vec![(false, first.clone())];
        for f in fs {
            let (w, e) = self.diff(f);
            seen.push((false, f.clone()));
            shown = Ast::Prod(seen.clone());
            d = add(&mul(&d, &w), &mul(&v, &e));
            v = mul(&v, &w);
            self.step("Product rule, (u*v)' = u'*v + u*v'", &shown, &d);
        }
        Some((shown, v, d))
    }

    fn power(&mut self, a: &Ast, b: &Ast, x: &Ast) -> (Ex, Ex) {
        let (v, d) = self.diff(b);
        let (n, e) = self.diff(x);
        let value = pow(&v, &n);
        if d.is_zero() && e.is_zero() {
            self.step("Constant rule", a, &d);
            return (value, d);
        }
        if self.constant(x) {
            let out = mul_all(vec![n.clone(), pow(&v, &sub(&n, &Ex::one())), d]);
            let rule = format!("Power rule{}", self.chain(b));
            self.step(&rule, a, &out);
            return (value, out);
        }
        if self.constant(b) {
            let natural = matches!(v.node(), Node::E);
            let out = mul_all(vec![value.clone(), if natural { Ex::one() } else { fun(F::Ln, &v) }, e]);
            let w = if self.is_variable(x) { self.style.variable } else { self.inner() };
            let end = if self.is_variable(x) { String::new() } else { format!("*{w}'") };
            let base = if natural { "e" } else { "a" };
            let rule = format!("Exponential rule{}, ({base}^{w})' = {base}^{w}{}{end}", self.chain(x), if natural { "" } else { "*ln(a)" });
            self.step(&rule, a, &out);
            return (value, out);
        }
        let inside = add(&mul(&e, &fun(F::Ln, &v)), &mul_all(vec![n, d, pow(&v, &Ex::int(-1))]));
        let out = mul(&value, &inside);
        self.step("General power rule, (u^v)' = u^v*(v'*ln(u) + v*u'/u)", a, &out);
        (value, out)
    }
}

/// `e` with values in place of the variables.
pub fn substitute(e: &Ex, values: &[(String, Ex)]) -> Ex {
    e.rebuild(&mut |x| match x.node() {
        Node::Var(v) => values.iter().find(|(n, _)| **n == **v).map_or(x.clone(), |(_, w)| w.clone()),
        _ => x,
    })
}

/// True for x^(1/3) and other roots that also exist for negative numbers.
pub fn has_odd_root(e: &Ex) -> bool {
    let mut found = false;
    e.rebuild(&mut |x| {
        if let Node::Pow(_, p) = x.node() {
            found |= p.as_num().is_some_and(|q| !q.is_integer() && q.odd_bottom());
        }
        x
    });
    found
}
