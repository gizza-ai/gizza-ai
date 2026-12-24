//! Numbers with 6 significant digits, in a unit of convenient size.

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Molarity,
    Mass,
    Volume,
    Amount,
}

/// To 6 significant digits.
pub fn round(x: f64) -> f64 {
    format!("{x:.5e}").parse().unwrap_or(x)
}

/// 0.25, 14.6099, 1.5e-9: no floating-point noise and no zeros at the end.
pub fn number(x: f64) -> String {
    let r = round(x);
    if r == 0.0 || (1e-4..1e6).contains(&r.abs()) {
        r.to_string()
    } else {
        format!("{r:e}")
    }
}

fn base(kind: Kind) -> &'static str {
    match kind {
        Kind::Molarity => "M",
        Kind::Mass => "g",
        Kind::Volume => "L",
        Kind::Amount => "mol",
    }
}

/// "250 mg". The value is in g, L, mol or mol/L.
pub fn quantity(x: f64, kind: Kind) -> String {
    let unit = base(kind);
    // 0.375 M is more usual than 375 mM.
    let whole = if kind == Kind::Molarity { 0.1 } else { 1.0 };
    let x = round(x);
    if kind == Kind::Mass && x >= 1000.0 {
        return format!("{} kg", number(x / 1000.0));
    }
    if x >= whole {
        return format!("{} {unit}", number(x));
    }
    let prefixes = [("m", 1e3), ("µ", 1e6), ("n", 1e9), ("p", 1e12)];
    let (prefix, factor) = prefixes.into_iter().find(|(_, f)| round(x * f) >= 1.0).unwrap_or(prefixes[3]);
    format!("{} {prefix}{unit}", number(x * factor))
}

/// "250 mg (0.25 g)", or one of them if they are the same.
pub fn both(x: f64, kind: Kind) -> String {
    let (short, plain) = (quantity(x, kind), format!("{} {}", number(x), base(kind)));
    if short == plain {
        short
    } else {
        format!("{short} ({plain})")
    }
}
