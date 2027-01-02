//! Splits a formula into numbers, names and signs.
use crate::parse::quote;
use gizza_ai_number_text::read;

pub const GREEK: [(&str, &str); 22] = [
    ("α", "alpha"), ("β", "beta"), ("γ", "gamma"), ("δ", "delta"), ("ε", "epsilon"), ("ζ", "zeta"), ("η", "eta"), ("θ", "theta"), ("ι", "iota"), ("κ", "kappa"), ("λ", "lambda"),
    ("μ", "mu"), ("ν", "nu"), ("ξ", "xi"), ("ρ", "rho"), ("σ", "sigma"), ("τ", "tau"), ("υ", "upsilon"), ("φ", "phi"), ("χ", "chi"), ("ψ", "psi"), ("ω", "omega"),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Num,
    Name,
    /// A power in raised digits.
    Raised,
    Sign(char),
    End,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: Kind,
    pub text: String,
    /// A space before it.
    pub spaced: bool,
}

pub fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let c: Vec<char> = text.chars().collect();
    let mut out: Vec<Token> = Vec::new();
    let mut spaced = false;
    let mut i = 0;
    while i < c.len() {
        let start = i;
        let ch = c[i];
        if ch.is_whitespace() || matches!(ch, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{2061}' | '\u{2062}') {
            spaced = true;
            i += 1;
            continue;
        }
        let digit = |i: usize| c.get(i).is_some_and(char::is_ascii_digit);
        let kind = if ch.is_ascii_digit() || (ch == '.' && digit(i + 1)) {
            while digit(i) {
                i += 1;
            }
            if c.get(i) == Some(&'.') {
                i += 1;
                while digit(i) {
                    i += 1;
                }
                if c.get(i) == Some(&'.') {
                    return Err(format!("{} has two points in one number. Write thousands without separators: 1234567.", quote(text)));
                }
            }
            // 2e-3 is a power of ten, 2e^x and 2e are products.
            let sign = matches!(c.get(i + 1), Some('-' | '+' | '−')) as usize;
            if matches!(c.get(i), Some('e' | 'E')) && digit(i + 1 + sign) {
                i += 1 + sign;
                while digit(i) {
                    i += 1;
                }
                if c.get(i) == Some(&'.') || c.get(i).is_some_and(|c| c.is_alphabetic() || *c == '(') {
                    let all: String = c[start..(i + 1).min(c.len())].iter().collect();
                    return Err(format!("{} could be a power of ten or a product with e. Write for example 2*10^(-3)*x or 2*e - 3*x.", quote(&all)));
                }
            }
            Kind::Num
        } else if ch.is_ascii_alphabetic() {
            while c.get(i).is_some_and(char::is_ascii_alphabetic) {
                i += 1;
            }
            let word: String = c[start..i].iter().collect::<String>().to_lowercase();
            if word == "log" && digit(i) {
                while digit(i) {
                    i += 1;
                }
            } else if c.get(i) == Some(&'_') && word != "log" {
                i += 1;
                while c.get(i).is_some_and(char::is_ascii_alphanumeric) {
                    i += 1;
                }
            }
            Kind::Name
        } else if ch == 'π' || GREEK.iter().any(|(g, _)| g.starts_with(ch)) || ch == 'ϕ' || ch == 'ϑ' {
            i += 1;
            Kind::Name
        } else if "⁰¹²³⁴⁵⁶⁷⁸⁹⁻".contains(ch) {
            while c.get(i).is_some_and(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹⁻".contains(*c)) {
                i += 1;
            }
            Kind::Raised
        } else {
            i += 1;
            Kind::Sign(match ch {
                '*' if c.get(i) == Some(&'*') => {
                    i += 1;
                    '^'
                }
                '*' | '×' | '·' | '⋅' | '∙' | '∗' => '*',
                '/' | '÷' | '∕' | '⁄' => '/',
                '-' | '−' | '–' | '‐' => '-',
                '+' | '^' | '(' | ')' | '|' | '√' | '_' => ch,
                ',' => {
                    return Err(if start > 0 && digit(start - 1) && digit(i) {
                        let from = (0..start).rev().take_while(|i| digit(*i) || c[*i] == '.').last().unwrap_or(start);
                        let to = (i..c.len()).take_while(|i| digit(*i) || matches!(c[*i], '.' | ',') && digit(i + 1)).last().unwrap_or(i);
                        let all: String = c[from..=to].iter().collect();
                        let point = all.replace(',', ".");
                        match read(&all) {
                            // 1,500 and 2000,000
                            Ok(n) if all.matches([',', '.']).count() == 1 && (n.alternative.is_some() || n.plain.len() > 4 && n.plain.split_once('.').is_some_and(|(w, f)| f.len() == 3 && w.len() > 3)) => {
                                format!("{} could be a decimal comma or a thousands separator. Write {} or {}.", quote(&all), quote(&point), quote(&all.replace(',', "")))
                            }
                            // 0,5 and 1.000,5 and 1,234,567
                            Ok(n) => format!("Decimals need a point, and a comma has no other meaning in a formula: write {} instead of {}.", quote(&n.plain), quote(&all)),
                            Err(_) => format!("{} could not be read as one number. Write it with a decimal point and without other separators, such as 1234.5.", quote(&all)),
                        }
                    } else {
                        "A comma has no meaning in a formula. Decimals need a point (0.5), and a logarithm with base 2 is log_2(x).".into()
                    })
                }
                '=' => return Err("Enter only the function, such as x^2, without an equals sign.".into()),
                '°' => return Err("Angles are in radians. For degrees multiply by pi/180, such as sin(x*pi/180).".into()),
                '∫' => return Err("Enter only the function, such as x^2, and put the limits into the From and To fields.".into()),
                '[' | ']' | '{' | '}' => return Err(format!("Use round brackets ( ) instead of {ch}.")),
                '!' => return Err("Factorials are not possible here. Write the number, such as 24 for 4!.".into()),
                '\\' => return Err("LaTeX is not possible here. Write for example sqrt(x)/2.".into()),
                '<' | '>' | '≤' | '≥' => return Err("Inequalities and piecewise functions are not possible here. Integrate each piece by itself.".into()),
                '%' => return Err("Write 5 % as 0.05.".into()),
                _ => return Err(format!("The character {} has no meaning in a formula. Write for example x^2*exp(-x).", quote(&ch.to_string()))),
            })
        };
        out.push(Token { kind, text: c[start..i].iter().collect(), spaced });
        spaced = false;
    }
    out.push(Token { kind: Kind::End, text: String::new(), spaced });
    Ok(out)
}
