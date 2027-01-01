//! Reads the measured values and the correlations. Text with two plausible readings is an
//! error, or is read the usual way with a note.
use crate::formula::{continues_name, raised_to_plain, reserved, starts_name};

pub const MAX_CHARS: usize = 10_000;
pub const MAX_VARIABLES: usize = 30;
const MAX_NAME: usize = 40;
/// Stands for × 10^ inside this file; e is what was written as e.
const POWER: char = '\u{e000}';

#[derive(Clone, Debug, PartialEq)]
pub struct Variable {
    pub name: String,
    pub value: f64,
    pub uncertainty: f64,
}

/// For messages: at most 40 characters.
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &s[..end]),
        None => s.to_string(),
    }
}

/// One sign for minus, one for plus-minus, one letter for micro, and
/// POWER for × 10^.
fn plain_signs(text: &str) -> String {
    let mut s = raised_to_plain(text).replace(['−', '–', '—'], "-").replace("\\pm", "±").replace("+/-", "±").replace("+-", "±").replace("**", "^").replace('µ', "μ").replace(['\u{a0}', '\u{202f}', '\u{2009}'], " ");
    for sign in ['×', '·', '⋅', '*', 'x', 'X'] {
        let mut from = 0;
        while let Some(at) = s.get(from..).and_then(|r| r.find(sign)).map(|i| i + from) {
            let after = &s[at + sign.len_utf8()..];
            let power = after.trim_start().strip_prefix("10").and_then(|r| r.trim_start().strip_prefix('^')).map(|r| r.trim_start().trim_start_matches(['(', ' ']));
            let before = s[..at].trim_end();
            from = at + sign.len_utf8();
            if let Some(power) = power.filter(|_| before.ends_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | ')'))) {
                let end = power.find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+'))).unwrap_or(power.len());
                let (n, rest) = power.split_at(end);
                let rest = if after.contains("^(") || after.contains("^ (") { rest.trim_start().strip_prefix(')').unwrap_or(rest) } else { rest };
                from = before.len() + POWER.len_utf8() + n.len();
                s = format!("{before}{POWER}{n}{rest}");
            }
        }
    }
    s
}

/// For messages, with the power of ten as it was.
fn written(text: &str) -> String {
    shorten(&text.replace(POWER, " × 10^"))
}

/// A number as written: the digits, how many decimals, and the power of ten.
struct Number {
    text: String,
    decimals: i32,
    power: i32,
    /// 'e', POWER or ' ' if there is no power.
    style: char,
}

impl Number {
    fn value(&self) -> Result<f64, String> {
        self.scaled(0)
    }

    fn scaled(&self, by: i32) -> Result<f64, String> {
        let v: f64 = format!("{}e{}", self.text, self.power.saturating_add(by)).parse().map_err(|_| "is not a number".to_string())?;
        let zero = !self.text.contains(|c: char| matches!(c, '1'..='9'));
        if zero {
            return Ok(0.0);
        }
        if !(1e-100..=1e100).contains(&v.abs()) {
            return Err("is outside the range from 1e-100 to 1e100. Use other units".into());
        }
        Ok(v)
    }
}

/// The digits before a power or bracket. A comma is a decimal comma or separates thousands.
fn mantissa(text: &str, notes: &mut Vec<String>) -> Result<(String, i32), String> {
    let (sign, body) = match text.strip_prefix('-') {
        Some(r) => ("-", r.trim_start()),
        None => ("", text.strip_prefix('+').unwrap_or(text).trim_start()),
    };
    if body.contains(char::is_whitespace) && body.chars().all(|c| c.is_ascii_digit() || c.is_whitespace() || matches!(c, '.' | ',')) {
        return Err("is not clear. Write one number without spaces, and ± before its uncertainty".into());
    }
    if !body.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',')) || !body.contains(|c: char| c.is_ascii_digit()) {
        return Err("is not a number. Write a value such as 5.1 ± 0.2 or 5.1(2)".into());
    }
    let whole = |s: &str| {
        let mut groups = s.split(',');
        let first = groups.next().unwrap_or("");
        (1..=3).contains(&first.len()) && !first.starts_with('0') && groups.all(|g| g.len() == 3)
    };
    let read = match (body.matches(',').count(), body.matches('.').count()) {
        (0, 0 | 1) => return Ok((format!("{sign}{body}"), decimals(body))),
        (1, 0) if whole(body) => {
            let (thousand, decimal) = (body.replace(',', ""), body.replace(',', "."));
            return Err(format!("could be {thousand} or {decimal}. Write {thousand} without a separator, or {decimal} with a decimal point"));
        }
        (1, 0) => body.replace(',', "."),
        (_, 0) if whole(body) => body.replace(',', ""),
        (_, 1) if body.split_once('.').is_some_and(|(w, f)| whole(w) && !f.contains(',')) => body.replace(',', ""),
        _ => return Err("is not clear. Write the number without separators for thousands and with a decimal point, such as 1234.5".into()),
    };
    notes.push(format!("{sign}{body} was read as {sign}{read}."));
    let places = decimals(&read);
    Ok((format!("{sign}{read}"), places))
}

fn decimals(s: &str) -> i32 {
    s.split_once('.').map_or(0, |(_, f)| f.len() as i32)
}

fn number(text: &str, notes: &mut Vec<String>) -> Result<Number, String> {
    let text = text.trim();
    let at = text.find(['e', 'E', POWER]);
    let (body, power, style) = match at {
        None => (text, 0, ' '),
        Some(i) => {
            let power = text[i..].trim_start_matches(['e', 'E', POWER]).trim();
            let n: i32 = power.strip_prefix('+').unwrap_or(power).parse().map_err(|_| "is not a number".to_string())?;
            (text[..i].trim_end(), n, if text[i..].starts_with(POWER) { POWER } else { 'e' })
        }
    };
    let (text, decimals) = mantissa(body, notes)?;
    Ok(Number { text, decimals, power, style })
}

/// "5.1 ± 0.2", "5.1(2)", "(5.1 ± 0.2)e-3", "5.1 ± 2%" or "5.1".
fn quantity(text: &str, notes: &mut Vec<String>) -> Result<(f64, f64), String> {
    let text = text.trim();
    let text = text.strip_suffix("exact").or_else(|| text.strip_suffix("(exact)")).unwrap_or(text).trim();
    if text.is_empty() {
        return Err("has no value. Write a value such as 5.1 ± 0.2".into());
    }
    let pm = text.matches('±').count();
    if pm > 1 || text.matches('(').count() > 1 {
        return Err("has more than one uncertainty. Combine them first: the square root of the sum of their squares, if they are independent".into());
    }
    // (5.1 ± 0.2)e-3: the power belongs to both.
    let (inner, power) = match text.strip_prefix('(').and_then(|r| r.split_once(')')) {
        Some((inner, after)) if pm == 1 && inner.contains('±') => {
            let after = after.trim();
            let power = match after.strip_prefix(['e', 'E', POWER]) {
                Some(n) => n.strip_prefix('+').unwrap_or(n).parse::<i32>().map_err(|_| "has a power of ten that could not be read".to_string())?,
                None if after.is_empty() => 0,
                None if after.starts_with('%') => return Err("is in percent. Divide both numbers by 100, for example (5 ± 1)% is 0.05 ± 0.01".into()),
                None => return Err(unit(after)),
            };
            (inner, power)
        }
        _ => (text, 0),
    };
    if let Some((left, right)) = inner.split_once('±') {
        let (left, right) = (left.trim(), right.trim());
        if left.is_empty() || right.is_empty() {
            return Err("needs a number on both sides of ±".into());
        }
        if left.ends_with('%') {
            return Err("is in percent. Divide by 100, for example 5% ± 1% is 0.05 ± 0.01".into());
        }
        if right.contains("(k") || right.contains("(95") {
            return Err("is an expanded uncertainty. Divide it by its factor k (about 2 for 95%) and enter only the result".into());
        }
        if right.contains('(') || left.contains('(') {
            return Err("has more than one uncertainty. Use either ± or brackets".into());
        }
        check_unit(left)?;
        let v = number(left, notes)?;
        if let Some(p) = right.strip_suffix('%') {
            check_unit(p.trim())?;
            let percent = number(p, notes)?;
            let (value, share) = (v.scaled(power)?, percent.value()?);
            let u = positive(value.abs() * share / 100.0)?;
            positive(share)?;
            if value == 0.0 && share != 0.0 {
                return Err("is a percentage of 0, which is 0. Write the uncertainty as a number, such as 0 ± 0.1".into());
            }
            notes.push(format!("{} means {} of the value: ± {}.", shorten(right), shorten(right), crate::format::show(u, 6)));
            return Ok((value, u));
        }
        check_unit(right)?;
        let u = number(right, notes)?;
        let (value, spread) = (v.scaled(power)?, positive(u.scaled(power)?)?);
        let both = |n: &Number, p: i32| format!("({} ± {})e{p}", v.text, n.text);
        if power == 0 && v.style == ' ' && u.style != ' ' && u.power != 0 {
            if u.style == POWER {
                return Err(format!("is not clear: does the power of ten belong to both numbers? Write {} if it does, or {} ± {}e{} if it does not", both(&u, u.power), v.text, u.text, u.power));
            }
            notes.push(format!("the power of ten belongs only to the uncertainty: ± {}. If it belongs to both numbers, write {}.", crate::format::show(spread, 6), both(&u, u.power)));
        }
        if power == 0 && v.style != ' ' && v.power != 0 && u.style == ' ' && spread > value.abs() && value != 0.0 {
            return Err(format!("is not clear, because the uncertainty is larger than the value. If the power of ten belongs to both numbers, write {}. If not, write ± {}e0", both(&u, v.power), u.text));
        }
        return Ok((value, spread));
    }
    if text.contains(['+', '-']) && text.contains('/') || text.match_indices(['+', '-']).filter(|(i, _)| *i > 0 && !text[..*i].ends_with(['e', 'E', POWER])).count() > 1 {
        return Err("has two different uncertainties for plus and minus, which this method cannot use. Write one ± value, such as the larger of the two".into());
    }
    if text.ends_with('%') {
        return Err("is a percentage. Write 5% as 0.05, and an uncertainty in percent as 5.1 ± 2%".into());
    }
    if let Some((left, rest)) = text.split_once('(') {
        let (inside, after) = rest.split_once(')').ok_or("has no closing bracket")?;
        let after = after.trim();
        if !after.is_empty() && !after.starts_with(['e', 'E', POWER]) {
            return Err(unit(after));
        }
        if left.contains(['e', 'E', POWER]) {
            return Err("has its uncertainty after the power of ten. Write 5.1(2)e-3".into());
        }
        check_unit(left)?;
        let v = number(&format!("{left}{after}"), notes)?;
        let inside = inside.trim();
        let u = if inside.contains(['.', ',']) && !inside.contains(['e', 'E', POWER]) {
            let u = number(inside, notes)?;
            let spread = positive(u.scaled(v.power)?)?;
            // 0.0123(1.5): the uncertainty itself, or 1.5 of the last digit?
            if u.decimals != v.decimals && v.decimals > 0 && spread != 0.0 {
                let last = crate::format::show(u.scaled(-v.decimals)?, 15);
                let sign = |style: char| if style == POWER { format!(" × 10^{}", v.power) } else { format!("e{}", v.power) };
                let write = |u: &str| if v.power == 0 { format!("{} ± {u}", v.text) } else { format!("({} ± {u}){}", v.text, sign(v.style)) };
                return Err(format!("is not clear, because the numbers before and in the brackets do not have the same number of decimals. Write {} if the brackets hold the uncertainty itself, or {} if they count in the last digit", write(&u.text), write(&last)));
            }
            spread
        } else if !inside.is_empty() && inside.bytes().all(|b| b.is_ascii_digit()) {
            Number { text: inside.into(), decimals: 0, power: 0, style: ' ' }.scaled(v.power.saturating_sub(v.decimals))?
        } else {
            return Err("has something in brackets that is not an uncertainty. Write 5.1(2) or 5.1 ± 0.2".into());
        };
        let value = v.value()?;
        if v.decimals > 0 && value != 0.0 && u > value.abs() && !inside.contains(['.', ',']) {
            notes.push(format!("the brackets count in the last digit, so ({}) means ± {}, which is more than the value. If that is not what you mean, write the uncertainty after ±.", shorten(inside), crate::format::show(u, 15)));
        }
        return Ok((value, u));
    }
    check_unit(text)?;
    Ok((number(text, notes)?.value()?, 0.0))
}

fn positive(u: f64) -> Result<f64, String> {
    if u < 0.0 { Err("has a negative uncertainty. Write it without the minus sign".into()) } else { Ok(u) }
}

fn unit(text: &str) -> String {
    format!("contains \"{}\". Leave out units, and convert the values to matching units first, such as mA to A. If this is a factor (k=2), divide the uncertainty by it", shorten(text))
}

/// Letters behind a number.
fn check_unit(text: &str) -> Result<(), String> {
    let digits = text.rfind(|c: char| c.is_ascii_digit()).map(|i| &text[i + 1..]);
    match digits {
        Some(rest) if rest.contains(|c: char| c.is_alphabetic() || matches!(c, '°' | '%' | '/' | '$' | '€')) => Err(unit(rest.trim())),
        _ => Ok(()),
    }
}

/// Lines, semicolons, and commas in front of the next name.
fn entries(text: &str, next: impl Fn(&str) -> bool) -> Vec<&str> {
    let mut out = Vec::new();
    for line in text.split(['\n', '\r', ';']) {
        let mut start = 0;
        for (i, _) in line.match_indices(',') {
            if next(line[i + 1..].trim_start()) {
                out.push(&line[start..i]);
                start = i + 1;
            }
        }
        out.push(&line[start..]);
    }
    out.into_iter().map(|e| e.trim().trim_end_matches(',').trim_end()).filter(|e| !e.is_empty()).collect()
}

/// The length of the name at the start.
fn name_length(text: &str) -> usize {
    if !text.starts_with(starts_name) {
        return if text.starts_with('π') { 'π'.len_utf8() } else { 0 };
    }
    text.find(|c| !continues_name(c)).unwrap_or(text.len())
}

fn starts_entry(text: &str) -> bool {
    let n = name_length(text);
    n > 0 && text[n..].trim_start().starts_with(['=', ':'])
}

/// What follows the name, without its = or :. More than one of these is read as one, with a note.
fn after_sign<'a>(text: &'a str, notes: &mut Vec<String>) -> &'a str {
    let text = text.trim_start();
    let rest = text.trim_start_matches(['=', ':']);
    let signs = &text[..text.len() - rest.len()];
    if signs.len() > 1 {
        notes.push(format!("{} was read as =.", shorten(signs)));
    }
    rest.trim()
}

fn canonical(name: &str) -> String {
    if name == "π" { "pi".into() } else { name.into() }
}

fn too_long(field: &str, text: &str) -> Result<(), String> {
    match text.chars().nth(MAX_CHARS) {
        Some(_) => Err(format!("{field}: too long. At most {MAX_CHARS} characters are possible.")),
        None => Ok(()),
    }
}

/// Angles may carry the unit that was chosen.
fn without_angle(text: &str, degrees: bool) -> Result<String, String> {
    let lower = text.to_lowercase();
    let word = |names: &[&str]| lower.split(|c: char| !c.is_alphabetic()).any(|w| names.contains(&w));
    let sign = text.match_indices('°').any(|(i, _)| !text[i + 2..].trim_start().starts_with(['C', 'F', 'K']));
    let (deg, rad) = (sign || word(&["deg", "degree", "degrees"]), word(&["rad", "radian", "radians"]));
    if deg && !degrees {
        return Err("is in degrees, but the angle unit is radians. Set the angle unit to degrees".into());
    }
    if rad && degrees {
        return Err("is in radians, but the angle unit is degrees. Set the angle unit to radians".into());
    }
    let mut out = if sign { text.replace('°', "") } else { text.to_string() };
    for w in ["degrees", "degree", "deg", "radians", "radian", "rad"] {
        if deg || rad {
            out = out.replace(w, "");
        }
    }
    Ok(out)
}

pub fn values(text: &str, degrees: bool, notes: &mut Vec<String>) -> Result<Vec<Variable>, String> {
    too_long("Values", text)?;
    let text = plain_signs(text);
    let mut out: Vec<Variable> = Vec::new();
    for entry in entries(&text, starts_entry) {
        let shown = written(entry);
        if !starts_entry(entry) {
            return Err(format!("Values: \"{shown}\" could not be read. Write one variable per line with its name, such as x = 5.1 ± 0.2."));
        }
        let (name, rest) = entry.split_at(name_length(entry));
        let name = canonical(name);
        let mut own = Vec::new();
        let rest = after_sign(rest, &mut own);
        if name.chars().count() > MAX_NAME {
            return Err(format!("Values: the name {} is too long. At most {MAX_NAME} characters are possible.", shorten(&name)));
        }
        if let Some(reason) = reserved(&name) {
            return Err(format!("Values: {reason}"));
        }
        if out.iter().any(|v| v.name == name) {
            return Err(format!("Values: {name} is there twice. Keep one line for each name."));
        }
        if out.len() == MAX_VARIABLES {
            return Err(format!("Values: at most {MAX_VARIABLES} variables are possible."));
        }
        let (value, uncertainty) = without_angle(rest, degrees)
            .and_then(|rest| quantity(&rest, &mut own))
            .map_err(|e| format!("Values: {name}: \"{}\" {e}.", written(rest)))?;
        notes.extend(own.into_iter().map(|n| format!("{name}: {n}")));
        if name == "e" || name == "pi" {
            notes.push(format!("{name} is your value {}, not the mathematical constant.", crate::format::show(value, 12)));
        }
        out.push(Variable { name, value, uncertainty });
    }
    if out.is_empty() {
        return Err("Values: missing. Write one variable per line, such as x = 5.1 ± 0.2.".into());
    }
    Ok(out)
}

/// r(V, I) = -0.36, or V, I = -0.36. The result is the full matrix, with 0 for constants.
pub fn correlations(text: &str, vars: &[Variable], notes: &mut Vec<String>) -> Result<Option<Vec<Vec<f64>>>, String> {
    too_long("Correlations", text)?;
    let text = plain_signs(text);
    let n = vars.len();
    let mut matrix: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect();
    let mut seen = vec![vec![false; n]; n];
    let mut any = false;
    // A new entry starts with a name, or a name and a bracket, but not directly before "=".
    let next = |t: &str| {
        let k = name_length(t);
        k > 0 && t[k..].trim_start().starts_with('(') || {
            let after = t[k..].trim_start().trim_start_matches(',').trim_start();
            let m = name_length(after);
            k > 0 && m > 0 && after[m..].trim_start().starts_with(['=', ':'])
        }
    };
    for entry in entries(&text, next) {
        let shown = written(entry);
        let bad = || format!("Correlations: \"{shown}\" could not be read. Write one pair per line, such as x, y = 0.5.");
        let (pair, r) = entry.split_at(entry.find(['=', ':']).ok_or_else(bad)?);
        let mut own = Vec::new();
        let r = after_sign(r, &mut own);
        let pair = pair.trim();
        let (function, inside) = match pair.split_once('(') {
            Some((f, rest)) => (f.trim(), rest.strip_suffix(')').ok_or_else(bad)?),
            None => ("", pair),
        };
        let names: Vec<String> = inside.split(|c: char| c == ',' || c.is_whitespace()).filter(|s| !s.is_empty()).map(canonical).collect();
        let [a, b] = names.as_slice() else { return Err(bad()) };
        if [a, b].iter().any(|n| name_length(n) != n.len()) {
            return Err(bad());
        }
        match function.to_lowercase().as_str() {
            "" | "r" | "ρ" | "rho" | "cor" | "corr" | "correlation" => {}
            // u(x, y) is the covariance in the GUM (5.2.2).
            "cov" | "covar" | "covariance" | "u" | "s" | "σ" | "sigma" => return Err(format!("Correlations: \"{shown}\" is a covariance, but this needs the correlation coefficient. Divide the covariance by both uncertainties, and write the result as r({a}, {b}).")),
            _ => return Err(format!("Correlations: \"{}\" in \"{shown}\" is not known. Write a correlation coefficient as r({a}, {b}) = 0.5.", shorten(function))),
        }
        let find = |name: &str| vars.iter().position(|v| v.name == name).ok_or_else(|| format!("Correlations: {} is not in the values. Capital and small letters are different.", shorten(name)));
        let (i, j) = (find(a)?, find(b)?);
        if i == j {
            return Err(format!("Correlations: \"{shown}\" names the same variable twice."));
        }
        if seen[i][j] {
            return Err(format!("Correlations: the pair {a}, {b} is there twice."));
        }
        let r = number(r, &mut own).and_then(|r| r.value()).map_err(|e| format!("Correlations: {a}, {b}: \"{}\" {e}.", written(r.trim())))?;
        notes.extend(own.into_iter().map(|n| format!("Correlation of {a} and {b}: {n}")));
        if !(-1.0..=1.0).contains(&r) {
            return Err(format!("Correlations: {a}, {b}: a correlation coefficient must be from -1 to 1, not {}. A covariance must be divided by both uncertainties first.", crate::format::show(r, 6)));
        }
        (seen[i][j], seen[j][i], any) = (true, true, true);
        // A constant has no correlation. In the matrix it would take away from the spread of the other one.
        if vars[i].uncertainty == 0.0 || vars[j].uncertainty == 0.0 {
            notes.push(format!("The correlation of {a} and {b} has no effect, because one of them has no uncertainty."));
        } else {
            (matrix[i][j], matrix[j][i]) = (r, r);
        }
    }
    Ok(any.then_some(matrix))
}

/// The lower triangle L with L × Lᵀ = matrix.
pub fn triangle(matrix: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, String> {
    let n = matrix.len();
    let mut l = vec![vec![0.0; n]; n];
    let impossible = || "Correlations: these coefficients cannot all be true together. For example, if x follows y and y follows z, then x must follow z. Check the signs and add the missing pairs.".to_string();
    for j in 0..n {
        let pivot = matrix[j][j] - l[j][..j].iter().map(|v| v * v).sum::<f64>();
        if pivot < -1e-9 {
            return Err(impossible());
        }
        let root = if pivot < 1e-12 { 0.0 } else { pivot.sqrt() };
        l[j][j] = root;
        for i in j + 1..n {
            let rest = matrix[i][j] - (0..j).map(|k| l[i][k] * l[j][k]).sum::<f64>();
            if root == 0.0 && rest.abs() > 1e-6 {
                return Err(impossible());
            }
            l[i][j] = if root == 0.0 { 0.0 } else { rest / root };
        }
    }
    Ok(l)
}
