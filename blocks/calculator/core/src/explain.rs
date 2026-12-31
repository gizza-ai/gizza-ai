//! Error messages that say what to type instead.

use meval::tokenizer::{Operation, Token};
use meval::{Error, FuncEvalError, ParseError};

const FUNCTIONS: [&str; 23] = [
    "sqrt", "abs", "exp", "ln", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh",
    "cosh", "tanh", "asinh", "acosh", "atanh", "floor", "ceil", "round", "signum", "min", "max",
];
const PERCENT: &str =
    "% is the remainder operator, as in 10%3; to use a percentage, divide it by 100, e.g. 50/100";
const COMMA: &str =
    "write numbers without thousands separators (1000, not 1,000) and with a point for decimals (1.5)";

/// Explain why `expr` could not be evaluated.
pub fn error(expr: &str, error: &Error) -> String {
    match error {
        Error::ParseError(ParseError::MissingArgument) => ends_early(expr),
        Error::ParseError(ParseError::MissingRParen(1)) => {
            "1 closing parenthesis is missing; add )".into()
        }
        Error::ParseError(ParseError::MissingRParen(n)) => {
            format!("{n} closing parentheses are missing; add )")
        }
        Error::ParseError(ParseError::UnexpectedToken(at)) => {
            let (before, rest) = expr.split_at_checked(*at).unwrap_or((expr, ""));
            unexpected(before.trim_end(), rest.trim_start())
        }
        Error::UnknownVariable(name) => unknown_name(name),
        Error::Function(name, e) => function(name, e),
        other => other.to_string(),
    }
}

/// Explain why `token`, an operator or function, has no finite result.
/// `by_zero`: its last argument is zero.
pub fn non_finite(v: f64, token: &Token, by_zero: bool) -> String {
    let name = match token {
        Token::Func(name, _) => name.as_str(),
        Token::Binary(Operation::Rem) => "%",
        _ => "",
    };
    let reason = match name {
        "%" if by_zero => "remainder by zero; the number after % cannot be 0",
        "%" => {
            return "the remainder is not known: the number before % is too large, or the one after \
                    it too small, for the 15 digits that are kept of numbers such as exp(50) or \
                    sqrt(2)"
                .into()
        }
        "tan" => "tan has no value at pi/2, 3*pi/2 and so on",
        "ln" if v.is_infinite() => "the logarithm of zero is undefined",
        "asin" | "acos" => "asin and acos take a number from -1 to 1",
        "acosh" => "acosh takes a number of 1 or more",
        "atanh" => "atanh takes a number between -1 and 1",
        _ => return undefined(v),
    };
    let v = if v.is_nan() {
        "NaN".into()
    } else {
        v.to_string()
    };
    format!("non-finite result ({v}): {reason}")
}

/// Explain a result that is infinite or not a number, whatever led to it.
pub fn undefined(v: f64) -> String {
    if v.is_nan() {
        "non-finite result (NaN): the result is undefined, as for 0/0, or for the square root, \
         logarithm or fractional power of a negative number; for the cube root of -8 write \
         -(8^(1/3))"
            .into()
    } else {
        format!("non-finite result ({v}): division by zero, or a number larger than about 1.8e308")
    }
}

fn ends_early(expr: &str) -> String {
    match expr.chars().last() {
        None => "the expression is empty; enter an expression such as 2+2*3".into(),
        Some('%') => format!("a number is missing after %; {PERCENT}"),
        Some(c) => format!("the expression ends with \"{c}\"; add a number after it"),
    }
}

/// `rest` starts with something that cannot follow `before`.
fn unexpected(before: &str, rest: &str) -> String {
    let Some(c) = rest.chars().next() else {
        return ends_early(before);
    };
    let word = name_at_start(rest);
    let last = before.chars().last();
    let after_number =
        last.is_some_and(|p| p.is_ascii_alphanumeric() || p == '_' || p == ')' || p == '.');
    match c {
        '√' => return "write a square root as sqrt(16)".into(),
        'π' => return "write pi instead of π".into(),
        '²' | '³' => return "use ^ for powers, e.g. 3^2".into(),
        '!' => return "factorial (!) is not supported; write it out, e.g. 5*4*3*2*1".into(),
        '=' => return "enter only the expression, without =".into(),
        ',' if after_number => {
            return format!(
                "a comma only goes between function arguments, as in max(2, 3); {COMMA}"
            )
        }
        ')' if after_number => return "there is a ) without a matching (".into(),
        '*' if last == Some('*') => return "use ^ for powers, e.g. 2^3 instead of 2**3".into(),
        '*' | '/' | '^' | '%' | ')' | ',' if last == Some('%') => {
            return format!("a number is missing after %; {PERCENT}")
        }
        '*' | '/' | '^' | '%' | ')' | ',' => {
            return format!("a number is missing before \"{c}\"");
        }
        _ => {}
    }
    if let Some(hint) = broken_exponent(rest) {
        return hint;
    }
    if after_number {
        let previous = name_at_end(before);
        if FUNCTIONS.contains(&previous) {
            return needs_parentheses(previous);
        }
        if c.is_ascii_digit() && last.is_some_and(|p| p.is_ascii_digit()) {
            return "there is no operator between two numbers; write large numbers without spaces, \
                    e.g. 1000"
                .into();
        }
        // "50% of 200" fails at 200, "10 mod 3" at mod.
        if let Some(hint) = operator_word(previous).or_else(|| operator_word(word)) {
            return hint;
        }
        if let Some(digits) = word.strip_prefix(['x', 'X', 'b', 'B', 'o', 'O']) {
            let digit = digits.starts_with(|d: char| d.is_ascii_hexdigit());
            if previous == "0" && digit {
                return "hexadecimal, binary and octal numbers are not supported; write 0x10 as 16, \
                        and use * to multiply"
                    .into();
            }
            if word.starts_with(['x', 'X']) && !digits.starts_with(|d: char| !d.is_ascii_digit()) {
                return "to multiply, write * instead of x, e.g. 7*6".into();
            }
        }
        let name = word.to_ascii_lowercase();
        if c.is_ascii_alphabetic() && !is_known(&name) && !name.starts_with("log") {
            return unknown_name(word);
        }
        if c == '(' || c.is_ascii_alphanumeric() {
            return match before.len() + rest.len() {
                0..=40 => format!("to multiply, write *: {before}*{rest}"),
                _ => "to multiply, write * between the two parts, e.g. 2*(3+4)".into(),
            };
        }
    }
    format!(
        "unexpected \"{c}\"; use numbers, + - * / ^ %, parentheses, and functions such as sqrt(16)"
    )
}

/// What to write for a word that other calculators, or people, use as an operator.
fn operator_word(word: &str) -> Option<String> {
    Some(match word.to_ascii_lowercase().as_str() {
        "of" | "percent" => format!("for 50% of 200 write 50/100*200; {PERCENT}"),
        "mod" | "modulo" | "rem" => "write the remainder with %, e.g. 10 % 3".into(),
        "times" => "to multiply, write *, e.g. 7*6".into(),
        "div" | "over" => "to divide, write /, e.g. 7/2".into(),
        "plus" => "to add, write +, e.g. 7+2".into(),
        "minus" => "to subtract, write -, e.g. 7-2".into(),
        _ => return None,
    })
}

fn unknown_name(name: &str) -> String {
    if let Some(hint) = operator_word(name) {
        return hint;
    }
    let lower = name.to_ascii_lowercase();
    if lower == "pi" || lower == "e" {
        return format!("unknown name {name}; constants are lowercase, write {lower}");
    }
    if FUNCTIONS.contains(&lower.as_str()) {
        return needs_parentheses(&lower);
    }
    format!(
        "unknown name {}; the only names for numbers are pi and e",
        shown(name)
    )
}

fn function(name: &str, error: &FuncEvalError) -> String {
    if let FuncEvalError::UnknownFunction = error {
        if let Some(hint) = operator_word(name) {
            return hint;
        }
        let lower = name.to_ascii_lowercase();
        if lower == "pi" || lower == "e" {
            return format!("{name} is a number; to multiply, write *: {lower}*(2)");
        }
        if FUNCTIONS.contains(&lower.as_str()) {
            return format!("unknown function {name}; functions are lowercase, write {lower}");
        }
        if lower.starts_with("log") {
            return format!(
                "there is no function {}; use ln for the natural logarithm, and ln(100)/ln(10) \
                 for the base-10 logarithm of 100",
                shown(name)
            );
        }
        return format!(
            "there is no function {}. The functions are {}",
            shown(name),
            FUNCTIONS.join(", ")
        );
    }
    let count = match error {
        FuncEvalError::NumberArgs(1) => "1 number".to_string(),
        FuncEvalError::NumberArgs(n) => format!("{n} numbers"),
        _ => "at least 1 number".to_string(),
    };
    format!("{name} takes {count}; {COMMA}")
}

fn needs_parentheses(function: &str) -> String {
    let example = match function {
        "min" | "max" | "atan2" => "2, 3",
        "sqrt" => "16",
        _ => "1",
    };
    format!("{function} needs parentheses, e.g. {function}({example})")
}

/// Explain a number such as 2e or 2e+, which has no digits after its e.
fn broken_exponent(rest: &str) -> Option<String> {
    let digits = rest.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
    if digits.len() == rest.len() || !digits.starts_with(['e', 'E']) {
        return None;
    }
    let power = digits[1..].trim_start_matches(['+', '-']);
    if power.starts_with(|c: char| c.is_ascii_digit()) {
        return None; // a complete number, as in 1000 2e5
    }
    let name = name_at_start(digits);
    if FUNCTIONS.contains(&name) {
        return Some(format!("to multiply, write *, e.g. 2*{name}(1)"));
    }
    Some(
        "a number is missing after e; write 2*10^3 as 2e3, and 2 times the constant e as 2*e"
            .into(),
    )
}

fn is_known(name: &str) -> bool {
    name == "pi" || name == "e" || FUNCTIONS.contains(&name)
}

fn is_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn name_at_start(s: &str) -> &str {
    &s[..s.find(|c| !is_name(c)).unwrap_or(s.len())]
}

fn name_at_end(s: &str) -> &str {
    &s[s.trim_end_matches(is_name).len()..]
}

/// Text from the user, cut to a readable length.
fn shown(name: &str) -> String {
    let mut short: String = name.chars().take(30).collect();
    if short.len() < name.len() {
        short.push('…');
    }
    short
}
