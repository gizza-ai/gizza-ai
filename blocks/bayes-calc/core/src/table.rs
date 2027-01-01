//! The list of hypotheses: one per line, "name, prior, likelihood".
use crate::parse::{bare_one, probability, quote, Kind, Prob, Style};

pub const MAX_ROWS: usize = 50;
pub const MAX_TABLE_CHARS: usize = 10_000;
pub const MAX_NAME_CHARS: usize = 60;

pub struct Row {
    pub name: String,
    pub prior: Prob,
    pub likelihood: Prob,
}

const FORMAT: &str = "Write one hypothesis per line as name, prior, likelihood, such as \"Machine A, 20%, 5%\"";

/// Tabs, bars or semicolons separate the fields if a line has them, otherwise commas.
fn fields(line: &str) -> Vec<&str> {
    let separator = ['\t', '|', ';'].into_iter().find(|c| line.contains(*c)).unwrap_or(',');
    let line = line.trim();
    let line = if separator == '|' { line.trim_matches('|') } else { line };
    line.split(separator).map(str::trim).collect()
}

/// "A,20%,5%; B,80%,1%" on one line: semicolons between rows, commas inside them.
fn rows(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split(';').map(str::trim).filter(|p| !p.is_empty()).collect();
        if line.contains(';') && parts.iter().all(|p| p.split(',').count() == 3) {
            out.extend(parts);
        } else {
            out.push(line.trim_end_matches([';', ' ']));
        }
    }
    out.retain(|line| !line.trim().is_empty());
    out
}

/// One column: a 1 is 100% only if another value shows that the column has plain numbers.
fn check_column(column: &str, values: &[(Prob, Style, String)], notes: &mut Vec<String>) -> Result<(), String> {
    let bare = values.iter().find(|v| v.1 == Style::Bare && v.0.p > 0.0);
    let percent = values.iter().find(|v| v.1 == Style::Percent && v.0.p > 0.0);
    if let Some(one) = values.iter().find(|v| v.1 == Style::BareOne) {
        if bare.is_none() || percent.is_some() {
            return Err(bare_one(&one.2, "1"));
        }
        notes.push(format!("{}: 1 was read as 100%, because other {column} are plain numbers from 0 to 1.", one.2));
    }
    if let (Some(b), Some(_)) = (bare, percent) {
        return Err(format!("{}: some {column} have a percent sign and this one does not, so it can mean two things. Write all with a percent sign, or none.", b.2));
    }
    Ok(())
}

pub fn parse(text: &str, notes: &mut Vec<String>) -> Result<Vec<Row>, String> {
    if text.chars().count() > MAX_TABLE_CHARS {
        return Err(format!("hypotheses is too long. At most {MAX_TABLE_CHARS} characters."));
    }
    let mut names: Vec<String> = Vec::new();
    let mut priors = Vec::new();
    let mut likelihoods = Vec::new();
    for (i, line) in rows(text).into_iter().enumerate() {
        let f = fields(line);
        if i == 0 && f.len() == 3 && f[1].to_lowercase().starts_with("prior") && !line.chars().any(|c| c.is_ascii_digit()) {
            continue;
        }
        let at = format!("Hypothesis {}", names.len() + 1);
        if f.len() != 3 {
            let why = if f.len() > 3 { " If the numbers have decimal commas or the name has a comma, separate the three parts with semicolons." } else { "" };
            return Err(format!("{at}: {} has {} {}, not 3. {FORMAT}.{why}", quote(line), f.len(), if f.len() == 1 { "part" } else { "parts" }));
        }
        let name: String = f[0].chars().filter(|c| !c.is_control()).collect();
        if name.is_empty() {
            return Err(format!("{at} has no name. {FORMAT}."));
        }
        if name.chars().count() > MAX_NAME_CHARS {
            return Err(format!("{at}: the name {} is too long. At most {MAX_NAME_CHARS} characters.", quote(&name)));
        }
        if names.contains(&name) {
            return Err(format!("{at}: the name {} is used twice. Give each hypothesis its own name.", quote(&name)));
        }
        if names.len() == MAX_ROWS {
            return Err(format!("There are more than {MAX_ROWS} hypotheses. At most {MAX_ROWS} are possible."));
        }
        for (value, what, kind, list) in [(f[1], "prior", Kind::Prior, &mut priors), (f[2], "likelihood", Kind::Likelihood, &mut likelihoods)] {
            let label = format!("{at}, {what}");
            if value.is_empty() {
                return Err(format!("{label} is missing. {FORMAT}."));
            }
            let (prob, style) = probability(&label, value, kind, notes)?;
            list.push((prob, style, label));
        }
        names.push(name);
    }
    if names.len() < 2 {
        return Err(format!("At least 2 hypotheses are needed. {FORMAT}. For one hypothesis, add a line for the case that it is false."));
    }
    check_column("priors", &priors, notes)?;
    check_column("likelihoods", &likelihoods, notes)?;
    Ok(names.into_iter().zip(priors).zip(likelihoods).map(|((name, prior), likelihood)| Row { name, prior: prior.0, likelihood: likelihood.0 }).collect())
}
