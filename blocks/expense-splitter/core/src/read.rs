//! The accepted lines, and the CSV.

use crate::amount::{amount, code};
use crate::names::{is_everyone, name, remark};
use crate::{Currency, People, MAX_LINES};
use gizza_ai_number_text::shorten;
use std::collections::BTreeSet;

pub const FORMS: &str = "Write one on each line: \"Ann paid 90 for Ann, Bob, Cy\", \"Ann paid 90\" for everyone, or \"Bob gave Ann 20\" for a repayment. What was bought can follow in brackets: \"Ann paid 90 (dinner)\".";
/// The last one is optional.
const HEADINGS: [&str; 4] = ["payer", "amount", "for", "note"];
const CSV_FORM: &str = "A CSV has the headings payer,amount,for and rows such as Ann,90,\"Ann, Bob, Cy\". An empty cell under \"for\" means everyone: Ann,90, What was bought can have a column with the heading note.";

pub enum What {
    /// The people who share, or `None` for everyone.
    Cost(Option<Vec<usize>>),
    Repayment(usize),
}

pub struct Entry {
    pub line: usize,
    pub payer: usize,
    /// In the smallest unit of the currency.
    pub amount: i64,
    pub what: What,
    /// What was bought.
    pub remark: Option<String>,
}

pub struct Read {
    pub entries: Vec<Entry>,
    pub people: People,
    pub currency: Currency,
    /// How unclear amounts and signs were read.
    pub notes: Vec<String>,
}

/// One line, before the amounts are converted to one currency.
struct Raw {
    line: usize,
    payer: usize,
    amount: crate::amount::Amount,
    what: What,
    remark: Option<String>,
}

pub fn read(text: &str) -> Result<Read, String> {
    // Marks that come along when text is copied. The joiners in Persian or Hindi names stay.
    let hidden = |c: char| matches!(c, '\u{feff}' | '\u{ad}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{2060}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let text = text.replace(hidden, "");
    let lines: Vec<(usize, &str)> = text.lines().enumerate().map(|(i, l)| (i + 1, l)).filter(|(_, l)| !l.trim().is_empty()).collect();
    let Some((first, rest)) = lines.split_first() else {
        return Err(format!("There are no expenses. {FORMS}"));
    };
    let mut people = People::default();
    let mut raw = Vec::new();
    let add = |line: usize, parsed: Result<Raw, String>, raw: &mut Vec<Raw>| {
        raw.push(parsed.map_err(|e| format!("Line {line}: {e}"))?);
        if raw.len() > MAX_LINES { Err(format!("There are more than {MAX_LINES} lines with an amount, and {MAX_LINES} is the limit. Split the expenses in smaller parts.")) } else { Ok(()) }
    };
    if let Some(table) = Table::from_heading(first.1).map_err(|e| format!("Line {}: {e}", first.0))? {
        for (line, text) in rest {
            let cells = cells(text, table.separator).map_err(|e| format!("Line {line}: {e}"))?;
            if cells.iter().any(|c| !c.is_empty()) {
                add(*line, table.row(*line, text, &cells, &mut people), &mut raw)?;
            }
        }
        if raw.is_empty() {
            return Err(format!("There are no rows under the headings. {CSV_FORM}"));
        }
    } else {
        for (line, text) in &lines {
            add(*line, sentence(*line, text, &mut people), &mut raw)?;
        }
    }
    in_one_currency(raw, people)
}

fn in_one_currency(raw: Vec<Raw>, people: People) -> Result<Read, String> {
    let signed = raw.iter().find_map(|r| r.amount.sign.map(|s| (r.line, s)));
    if let Some((line, sign)) = signed {
        if let Some((other_line, other)) = raw.iter().find_map(|r| r.amount.sign.filter(|s| code(s) != code(sign)).map(|s| (r.line, s))) {
            return Err(format!("The amounts have two different currency signs: {sign} in line {line} and {other} in line {other_line}. Write the same sign everywhere. Exchange rates are not part of this tool, so convert other currencies first."));
        }
    }
    let comma = |decimal: bool| raw.iter().find(|r| r.amount.decimal_comma == Some(decimal)).map(|r| r.line);
    if let (Some(decimal), Some(thousands)) = (comma(true), comma(false)) {
        return Err(format!("The comma is a decimal mark in line {decimal} and a thousands separator in line {thousands}, so the amounts are unclear. Write all amounts with a point for decimals and without thousands separators, such as 1234.50."));
    }
    let currency = Currency::of(signed.map(|(_, s)| s));
    let mut notes: Vec<String> = Vec::new();
    let mut entries = Vec::new();
    for r in &raw {
        if r.amount.hundredths % currency.hundredths() != 0 {
            let sign = currency.sign.unwrap_or_default();
            let yuan = if code(sign) == "JPY" { " ¥ is read as yen; for yuan write CNY." } else { "" };
            return Err(format!("Line {}: the amount has decimals, but {sign} has no cents. Write a whole number.{yuan}", r.line));
        }
        if let Some(note) = r.amount.note.as_ref().map(|n| format!("Line {}: {n}", r.line)) {
            notes.push(note);
        }
    }
    const SHOWN: usize = 5;
    if notes.len() > SHOWN {
        let more = notes.len() - SHOWN;
        notes.truncate(SHOWN);
        notes.push(format!("{more} more {} written in another way than shown in the result.", if more == 1 { "amount was" } else { "amounts were" }));
    }
    if let Some((_, sign)) = signed {
        let bare: Vec<usize> = raw.iter().filter(|r| r.amount.sign.is_none() && r.amount.hundredths > 0).map(|r| r.line).collect();
        if !bare.is_empty() {
            notes.push(format!("{}: no currency sign, so counted as {sign} like the others.", crate::notes::lines(&bare)));
        }
        let signs: BTreeSet<&str> = raw.iter().filter_map(|r| r.amount.sign).collect();
        if signs.len() > 1 {
            notes.push(format!("{} were counted as one currency, {}.", signs.iter().copied().collect::<Vec<_>>().join(" and "), code(sign)));
        }
        if signs.contains("¥") {
            notes.push("¥ was read as yen, in whole numbers. For yuan with two decimals, write CNY.".into());
        }
    }
    for r in raw {
        entries.push(Entry { line: r.line, payer: r.payer, amount: r.amount.hundredths / currency.hundredths(), what: r.what, remark: r.remark });
    }
    Ok(Read { entries, people, currency, notes })
}

/// `Ann paid 90 for Ann, Bob`, `Ann paid 90` or `Bob gave Ann 20`, perhaps with a bullet in front and
/// with what was bought in brackets at the end.
fn sentence(line: usize, text: &str, people: &mut People) -> Result<Raw, String> {
    let text = unwrapped(without_bullet(text.trim()));
    let (text, remark) = match text.strip_suffix(')').and_then(|t| t.split_once('(')) {
        Some((text, inside)) => (text.trim_end(), Some(remark(inside)?)),
        None => (text, None),
    };
    let words: Vec<&str> = text.split_whitespace().collect();
    let unread = || format!("\"{}\" is not one of the accepted lines. {FORMS}", shorten(text, 60));
    let is = |word: &str, keyword: &str| word.eq_ignore_ascii_case(keyword);
    let verbs: Vec<usize> = (0..words.len()).filter(|i| is(words[*i], "paid") || is(words[*i], "gave")).collect();
    let verb = match verbs.as_slice() {
        [] => return Err(unread()),
        [one] => *one,
        _ => return Err(format!("\"{}\" has \"paid\" or \"gave\" more than once. Write each payment on its own line.", shorten(text, 60))),
    };
    let (who, rest) = (words[..verb].join(" "), &words[verb + 1..]);
    if who.is_empty() || rest.is_empty() {
        return Err(unread());
    }
    let for_at = rest.iter().position(|w| is(w, "for"));
    if is(words[verb], "paid") {
        let (money, sharers) = rest.split_at(for_at.unwrap_or(rest.len()));
        let value = amount(&money.join(" ")).map_err(|e| {
            let to_person = money.len() > 1 && amount(money[money.len() - 1]).is_ok() && name(&money[..money.len() - 1].join(" ")).is_ok();
            if to_person { format!("\"{}\" is unclear. Money for one person is a repayment: write \"Bob gave Ann 20\". A shared cost is \"Ann paid 90 for Ann, Bob\".", shorten(text, 60)) } else { e }
        })?;
        let payer = people.add(&one_name(&who)?, line)?;
        let what = match sharers {
            [] => What::Cost(None),
            [_, names @ ..] => What::Cost(list(&names.join(" "), line, people)?),
        };
        return Ok(Raw { line, payer, amount: value, what, remark });
    }
    // "Bob gave Ann 20", with a currency sign perhaps as its own word
    if for_at.is_some() || is(rest[0], "to") || rest.iter().skip(1).any(|w| is(w, "to")) {
        return Err(format!("\"{}\" is not one of the accepted lines. Write a repayment as \"Bob gave Ann 20\", without other words.", shorten(text, 60)));
    }
    let start = rest.iter().position(|w| w.starts_with(|c: char| c.is_ascii_digit() || ".-\u{2212}".contains(c)) || amount(w).is_ok());
    let Some(mut start) = start.filter(|s| *s > 0) else {
        return Err(format!("\"{}\" needs a name and then an amount after \"gave\". Write a repayment as \"Bob gave Ann 20\".", shorten(text, 60)));
    };
    if start > 1 && amount(&format!("{} 1", rest[start - 1])).is_ok() {
        start -= 1; // EUR 20
    }
    let value = amount(&rest[start..].join(" "))?;
    let payer = people.add(&one_name(&who)?, line)?;
    let to = people.add(&one_name(&rest[..start].join(" "))?, line)?;
    if payer == to {
        return Err(format!("{} cannot give money to the same person. Write a repayment as \"Bob gave Ann 20\".", people.name(to)));
    }
    Ok(Raw { line, payer, amount: value, what: What::Repayment(to), remark })
}

/// `- Ann paid 90`, `1. Ann paid 90` and `1) Ann paid 90`.
fn without_bullet(text: &str) -> &str {
    let number = |t: &str| t.strip_suffix(['.', ')']).is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    text.split_once(' ').filter(|(first, _)| ["-", "–", "*", "•"].contains(first) || number(first)).map_or(text, |(_, rest)| rest)
}

/// Without quotes around it and a full stop at the end.
fn unwrapped(text: &str) -> &str {
    let mut text = text.trim();
    for (open, close) in [('"', '"'), ('\'', '\''), ('“', '”'), ('‘', '’')] {
        if let Some(inner) = text.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
            text = inner.trim();
        }
    }
    text.strip_suffix('.').unwrap_or(text).trim_end()
}

/// The person who pays or receives.
fn one_name(text: &str) -> Result<String, String> {
    if text.contains([',', ';', '&', '+', '/']) || text.split_whitespace().any(|w| w.eq_ignore_ascii_case("and")) {
        return Err(format!("\"{}\" looks like several people. Write one line for each person who paid or received money.", shorten(text, 60)));
    }
    name(text)
}

/// Names with a comma, a semicolon, `&` or `and` between them. `None` is everyone.
fn list(text: &str, line: usize, people: &mut People) -> Result<Option<Vec<usize>>, String> {
    if is_everyone(text) {
        return Ok(None);
    }
    let mut found: Vec<usize> = Vec::new();
    let mut add = |part: &[&str]| -> Result<(), String> {
        let id = people.add(&name(&part.join(" "))?, line)?;
        if found.contains(&id) {
            return Err(format!("{} is named twice among the people who share. Shares are equal, so write each name once.", people.name(id)));
        }
        found.push(id);
        Ok(())
    };
    let spaced = text.replace(',', " , ").replace(';', " ; ").replace('&', " & ");
    let words: Vec<&str> = spaced.split_whitespace().collect();
    let mut part: Vec<&str> = Vec::new();
    for (i, word) in words.iter().enumerate() {
        let and = *word == "&" || word.eq_ignore_ascii_case("and");
        if and && part.is_empty() && i > 0 && [",", ";"].contains(&words[i - 1]) {
            continue; // Ann, Bob, and Cy
        }
        if and || *word == "," || *word == ";" {
            add(&part)?;
            part.clear();
        } else {
            part.push(word);
        }
    }
    add(&part)?;
    Ok(Some(found))
}

struct Table {
    separator: char,
    /// How many headings there are.
    width: usize,
    /// The columns of payer, amount, for and note.
    columns: [Option<usize>; 4],
}

impl Table {
    /// `None` if the line has none of the headings.
    fn from_heading(text: &str) -> Result<Option<Self>, String> {
        let lower = text.to_lowercase();
        let separators: Vec<char> = ['\t', ';', ','].into_iter().filter(|c| text.contains(*c)).collect();
        let Some(&separator) = separators.first() else {
            return if HEADINGS.contains(&lower.trim()) { Err(format!("there is only one heading. {CSV_FORM}")) } else { Ok(None) };
        };
        let Ok(found) = cells(&lower, separator) else { return Ok(None) };
        if !found.iter().any(|c| HEADINGS.contains(&c.as_str())) {
            return Ok(None);
        }
        if let Some(unknown) = found.iter().find(|c| !HEADINGS.contains(&c.as_str())) {
            return Err(format!("the heading \"{}\" is not known. {CSV_FORM}", shorten(unknown, 40)));
        }
        let mut columns = [None; 4];
        for (column, heading) in columns.iter_mut().zip(HEADINGS) {
            let mut at = found.iter().enumerate().filter(|(_, c)| *c == heading).map(|(i, _)| i);
            *column = at.next();
            if column.is_none() && heading != "note" {
                return Err(format!("the heading \"{heading}\" is missing. {CSV_FORM}"));
            }
            if at.next().is_some() {
                return Err(format!("the heading \"{heading}\" is there twice. {CSV_FORM}"));
            }
        }
        Ok(Some(Table { separator, width: found.len(), columns }))
    }

    fn row(&self, line: usize, text: &str, cells: &[String], people: &mut People) -> Result<Raw, String> {
        if cells.len() != self.width {
            let gave = text.split_whitespace().any(|w| w.eq_ignore_ascii_case("gave") || w.eq_ignore_ascii_case("paid"));
            let help = if gave { "Sentences cannot be mixed with a CSV: write everything as lines such as \"Ann paid 90 for Ann, Bob\" and \"Bob gave Ann 20\"." } else { "Put quotes around a cell that has a separator in it, such as \"Ann, Bob\" or \"12,50\"." };
            return Err(format!("\"{}\" has {} {}, and there are {} headings. {help} {CSV_FORM}", shorten(text.trim(), 60), cells.len(), if cells.len() == 1 { "cell" } else { "cells" }, self.width));
        }
        let [payer, money, sharers, bought] = self.columns.map(|c| c.map_or("", |c| cells[c].as_str()));
        let value = amount(&money.split_whitespace().collect::<Vec<_>>().join(" "))?;
        let payer = people.add(&one_name(payer)?, line)?;
        let what = What::Cost(if sharers.is_empty() { None } else { list(sharers, line, people)? });
        let remark = if bought.is_empty() { None } else { Some(remark(bought)?) };
        Ok(Raw { line, payer, amount: value, what, remark })
    }
}

/// The cells of one line of a CSV, trimmed. Cells can have quotes around them.
fn cells(text: &str, separator: char) -> Result<Vec<String>, String> {
    let mut cells = vec![String::new()];
    let mut chars = text.chars().peekable();
    let (mut quoted, mut closed) = (false, false);
    while let Some(c) = chars.next() {
        let Some(cell) = cells.last_mut() else { break };
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            '"' if quoted => (quoted, closed) = (false, true),
            '"' if cell.trim().is_empty() && !closed => {
                cell.clear();
                quoted = true;
            }
            c if c == separator && !quoted => {
                cells.push(String::new());
                closed = false;
            }
            c if closed && !c.is_whitespace() => return Err(format!("there is text after the closing quote in \"{}\".", shorten(text.trim(), 60))),
            c => cell.push(c),
        }
    }
    if quoted {
        return Err(format!("a quote is not closed in \"{}\".", shorten(text.trim(), 60)));
    }
    Ok(cells.iter().map(|c| c.trim().to_string()).collect())
}
