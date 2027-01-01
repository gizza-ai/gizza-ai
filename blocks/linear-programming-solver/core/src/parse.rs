//! Reads a linear program such as "max 3x + 5y; x + 2y <= 14; x, y >= 0".
use crate::expression::{add, expression, Linear, Names};
use crate::lex::{lex, normalize, Kind, Lexed, Token};
use crate::number::{decimal, short};
use crate::simplex::Relation;
use crate::{MAX_CHARS, MAX_CONSTRAINTS, MAX_VARIABLES};
use num_rational::BigRational as Q;
use num_traits::{Signed, Zero};

const EXAMPLE: &str = "Write for example: max 3x + 5y; x + 2y <= 14; 3x - y >= 0.";

pub struct Constraint {
    /// From the input, such as "labor" in "labor: 2x + y <= 10".
    pub label: Option<String>,
    /// One per variable.
    pub factors: Vec<Q>,
    pub relation: Relation,
    pub rhs: Q,
    /// It was typed with < or >.
    pub strict: bool,
    /// It only says that this variable is >= 0.
    pub sign_of: Option<usize>,
}

pub struct Problem {
    pub maximize: bool,
    pub objective: Vec<Q>,
    /// Added to the objective.
    pub constant: Q,
    pub names: Vec<String>,
    pub constraints: Vec<Constraint>,
    /// The variables that cannot be negative.
    pub nonnegative: Vec<bool>,
    /// The ones of them for which the input does not say it.
    pub assumed: Vec<bool>,
    /// Show decimals, because decimals were typed.
    pub decimals: bool,
    pub notes: Vec<String>,
}

#[derive(Default)]
struct Reader {
    names: Names,
    free: Vec<String>,
    nonnegative: Vec<String>,
    constraints: Vec<(Option<String>, Linear, Relation, bool)>,
}

/// What a word in a statement without a relation says about the named variables.
#[derive(Clone, Copy, PartialEq)]
enum Declare {
    Free,
    Nonnegative,
}

fn is_max(word: &str) -> Option<bool> {
    match word {
        "max" | "maximize" | "maximise" | "maximum" => Some(true),
        "min" | "minimize" | "minimise" | "minimum" => Some(false),
        _ => None,
    }
}

fn declares(word: &str) -> Option<Declare> {
    match word {
        "free" | "unrestricted" | "urs" | "unbounded" => Some(Declare::Free),
        "nonnegative" => Some(Declare::Nonnegative),
        _ => None,
    }
}

fn is_integer_word(word: &str) -> bool {
    matches!(word, "integer" | "integers" | "int" | "ints" | "binary" | "bin" | "boolean" | "whole")
}

const INTEGER: &str = "Whole-number and yes/no variables (integer programming) are not supported. Without that line you get the best solution with fractions allowed, and rounding it does not always give the best whole-number solution.";

pub fn parse(text: &str, all_free: bool) -> Result<Problem, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("The problem is longer than {MAX_CHARS} characters."));
    }
    let Lexed { text, tokens, scientific } = lex(&normalize(text))?;
    let tokens = keywords(tokens);
    if tokens.iter().all(|t| t.kind == Kind::End) {
        return Err(format!("Enter a linear program. {EXAMPLE}"));
    }
    let statements: Vec<&[Token]> = tokens.split(|t| t.kind == Kind::End).filter(|s| !s.is_empty()).collect();
    let show = |s: &[Token]| match (s.first(), s.last()) {
        (Some(a), Some(b)) => short(&text[a.start..b.end].iter().collect::<String>()),
        _ => String::new(),
    };
    let mut reader = Reader::default();
    let mut objective: Option<(bool, Linear, Option<String>)> = None;
    let mut k = 0;
    while k < statements.len() {
        let statement = statements[k];
        k += 1;
        let at = |e: String| format!("In \"{}\": {e}", show(statement));
        let (label, mut rest) = label(statement).map_err(at)?;
        if let Some(maximize) = rest.first().and_then(Token::word).and_then(|w| is_max(&w)) {
            if objective.is_some() {
                return Err(at("this is a second objective. Enter one max or min.".into()));
            }
            rest = &rest[1..];
            let (mut name, mut body) = objective_name(rest);
            // "Maximize" can stand on a line of its own.
            if body.is_empty() {
                if let Some(next) = statements.get(k) {
                    k += 1;
                    rest = next;
                    let (next_name, next_body) = objective_name(rest);
                    (name, body) = (next_name.or(name), next_body);
                }
            }
            let at = |e: String| format!("In the objective \"{}\": {e}", show(rest));
            let pieces = pieces(body);
            let first = pieces[0];
            if first.is_empty() {
                return Err(format!("There is nothing after max or min. {EXAMPLE}"));
            }
            if first.iter().any(|t| matches!(t.kind, Kind::Relation(..))) {
                return Err(at("there is a relation. Put a semicolon or a new line between the objective and the first constraint, and write a named objective as max z = 3x + 5y.".into()));
            }
            objective = Some((maximize, expression(first, &mut reader.names).map_err(at)?, name));
            reader.pieces(&pieces[1..], None).map_err(at)?;
            continue;
        }
        // A heading without content
        let heading = rest.len() == 1 && rest[0].word().is_some_and(|w| matches!(w.as_str(), "bounds" | "end" | "constraints"));
        if rest.is_empty() || heading {
            continue;
        }
        reader.pieces(&pieces(rest), label).map_err(at)?;
    }
    let Some((maximize, objective, objective_name)) = objective else {
        return Err(format!("There is no objective. Start with max or min. {EXAMPLE}"));
    };
    let Reader { mut names, free, nonnegative, constraints } = reader;
    let mut notes = vec![];
    for statement in &statements {
        remark(statement, &tokens, &mut notes).map_err(|e| format!("In \"{}\": {e}", show(statement)))?;
    }
    let listed = |s: &&&[Token]| s.iter().any(|t| matches!(t.kind, Kind::Relation(..))) && s[0].word().is_none_or(|w| is_max(&w).is_none());
    let dashed = |s: &&[Token]| s[0].is_sign('-') && s.len() > 1 && !s[1].tight;
    let count = statements.iter().filter(listed).count();
    if count > 1 && statements.iter().filter(listed).all(dashed) {
        notes.push("Every constraint starts with \"- \", which was read as a minus sign. If these are the dashes of a list, remove them.".into());
    }
    if let Some(name) = objective_name.filter(|n| names.list.contains(n)) {
        return Err(format!("\"{name}\" is the name of the objective and also a variable in the problem. Use another name for the objective, or leave it out: max 3x + 5y."));
    }
    for name in free.iter().chain(&nonnegative) {
        if !names.list.contains(name) {
            return Err(format!("\"{name}\" is declared, but it is not in the objective or a constraint. Check its spelling."));
        }
    }
    if names.list.is_empty() {
        return Err(format!("There are no variables. {EXAMPLE}"));
    }
    check_names(&names.list, scientific.as_deref(), &mut notes)?;
    if let Some(t) = names.fraction.take() {
        notes.push(format!("\"{t}\" was read as a fraction times the variable, not as a division by the variable."));
    }
    for t in &tokens {
        if let Kind::Number(q, text) = &t.kind {
            if grouped(text) {
                notes.push(format!("\"{text}\" was read as {}, with the point as decimal mark.", decimal(q, 15).0));
                break;
            }
        }
    }
    build(maximize, objective, constraints, &names.list, &free, &nonnegative, all_free, notes).map(|mut p| {
        p.decimals = tokens.iter().any(|t| matches!(&t.kind, Kind::Number(_, t) if t.contains('.')));
        p
    })
}

/// Words after a limit, as in "2x + y <= 100 hours" and "<= 100 (labor)", are not variables.
fn remark(statement: &[Token], all: &[Token], notes: &mut Vec<String>) -> Result<(), String> {
    let sides: Vec<&[Token]> = statement.split(|t| matches!(t.kind, Kind::Relation(..))).collect();
    if sides.len() < 2 {
        return Ok(());
    }
    let named = |side: &[Token]| side.iter().any(|t| t.name().is_some());
    // "x + y <= 100 x + y <= 80"
    let run_on = sides.len() == 3 && named(sides[0]) && sides[1].windows(2).any(|w| matches!(w[0].kind, Kind::Number(..)) && w[1].name().is_some() && !w[1].tight);
    if run_on {
        return Err("there are two relations, so a line break or a semicolon seems to be missing between two constraints.".into());
    }
    let (number, name, spaced) = match sides[sides.len() - 1] {
        [Token { kind: Kind::Number(_, n), .. }, name] => (n, name, !name.tight),
        [Token { kind: Kind::Number(_, n), .. }, open, name, close] if open.is_sign('(') && close.is_sign(')') => (n, name, true),
        _ => return Ok(()),
    };
    let Some(word) = name.name() else { return Ok(()) };
    if !named(sides[0]) || all.iter().filter(|t| t.name() == Some(word)).count() > 1 {
        return Ok(());
    }
    let (number, word) = (short(number), short(word));
    if spaced {
        return Err(format!("\"{word}\" is nowhere else in the problem. If it is a unit or a remark, leave it out, or write it in front as a label: {word}: 2x + y <= {number}. If it is a variable, write {number}*{word}."));
    }
    notes.push(format!("\"{word}\" in \"{number}{word}\" was read as a variable, although it is nowhere else in the problem. If it is a unit, leave it out."));
    Ok(())
}

/// Could "1.500" be meant as 1500?
fn grouped(text: &str) -> bool {
    text.split_once('.').is_some_and(|(a, b)| (1..=3).contains(&a.len()) && !a.starts_with('0') && b.len() == 3 && b.ends_with('0'))
}

/// Turns "subject to" into an end, "and" into a comma and "non-negative" into one word.
fn keywords(tokens: Vec<Token>) -> Vec<Token> {
    let mut out: Vec<Token> = vec![];
    for mut token in tokens {
        let word = token.word();
        let before = out.last().and_then(Token::word);
        match (before.as_deref(), word.as_deref()) {
            (Some("subject"), Some("to")) | (Some("such"), Some("that")) => {
                out.pop();
                token.kind = Kind::End;
            }
            (_, Some("st")) => token.kind = Kind::End,
            (_, Some("and")) => token.kind = Kind::Comma,
            (Some("non"), Some("negative")) => {
                token.start = out.pop().map_or(token.start, |t| t.start);
                token.kind = Kind::Name("nonnegative".into());
            }
            (_, Some("negative")) if out.len() > 1 && out[out.len() - 1].is_sign('-') && out[out.len() - 2].word().as_deref() == Some("non") => {
                out.pop();
                token.start = out.pop().map_or(token.start, |t| t.start);
                token.kind = Kind::Name("nonnegative".into());
            }
            // "free: x, y"
            (Some(word), None) if token.kind == Kind::Colon && declares(word).is_some() => continue,
            // "subject to:"
            (_, None) if token.kind == Kind::Colon && out.last().is_some_and(|t| t.kind == Kind::End) => continue,
            _ => {}
        }
        out.push(token);
    }
    out
}

/// Splits off "labor:", "1:", "1)" in front of a statement.
fn label(tokens: &[Token]) -> Result<(Option<String>, &[Token]), String> {
    let unclear = |shown: String, n: &str| Err(format!("\"{shown}\" could be the number of the constraint or a factor. Leave it out, or write a label as {n}: and a factor as {n}*x."));
    match tokens {
        [Token { kind: Kind::Number(_, n), .. }, sign, rest @ ..] if sign.is_sign(')') || sign.kind == Kind::Colon => return Ok((Some(short(n)), rest)),
        [Token { kind: Kind::Number(_, n), .. }, next, ..] if n.ends_with('.') && !next.tight && next.name().is_some() => {
            return unclear(short(n), n.trim_end_matches('.'));
        }
        [open, Token { kind: Kind::Number(_, n), .. }, close, next, ..] if open.is_sign('(') && close.is_sign(')') && !next.tight && !matches!(next.kind, Kind::Sign('*' | '/') | Kind::Relation(..)) => {
            return unclear(format!("({})", short(n)), n);
        }
        _ => {}
    }
    let words = tokens.iter().take_while(|t| t.name().is_some()).count();
    if words == 0 || tokens.get(words).map(|t| &t.kind) != Some(&Kind::Colon) {
        return Ok((None, tokens));
    }
    let text = |t: &Token| t.name().unwrap_or("").to_string();
    let first = tokens[0].word().unwrap_or_default();
    if is_max(&first).is_some() {
        return Ok((None, tokens));
    }
    if is_integer_word(&first) {
        return Err(INTEGER.into());
    }
    let label = tokens[..words].iter().map(text).collect::<Vec<_>>().join(" ");
    Ok((Some(label), &tokens[words + 1..]))
}

/// Splits off ":", "profit:", "z =" and "f(x, y) =" after max or min.
fn objective_name(tokens: &[Token]) -> (Option<String>, &[Token]) {
    let tokens = match tokens {
        [colon, rest @ ..] if colon.kind == Kind::Colon => rest,
        _ => tokens,
    };
    let Some(name) = tokens.first().and_then(Token::name).map(str::to_string) else { return (None, tokens) };
    let ends = |t: &Token| matches!(t.kind, Kind::Colon | Kind::Relation(Relation::Eq, _));
    // With "max x = 3" and no more, the name is a variable, and that is an error.
    if tokens.get(1).is_some_and(ends) {
        return (Some(name), objective_name(&tokens[2..]).1);
    }
    if tokens.get(1).is_some_and(|t| t.is_sign('(')) {
        if let Some(close) = tokens.iter().position(|t| t.is_sign(')')) {
            let list = tokens[2..close].iter().all(|t| t.name().is_some() || t.kind == Kind::Comma);
            if list && tokens.get(close + 1).is_some_and(ends) {
                return (Some(name), &tokens[close + 2..]);
            }
        }
    }
    (None, tokens)
}

fn pieces(tokens: &[Token]) -> Vec<&[Token]> {
    tokens.split(|t| t.kind == Kind::Comma).collect()
}

impl Reader {
    /// The constraints and declarations of one statement, which commas separate.
    /// "x, y >= 0" and "x, y free" are about several variables.
    fn pieces(&mut self, pieces: &[&[Token]], first_label: Option<String>) -> Result<(), String> {
        let mut waiting: Vec<&Token> = vec![];
        let mut declared = None;
        for (i, &piece) in pieces.iter().enumerate() {
            if piece.is_empty() {
                // A comma at the end of a line is fine, also after "x," "and y".
                if i + 1 == pieces.len() || i > 0 {
                    continue;
                }
                return Err("there is nothing before the comma.".into());
            }
            let (own, piece) = if i == 0 { (None, piece) } else { label(piece)? };
            let label = if i == 0 { first_label.clone() } else { own };
            if piece.iter().any(|t| matches!(t.kind, Kind::Relation(..))) {
                if !waiting.is_empty() {
                    let single = piece.len() > 1 && piece[0].name().is_some() && matches!(piece[1].kind, Kind::Relation(..));
                    if !single {
                        return Err(format!("\"{}\" before the comma has no <=, >= or =. Write a whole constraint, or a list such as x, y >= 0.", waiting[0].name().unwrap_or("")));
                    }
                    for name in std::mem::take(&mut waiting) {
                        let mut copy = piece.to_vec();
                        copy[0] = name.clone();
                        self.constraint(&copy, label.clone())?;
                    }
                }
                self.constraint(piece, label)?;
                declared = None;
                continue;
            }
            let words: Option<Vec<String>> = piece.iter().map(Token::word).collect();
            let Some(words) = words else {
                let comma = if pieces.len() > 1 { " A comma separates constraints, so write decimals with a point and leave out thousands separators." } else { "" };
                return Err(format!("there is no <=, >= or =, so this is not a constraint.{comma} {EXAMPLE}"));
            };
            if words.iter().any(|w| is_integer_word(w)) {
                return Err(INTEGER.into());
            }
            let found = words.iter().find_map(|w| declares(w));
            let names = piece.iter().zip(&words).filter(|(_, w)| declares(w).is_none() && !matches!(w.as_str(), "is" | "are" | "in" | "sign")).map(|(t, _)| t);
            let names: Vec<&Token> = names.collect();
            if names.len() > 1 {
                return Err("there is no sign between the names. Write a whole constraint such as x + y <= 5, or a list with commas such as x, y free.".into());
            }
            waiting.extend(names);
            if let Some(what) = found.or(declared) {
                if waiting.is_empty() {
                    return Err("there is no variable. Write for example x free.".into());
                }
                let list = if what == Declare::Free { &mut self.free } else { &mut self.nonnegative };
                list.extend(waiting.drain(..).filter_map(|t| t.name().map(str::to_string)));
                declared = Some(what);
            }
        }
        match waiting.first().and_then(|t| t.name()) {
            Some(name) => Err(format!("\"{name}\" has no <=, >= or =. {EXAMPLE}")),
            None => Ok(()),
        }
    }

    /// "a <= b" or "a <= b <= c"
    fn constraint(&mut self, tokens: &[Token], label: Option<String>) -> Result<(), String> {
        let sides: Vec<&[Token]> = tokens.split(|t| matches!(t.kind, Kind::Relation(..))).collect();
        let relations: Vec<(Relation, bool)> = tokens.iter().filter_map(|t| if let Kind::Relation(r, s) = t.kind { Some((r, s)) } else { None }).collect();
        if sides.len() > 3 || (sides.len() == 3 && (relations[0].0 != relations[1].0 || relations[0].0 == Relation::Eq)) {
            return Err("these relations do not fit together. Only 1 <= x <= 5 and 5 >= x >= 1 can have two. Write anything else as separate constraints.".into());
        }
        let mut values = vec![];
        for side in &sides {
            if side.is_empty() {
                return Err("one side is empty. Write 0 if it is zero.".into());
            }
            if let [Token { kind: Kind::Name(n), .. }] | [_, Token { kind: Kind::Name(n), .. }] = side {
                if matches!(n.to_lowercase().as_str(), "inf" | "infinity" | "infty") {
                    return Err("leave out limits that are infinite. Write \"x free\" for a variable that can be negative.".into());
                }
            }
            values.push(expression(side, &mut self.names)?);
        }
        for (pair, &(relation, strict)) in values.windows(2).zip(&relations) {
            // The variables stay on the left unless they are only on the right.
            let turned = pair[0].factors.is_empty() && !pair[1].factors.is_empty();
            let (left, right, relation) = match (turned, relation) {
                (false, r) => (&pair[0], &pair[1], r),
                (true, Relation::Le) => (&pair[1], &pair[0], Relation::Ge),
                (true, Relation::Ge) => (&pair[1], &pair[0], Relation::Le),
                (true, Relation::Eq) => (&pair[1], &pair[0], Relation::Eq),
            };
            let all = add(left.clone(), right, true, &mut self.names.operations)?;
            self.constraints.push((label.clone(), all, relation, strict));
        }
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
fn build(maximize: bool, objective: Linear, list: Vec<(Option<String>, Linear, Relation, bool)>, names: &[String], free: &[String], nonnegative: &[String], all_free: bool, mut notes: Vec<String>) -> Result<Problem, String> {
    // "x1, x2, z >= 0" where z is nowhere else, or "x_i >= 0" for all of them.
    let only_sign = |c: &(Option<String>, Linear, Relation, bool)| (c.1.constant.is_zero() && c.1.factors.len() == 1 && c.2 != Relation::Eq).then(|| *c.1.factors.keys().next().unwrap_or(&0));
    let elsewhere = |j: usize| objective.factors.contains_key(&j) || list.iter().any(|c| c.1.factors.contains_key(&j) && only_sign(c).is_none());
    let mut kept: Vec<usize> = (0..names.len()).filter(|&j| elsewhere(j)).collect();
    if kept.is_empty() {
        kept = (0..names.len()).collect();
    }
    let dropped = |j: &usize| !kept.contains(j);
    for j in (0..names.len()).filter(dropped) {
        // "x_i >= 0" could be meant for every variable.
        if all_free {
            return Err(format!("\"{}\" has a sign condition but is not in the objective or another constraint. If all variables are >= 0, set variables to nonnegative; otherwise write out every name, such as x1, x2 >= 0.", names[j]));
        }
        notes.push(format!("\"{}\" is left out, because it has a sign condition but is not in the objective or another constraint.", names[j]));
    }
    if kept.len() > MAX_VARIABLES {
        return Err(format!("There are {} variables. At most {MAX_VARIABLES} are supported.", kept.len()));
    }
    let row = |l: &Linear| -> Vec<Q> { kept.iter().map(|j| l.factors.get(j).cloned().unwrap_or_else(Q::zero)).collect() };
    let names: Vec<String> = kept.iter().map(|&j| names[j].clone()).collect();
    let n = names.len();
    let mut constraints: Vec<Constraint> = vec![];
    for c in list.iter().filter(|c| !only_sign(c).is_some_and(|j| dropped(&j))) {
        constraints.push(Constraint { label: c.0.clone(), factors: row(&c.1), relation: c.2, rhs: -&c.1.constant, strict: c.3, sign_of: None });
    }

    // Limits of single variables: (constraint, variable, lower limit?, limit)
    let mut limits = vec![];
    for (i, c) in constraints.iter().enumerate() {
        let used: Vec<usize> = (0..n).filter(|&j| !c.factors[j].is_zero()).collect();
        if let [j] = used[..] {
            let lower = match c.relation {
                Relation::Eq => None,
                r => Some((r == Relation::Ge) == c.factors[j].is_positive()),
            };
            limits.push((i, j, lower, &c.rhs / &c.factors[j]));
        }
    }
    let mut stated = vec![false; n];
    for &(i, j, lower, ref limit) in &limits {
        if lower == Some(true) && limit.is_zero() && !stated[j] {
            stated[j] = true;
            constraints[i].sign_of = Some(j);
        }
    }
    let count = constraints.iter().filter(|c| c.sign_of.is_none()).count();
    if count > MAX_CONSTRAINTS {
        return Err(format!("There are {count} constraints. At most {MAX_CONSTRAINTS} are supported, not counting x >= 0."));
    }
    let (mut known, mut assumed) = (stated.clone(), vec![false; n]);
    for (j, name) in names.iter().enumerate() {
        let declared_free = free.contains(name);
        if nonnegative.contains(name) {
            if declared_free {
                return Err(format!("\"{name}\" is declared both free and nonnegative. Keep one of them."));
            }
            known[j] = true;
        }
        if declared_free && stated[j] {
            notes.push(format!("{name} is declared free, but the constraint {name} >= 0 still holds."));
        }
        if known[j] || declared_free || all_free {
            continue;
        }
        let below = |lower: Option<bool>| limits.iter().find(|l| l.1 == j && l.2 == lower && l.3.is_negative());
        if let Some(l) = below(Some(true)) {
            notes.push(format!("{name} can be negative here: {name} >= {} replaces the usual {name} >= 0. If it must not be negative, add {name} >= 0.", decimal(&l.3, 10).0));
            continue;
        }
        if let Some(l) = below(Some(false)).or_else(|| below(None)) {
            return Err(format!("A constraint makes {name} {}{}, but variables are >= 0 unless the problem says otherwise. Add \"{name} free\" if {name} can be negative, or add \"{name} >= 0\" if it cannot.", if l.2.is_none() { "equal to " } else { "at most " }, decimal(&l.3, 10).0));
        }
        assumed[j] = true;
    }
    let nonnegative: Vec<bool> = known.iter().zip(&assumed).map(|(a, b)| *a || *b).collect();
    for c in &constraints {
        if c.factors.iter().all(Zero::is_zero) {
            let order = Q::zero().cmp(&c.rhs);
            let holds = match c.relation {
                Relation::Le => order.is_le(),
                Relation::Ge => order.is_ge(),
                Relation::Eq => order.is_eq(),
            };
            notes.push(format!("The constraint \"{}\" has no variables left. It {}.", crate::format::constraint(c, &names, false), if holds { "always holds" } else { "can never hold" }));
        }
    }
    if constraints.iter().any(|c| c.strict) {
        notes.push("< was read as <=, and > as >=, because a linear program has no strict limits.".into());
    }
    let (constant, objective) = (objective.constant.clone(), row(&objective));
    if objective.iter().all(Zero::is_zero) {
        notes.push("The objective has no variables, so every point that meets the constraints is optimal.".into());
    }
    Ok(Problem { maximize, objective, constant, names, constraints, nonnegative, assumed, decimals: false, notes })
}

/// The other names that make up this one, such as x*y for xy.
fn product(name: &str, names: &[String]) -> Option<String> {
    let mut reached: Vec<(usize, Vec<&str>)> = vec![(0, vec![])];
    let mut k = 0;
    while let Some((at, parts)) = reached.get(k).cloned() {
        k += 1;
        for part in names.iter().filter(|p| *p != name && name.get(at..).is_some_and(|rest| rest.starts_with(p.as_str()))) {
            let next = at + part.len();
            let parts: Vec<&str> = parts.iter().copied().chain([part.as_str()]).collect();
            if next == name.len() {
                return Some(parts.join("*"));
            }
            if !reached.iter().any(|(a, _)| *a == next) {
                reached.push((next, parts));
            }
        }
    }
    None
}

fn check_names(names: &[String], scientific: Option<&str>, notes: &mut Vec<String>) -> Result<(), String> {
    let plain = |n: &str| n.replace('_', "");
    for (i, a) in names.iter().enumerate() {
        let word = a.to_lowercase();
        let reserved = is_max(&word).is_some() || declares(&word).is_some();
        if reserved || matches!(word.as_str(), "subject" | "inf" | "infinity" | "infty" | "non") {
            return Err(format!("\"{a}\" cannot be the name of a variable, because it has a meaning of its own. Put a semicolon or a new line between statements, or use another name."));
        }
        if is_integer_word(&word) {
            return Err(INTEGER.into());
        }
        if let Some(b) = names[i + 1..].iter().find(|b| {
            let b = b.to_lowercase();
            word == b || (word.contains('_') != b.contains('_') && plain(&word) == plain(&b))
        }) {
            return Err(format!("Both \"{a}\" and \"{b}\" are used. Write a variable the same way everywhere, or use names that differ more."));
        }
        let c: Vec<char> = a.chars().collect();
        if c.windows(2).any(|w| w[0].is_ascii_digit() && w[1].is_alphabetic()) {
            return Err(format!("\"{a}\" could be one name, a product or a sum with a missing sign. In a name, digits can only come at the end, such as x1."));
        }
        if let Some(product) = product(a, names) {
            return Err(format!("\"{a}\" could be one variable or the product {product}, which is not linear. Use another name for it, such as {a}_total, or correct the expression."));
        }
        let letters = c.iter().all(|c| c.is_alphabetic());
        let single = |c: &char| matches!(c, 'x' | 'y' | 'z') || names.iter().any(|n| n.chars().eq([*c]));
        if letters && (2..=3).contains(&c.len()) && c.iter().any(single) {
            notes.push(format!("\"{a}\" was read as the name of one variable, not as a product."));
        }
        if let [base, index] = c[..] {
            let base = base.to_string();
            if names.contains(&base) {
                if index.is_ascii_digit() {
                    notes.push(format!("\"{base}\" and \"{a}\" were read as two different variables; {a} is not a power or multiple of {base}."));
                }
            } else if matches!(index, '2' | '3') && !names.contains(&format!("{base}1")) {
                notes.push(format!("\"{a}\" was read as the name of a variable, not as a power of {base}."));
            }
        }
    }
    if let Some(t) = scientific {
        // With d or f as a variable, 2e+3f is more likely 2e + 3f.
        let e = |n: &String| matches!(n.as_str(), "d" | "f" | "D" | "F") || n.strip_prefix(['e', 'E']).is_some_and(|r| r.bytes().all(|b| b.is_ascii_digit()));
        if names.iter().any(e) {
            return Err(format!("\"{t}\" could be a number in scientific notation or contain the variable e. Write the number without an exponent, or write 2*e3 for a variable e3 and 2e - 5 with spaces for a variable e."));
        }
        notes.push(format!("\"{t}\" was read as a number in scientific notation, not as a variable e."));
    }
    Ok(())
}

/// For the text of a constraint: does a factor need a sign before this name?
pub fn needs_sign(name: &str) -> bool {
    // 2e3 and 2e would be read as numbers, or look like them.
    name.starts_with(['e', 'E']) && !name.chars().nth(1).is_some_and(char::is_alphabetic)
}
