//! Text for expressions, constraints and the page report.
use crate::number::decimal;
use crate::parse::{needs_sign, Constraint};
use crate::{sign, Amount, Answer, Check, Solved, Value, OUT_DIGITS};
use num_rational::BigRational as Q;
use num_traits::{One, Signed, Zero};

/// Longest exact value in a table; longer ones are shown as rounded decimals.
const MAX_CELL: usize = 12;

/// A typed number: as a decimal if decimals were typed and it is one, or as a fraction.
/// Never as 1e20, which cannot be read back next to a variable e.
fn plain(q: &Q, decimals: bool) -> String {
    match decimal(q, 15) {
        (t, true) if decimals && !t.contains('e') => t,
        _ => q.to_string(),
    }
}

/// "3x - (1/2)y + 10". It reads back as the same expression.
pub fn expression(factors: &[Q], constant: &Q, names: &[String], decimals: bool) -> String {
    let mut out = String::new();
    let mut push = |negative: bool, text: String| {
        out += match (out.is_empty(), negative) {
            (true, false) => "",
            (true, true) => "-",
            (false, false) => " + ",
            (false, true) => " - ",
        };
        out += &text;
    };
    for (q, name) in factors.iter().zip(names).filter(|(q, _)| !q.is_zero()) {
        let size = q.abs();
        let factor = plain(&size, decimals);
        let long = name.chars().nth(1).is_some_and(char::is_alphabetic);
        let between = if needs_sign(name) { "*" } else if long { " " } else { "" };
        push(q.is_negative(), match () {
            _ if size.is_one() => name.clone(),
            _ if factor.contains('/') => format!("({factor}){between}{name}"),
            _ => format!("{factor}{between}{name}"),
        });
    }
    if !constant.is_zero() || factors.iter().all(Zero::is_zero) {
        push(constant.is_negative(), plain(&constant.abs(), decimals));
    }
    out
}

/// "x + 2y <= 14"
pub fn constraint(c: &Constraint, names: &[String], decimals: bool) -> String {
    format!("{} {} {}", expression(&c.factors, &Q::zero(), names, decimals), sign(c.relation), plain(&c.rhs, decimals))
}

/// "= 6", "= 11/5 = 2.2" or "= 1/3 ≈ 0.3333333333"
fn equals(a: &Amount, decimals: bool) -> String {
    match &a.exact {
        Some(e) if *e == a.decimal || (decimals && !a.rounded) => format!("= {}", a.decimal),
        Some(e) => format!("= {e} {} {}", if a.rounded { "≈" } else { "=" }, a.decimal),
        None => format!("{} {}", if a.rounded { "≈" } else { "=" }, a.decimal),
    }
}

/// The same for a table.
fn cell(a: &Amount, decimals: bool) -> String {
    match &a.exact {
        Some(e) if e.len() <= MAX_CELL && (a.rounded || !decimals) => e.clone(),
        _ if a.rounded => format!("≈ {}", a.decimal),
        _ => a.decimal.clone(),
    }
}

fn list(values: &[Value], decimals: bool) -> String {
    values.iter().map(|v| format!("{} {}\n", v.name, equals(&v.amount, decimals))).collect()
}

/// The values in one line, for a second point.
fn line(values: &[Value], decimals: bool) -> String {
    let one = |v: &Value| match cell(&v.amount, decimals) {
        t if t.starts_with('≈') => format!("{} {t}", v.name),
        t => format!("{} = {t}", v.name),
    };
    values.iter().map(one).collect::<Vec<_>>().join(", ")
}

fn table(checks: &[Check], decimals: bool) -> String {
    let prices = checks.iter().any(|c| c.shadow_price.is_some());
    let mut rows = vec![vec!["Constraint".to_string(), "Left side".into(), "Slack".into()]];
    if prices {
        rows[0].push("Shadow price".into());
    }
    for c in checks {
        let label = c.label.as_ref().map(|l| format!("{l}: ")).unwrap_or_default();
        let slack = if c.binding { "0 (binding)".into() } else { cell(&c.slack, decimals) };
        let mut row = vec![label + &c.text, cell(&c.left, decimals), slack];
        row.extend(c.shadow_price.as_ref().map(|p| cell(p, decimals)));
        rows.push(row);
    }
    let width: Vec<usize> = (0..rows[0].len()).map(|j| rows.iter().map(|r| r[j].chars().count()).max().unwrap_or(0).min(80)).collect();
    let mut out = String::new();
    for row in &rows {
        let text: String = row.iter().zip(&width).map(|(t, w)| format!("{t:<w$}  ")).collect();
        out += text.trim_end();
        out.push('\n');
    }
    out
}

/// Lines of at most 76 characters; the page does not wrap the result, to keep the table intact.
fn wrap(text: &str) -> String {
    let (mut out, mut length) = (String::new(), 0);
    for word in text.split(' ') {
        let n = word.chars().count();
        if length > 0 && length + 1 + n > 76 {
            out += "\n  ";
            length = 2;
        } else if length > 0 {
            out.push(' ');
            length += 1;
        }
        out += word;
        length += n;
    }
    out + "\n"
}

/// The result as text for the page.
pub fn report(s: &Solved) -> String {
    let goal = if s.maximize { "maximize" } else { "minimize" };
    let d = s.decimals;
    let mut out = String::new();
    let mut is_rounded = false;
    match &s.answer {
        Answer::Optimal { optimum, solution, other, constraints } => {
            out += &format!("Optimal solution found.\n\n{} {}\n\n{}", if s.maximize { "Maximum" } else { "Minimum" }, equals(optimum, d), list(solution, d));
            is_rounded = optimum.rounded || solution.iter().any(|v| v.amount.rounded);
            out.push('\n');
            out += &match other {
                None => "This is the only optimal solution.\n".to_string(),
                Some(o) => wrap(&format!("There are other optimal solutions, such as {}. All points between the two are optimal too.", line(o, d))),
            };
            if !constraints.is_empty() {
                out += &format!("\n{}", table(constraints, d));
            }
        }
        Answer::Infeasible { conflict } => {
            out += "No solution: the problem is infeasible. No point meets all constraints.\n\n";
            out += if conflict.len() == 1 { "This cannot hold:\n" } else { "These cannot all hold together:\n" };
            conflict.iter().for_each(|c| out += &format!("  {c}\n"));
        }
        Answer::Unbounded { start, direction } => {
            let way = if s.maximize { "large" } else { "small" };
            out += &format!("No optimum: the problem is unbounded. The objective can be as {way} as you like.\n\n");
            out += &wrap(&format!("For example, start at {}.", line(start, d)));
            let changes: Vec<String> = direction.iter().filter(|v| v.amount.decimal != "0").map(|v| {
                let t = cell(&v.amount, d);
                match t.strip_prefix('-') {
                    Some(t) => format!("subtract {t} from {}", v.name),
                    None => format!("add {t} to {}", v.name),
                }
            }).collect();
            out += &wrap(&format!("Then {}, as often as you like. All constraints still hold, and the objective gets better every time.", changes.join(" and ")));
        }
    }
    out += &format!("\nYour problem, as it was read\n{goal} {}\n", s.objective);
    if !matches!(s.answer, Answer::Optimal { .. }) {
        s.constraints.iter().for_each(|c| out += &format!("  {c}\n"));
    }
    if !s.assumed.is_empty() {
        out += &wrap(&format!("Assumed: {} >= 0. Add for example \"{} free\" if it can be negative.", s.assumed.join(", "), s.assumed[0]));
    }
    if !s.free.is_empty() {
        out += &wrap(&format!("Can be negative: {}", s.free.join(", ")));
    }
    if is_rounded {
        out += &format!("\nValues after ≈ are rounded to {OUT_DIGITS} significant digits.\n");
    }
    if !s.notes.is_empty() {
        out.push('\n');
    }
    s.notes.iter().for_each(|n| out += &wrap(&format!("Note: {n}")));
    out.truncate(out.trim_end().len());
    out
}
