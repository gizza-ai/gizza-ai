//! capacitor-code-decoder core: the marking on a small capacitor to its value, and back.
//!
//! Every reading is exact decimal arithmetic in picofarads. The tables and their sources are
//! in `tables.rs`. Where a marking has two readings, the result names the other one or the
//! input is refused with the way to write it.
mod dec;
mod encode;
mod parse;
mod tables;
#[cfg(test)]
mod tests;

use dec::{show, Dec};
use serde::Serialize;
use tables::Size;

pub const MAX_ITEMS: usize = 50;
pub const MAX_CHARS: usize = 2000;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Part {
    pub part: String,
    pub meaning: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Alternative {
    pub reading: String,
    pub capacitance: String,
    pub pf: f64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Voltage {
    /// `2A`, if it was a code.
    pub code: Option<String>,
    pub volts: f64,
    #[serde(skip)]
    pub shown: String,
    /// `dc` or `ac`, if the marking or the table says so.
    pub current: Option<&'static str>,
    pub source: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Amount {
    pub text: String,
    pub pf: f64,
    pub nf: f64,
    pub uf: f64,
    pub farads: f64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Tolerance {
    pub letter: Option<char>,
    pub text: String,
    pub lowest: Amount,
    pub highest: Amount,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Codes {
    pub three_digit: Option<String>,
    pub decimal_r: Option<String>,
    pub letter: Vec<String>,
    pub eia_198: Option<String>,
    pub plain: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Near {
    pub capacitance: String,
    pub pf: f64,
    pub code: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Capacitor {
    pub input: String,
    pub form: &'static str,
    pub capacitance: Amount,
    pub tolerance: Option<Tolerance>,
    pub voltage: Option<Voltage>,
    pub dielectric: Option<String>,
    pub parts: Vec<Part>,
    pub codes: Codes,
    pub nearest_e24: Vec<Near>,
    pub alternatives: Vec<Alternative>,
    pub notes: Vec<String>,
    #[serde(skip)]
    pf: Dec,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Outcome {
    pub text: String,
    pub capacitors: Vec<Capacitor>,
}

fn amount(pf: Dec) -> Amount {
    Amount { text: show(pf), pf: pf.f64(), nf: pf.shift(-3).f64(), uf: pf.shift(-6).f64(), farads: pf.shift(-12).f64() }
}

fn range(pf: Dec, size: Size) -> (Dec, Dec) {
    let hundred = Dec::new(100, 0);
    match size {
        Size::Percent(down, up) => (pf.times(hundred.minus(down)).shift(-2), pf.times(hundred.plus(up)).shift(-2)),
        Size::Pico(d) => (pf.minus(d), pf.plus(d)),
    }
}

/// Reads one marking or value, or several separated by semicolons, `, ` or new lines.
pub fn calculate(marking: &str) -> Result<Outcome, String> {
    if marking.chars().count() > MAX_CHARS {
        return Err(format!("The input is longer than {MAX_CHARS} characters. Split the list."));
    }
    let list = parse::split_list(marking)?;
    let capacitors = list.into_iter().map(|(shown, main, extras)| capacitor(&shown, &main, extras)).collect::<Result<Vec<_>, String>>()?;
    let text = capacitors.iter().map(Capacitor::line).collect::<Vec<_>>().join("\n");
    Ok(Outcome { text, capacitors })
}

fn capacitor(shown: &str, main: &str, extras: parse::Extras) -> Result<Capacitor, String> {
    let p = parse::parse(shown, main, extras)?;
    let mut notes = p.notes;
    let tolerance = p.size.map(|size| {
        let (low, high) = range(p.pf, size);
        if low.m == 0 {
            notes.push("The tolerance is as large as the value, so the lowest value is shown as 0.".into());
        }
        Tolerance { letter: p.letter, text: parse::size_text(size), lowest: amount(low), highest: amount(high) }
    });
    if p.form == "eia_198" {
        notes.push("The two-character code is for SMD parts. Most SMD ceramic capacitors have no marking at all.".into());
    }
    let mut alternatives = p.alternatives;
    let value = p.pf.f64();
    alternatives.retain(|a| a.pf != value);
    Ok(Capacitor {
        input: shown.trim().to_string(),
        form: p.form,
        capacitance: amount(p.pf),
        tolerance,
        voltage: p.voltage,
        dielectric: p.dielectric,
        parts: p.parts,
        codes: encode::codes(p.pf),
        nearest_e24: encode::nearest(p.pf),
        alternatives,
        notes,
        pf: p.pf,
    })
}

impl Capacitor {
    /// The value for a code, and the code for a value.
    fn headline(&self) -> String {
        if self.form != "value" {
            return format!("{} = {}", self.input, self.capacitance.text);
        }
        let c = &self.codes;
        let letter = self.tolerance.as_ref().and_then(|t| t.letter).map_or(String::new(), |l| l.to_string());
        match c.decimal_r.as_ref().or(c.three_digit.as_ref()) {
            Some(code) => format!("{} = code {code}{letter}", self.input),
            None => format!("{}: no three-digit code", self.input),
        }
    }

    /// `104K = 100 nF (100,000 pF, 0.1 µF), ±10%, 90 nF to 110 nF`
    fn line(&self) -> String {
        let main = &self.capacitance.text;
        let all = [format!("{} pF", self.pf.grouped()), format!("{} nF", self.pf.shift(-3).grouped()), format!("{} µF", self.pf.shift(-6).grouped())];
        let others: Vec<&str> = all.iter().filter(|t| *t != main).map(String::as_str).collect();
        let mut out = format!("{} ({})", self.headline(), others.join(", "));
        if self.form == "value" {
            out = format!("{} ({})", self.headline(), all.join(", "));
        }
        if let Some(t) = &self.tolerance {
            out.push_str(&format!(", {}, {} to {}", t.text, t.lowest.text, t.highest.text));
        }
        if let Some(v) = &self.voltage {
            out.push_str(&format!(", {}", v.text()));
        }
        out
    }

    fn report(&self) -> String {
        let mut out = vec![self.headline()];
        out.push(format!(
            "{} pF = {} nF = {} µF = {} F",
            self.pf.grouped(),
            self.pf.shift(-3).grouped(),
            self.pf.shift(-6).grouped(),
            if self.pf.order() < 9 { self.pf.shift(-12).scientific() } else { self.pf.shift(-12).grouped() }
        ));
        match &self.tolerance {
            Some(t) => out.push(format!("Tolerance: {}, so {} to {}", t.text, t.lowest.text, t.highest.text)),
            None => out.push("Tolerance: not in the marking".into()),
        }
        match &self.voltage {
            Some(v) => out.push(format!("Rated voltage: {}", v.text())),
            None => out.push("Rated voltage: not in the marking".into()),
        }
        out.push("\nHow it was read".into());
        out.extend(self.parts.iter().map(|p| format!("{}: {}", p.part, p.meaning)));
        out.push(format!("\nCodes for {}", self.capacitance.text));
        out.extend(self.code_lines());
        if !self.alternatives.is_empty() {
            out.push("\nOther readings".into());
            out.extend(self.alternatives.iter().map(|a| format!("{}: {}", a.capacitance, a.reading)));
        }
        if !self.notes.is_empty() {
            out.push("\nNotes".into());
            out.extend(self.notes.iter().cloned());
        }
        out.join("\n")
    }

    fn code_lines(&self) -> Vec<String> {
        let c = &self.codes;
        let letter = self.tolerance.as_ref().and_then(|t| t.letter);
        let with = |code: &str| letter.map_or(code.to_string(), |l| format!("{code}{l}"));
        let mut out = Vec::new();
        match &c.three_digit {
            Some(code) => out.push(format!("Three digits: {}", with(code))),
            None => out.push("Three digits: none, because the value does not fit two digits and a multiplier".into()),
        }
        if let Some(code) = &c.plain {
            out.push(format!("Two digits: {}", with(code)));
        }
        if let Some(code) = &c.decimal_r {
            out.push(format!("With R: {}", with(code)));
        }
        if !c.letter.is_empty() {
            out.push(format!("With a letter: {}", c.letter.iter().map(|l| with(l)).collect::<Vec<_>>().join(" or ")));
        }
        if let Some(code) = &c.eia_198 {
            out.push(format!("SMD, two characters (EIA-198): {code}"));
        }
        if !self.nearest_e24.is_empty() {
            let near: Vec<String> = self.nearest_e24.iter().map(|n| n.code.as_ref().map_or(n.capacitance.clone(), |c| format!("{} ({c})", n.capacitance))).collect();
            out.push(format!("Nearest standard values (E24): {}", near.join(" and ")));
        }
        out
    }
}

impl Voltage {
    fn text(&self) -> String {
        let current = match self.current { Some("ac") => " AC", Some(_) => " DC", None => "" };
        match &self.code {
            Some(c) => format!("{} V{current} (code {c})", self.shown),
            None => format!("{} V{current}", self.shown),
        }
    }
}

impl Outcome {
    /// For the page.
    pub fn report(&self) -> String {
        self.capacitors.iter().map(Capacitor::report).collect::<Vec<_>>().join("\n\n\n")
    }
}
