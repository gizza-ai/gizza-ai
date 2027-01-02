//! The formula as a tree, and how it is shown back to the visitor.

/// Functions of one argument. `log_b` has its own node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum F {
    Sqrt, Cbrt, Abs, Exp, Ln, Log10, Log2,
    Sin, Cos, Tan, Sec, Csc, Cot, Asin, Acos, Atan,
    Sinh, Cosh, Tanh, Sech, Csch, Coth, Asinh, Acosh, Atanh,
}

const NAMES: [(&str, F); 25] = [
    ("sqrt", F::Sqrt), ("cbrt", F::Cbrt), ("abs", F::Abs), ("exp", F::Exp), ("ln", F::Ln), ("log10", F::Log10), ("log2", F::Log2),
    ("sin", F::Sin), ("cos", F::Cos), ("tan", F::Tan), ("sec", F::Sec), ("csc", F::Csc), ("cot", F::Cot),
    ("asin", F::Asin), ("acos", F::Acos), ("atan", F::Atan),
    ("sinh", F::Sinh), ("cosh", F::Cosh), ("tanh", F::Tanh), ("sech", F::Sech), ("csch", F::Csch), ("coth", F::Coth),
    ("asinh", F::Asinh), ("acosh", F::Acosh), ("atanh", F::Atanh),
];

impl F {
    pub fn name(self) -> &'static str {
        NAMES.iter().find(|(_, f)| *f == self).map_or("", |(n, _)| n)
    }

    /// Also `arcsin`, `arsinh`, `cosec` and the like, in any capitals.
    pub fn find(name: &str) -> Option<F> {
        let low = name.to_lowercase();
        let short = match low.as_str() {
            "cosec" => "csc",
            "cotan" => "cot",
            "arsinh" | "arcsinh" => "asinh",
            "arcosh" | "arccosh" => "acosh",
            "artanh" | "arctanh" => "atanh",
            "arcsin" => "asin",
            "arccos" => "acos",
            "arctan" => "atan",
            s => s,
        };
        NAMES.iter().find(|(n, _)| *n == short).map(|(_, f)| *f)
    }

    pub fn uses_angles(self) -> bool {
        matches!(self, F::Sin | F::Cos | F::Tan | F::Sec | F::Csc | F::Cot | F::Asin | F::Acos | F::Atan)
    }

    /// Repeats itself along x.
    pub fn turns(self) -> bool {
        matches!(self, F::Sin | F::Cos | F::Tan | F::Sec | F::Csc | F::Cot)
    }

    pub fn all_names() -> impl Iterator<Item = &'static str> {
        NAMES.iter().map(|(n, _)| *n)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ast {
    /// Value and the digits as written.
    Num(f64, String),
    Pi,
    E,
    X,
    Neg(Box<Ast>),
    Add(Box<Ast>, Box<Ast>),
    Sub(Box<Ast>, Box<Ast>),
    Mul(Box<Ast>, Box<Ast>),
    Div(Box<Ast>, Box<Ast>),
    Pow(Box<Ast>, Box<Ast>),
    Call(F, Box<Ast>),
    /// Base and argument.
    Log(Box<Ast>, Box<Ast>),
}

impl Ast {
    pub fn parts(&self) -> Vec<&Ast> {
        match self {
            Ast::Num(..) | Ast::Pi | Ast::E | Ast::X => vec![],
            Ast::Neg(a) | Ast::Call(_, a) => vec![a],
            Ast::Add(a, b) | Ast::Sub(a, b) | Ast::Mul(a, b) | Ast::Div(a, b) | Ast::Pow(a, b) | Ast::Log(a, b) => vec![a, b],
        }
    }

    pub fn any(&self, test: &dyn Fn(&Ast) -> bool) -> bool {
        test(self) || self.parts().iter().any(|p| p.any(test))
    }

    pub fn has_x(&self) -> bool {
        self.any(&|a| *a == Ast::X)
    }

    /// p/q in lowest terms, if this is a whole number or a fraction of whole numbers.
    pub fn fraction(&self) -> Option<(i64, i64)> {
        match self {
            Ast::Num(v, text) if v.fract() == 0.0 && v.abs() < 1e9 && !text.contains('e') => Some((*v as i64, 1)),
            Ast::Neg(a) => a.fraction().map(|(p, q)| (-p, q)),
            Ast::Div(a, b) => {
                let ((p, q), (r, s)) = (a.fraction()?, b.fraction()?);
                let (mut p, mut q) = (p.checked_mul(s)?, q.checked_mul(r)?);
                if q == 0 {
                    return None;
                }
                let (mut a, mut b) = (p.unsigned_abs(), q.unsigned_abs());
                while b != 0 {
                    (a, b) = (b, a % b);
                }
                let g = (a as i64).max(1) * q.signum();
                p /= g;
                q /= g;
                Some((p, q))
            }
            _ => None,
        }
    }

    fn level(&self) -> u8 {
        match self {
            Ast::Add(..) | Ast::Sub(..) => 1,
            Ast::Neg(_) => 2,
            Ast::Mul(..) | Ast::Div(..) => 3,
            Ast::Pow(..) => 4,
            _ => 5,
        }
    }

    /// With brackets wherever somebody could read it in another way. It can be entered again.
    pub fn text(&self, var: &str) -> String {
        let wrap = |a: &Ast, min: u8| if a.level() < min { format!("({})", a.text(var)) } else { a.text(var) };
        match self {
            Ast::Num(_, t) => t.clone(),
            Ast::Pi => "pi".into(),
            Ast::E => "e".into(),
            Ast::X => var.into(),
            Ast::Neg(a) => format!("-{}", wrap(a, 3)),
            Ast::Add(a, b) => format!("{} + {}", a.text(var), wrap(b, 3)),
            Ast::Sub(a, b) => format!("{} - {}", a.text(var), wrap(b, 3)),
            Ast::Mul(a, b) => format!("{}*{}", wrap(a, 3), wrap(b, if matches!(**b, Ast::Mul(..)) { 3 } else { 4 })),
            Ast::Div(a, b) => format!("{}/{}", wrap(a, 3), wrap(b, 4)),
            Ast::Pow(a, b) => format!("{}^{}", wrap(a, 5), wrap(b, 5)),
            Ast::Call(f, a) => format!("{}({})", f.name(), a.text(var)),
            Ast::Log(b, a) => match **b {
                Ast::Num(..) => format!("log_{}({})", b.text(var), a.text(var)),
                _ => format!("log_({})({})", b.text(var), a.text(var)),
            },
        }
    }
}
