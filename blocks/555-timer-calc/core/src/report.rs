//! The result as text.
use crate::{show, Mode, Parts, Solution, Timing};
use show::{DIGITS, ECHO};

/// Six digits for a calculated resistor, all digits for one that was entered.
fn parts_text(mode: Mode, p: Parts, digits: usize) -> String {
    let r1 = show::ohms(p.r1, digits);
    match mode {
        Mode::Monostable => format!("R1 = {r1}"),
        _ => format!("R1 = {r1}, R2 = {}", show::ohms(p.r2, digits)),
    }
}

impl Solution {
    fn digits(&self) -> usize {
        if self.wanted.is_some() { DIGITS } else { ECHO }
    }

    /// The standard circuit never gets to 50%.
    pub fn duty_text(&self, duty: f64) -> String {
        show::percent(duty, if self.mode == Mode::Astable { 50.0 } else { 0.0 })
    }

    fn timing_text(&self, t: Timing) -> String {
        if self.mode == Mode::Monostable {
            return format!("Pulse width: {}", show::seconds(t.high));
        }
        format!(
            "Frequency: {}\nDuty cycle: {} (time high ÷ period)\nPeriod: {}\nTime high: {}\nTime low: {}",
            show::hertz(t.frequency()), self.duty_text(t.duty()), show::seconds(t.period()), show::seconds(t.high), show::seconds(t.low)
        )
    }

    /// One line for the answer.
    pub fn result(&self) -> String {
        let brief = |t: Timing| match self.mode {
            Mode::Monostable => format!("pulse width {}", show::seconds(t.high)),
            _ => format!("frequency {}, duty cycle {}", show::hertz(t.frequency()), self.duty_text(t.duty())),
        };
        match &self.standard {
            None => brief(self.timing),
            Some(s) => format!("{}; nearest {}: {}, which gives {}", parts_text(self.mode, self.parts, DIGITS), s.series, parts_text(self.mode, s.parts, ECHO), brief(s.timing)),
        }
    }

    /// The formula with the numbers in it.
    pub fn calculation(&self) -> String {
        let (r1, r2, c) = (show::ohms(self.parts.r1, self.digits()), show::ohms(self.parts.r2, self.digits()), show::farads(self.parts.c));
        let t = self.timing;
        match (self.mode, self.wanted) {
            (Mode::Monostable, None) => format!("t = ln 3 × R1 × C = 1.098612 × {r1} × {c} = {}", show::seconds(t.high)),
            (Mode::Monostable, Some(w)) => format!("R1 = t ÷ (ln 3 × C) = {} ÷ (1.098612 × {c}) = {r1}", show::seconds(w.pulse_width)),
            (Mode::Astable, None) => format!("f = 1 ÷ (ln 2 × (R1 + 2 × R2) × C) = 1 ÷ (0.693147 × ({r1} + 2 × {r2}) × {c}) = {}", show::hertz(t.frequency())),
            (Mode::Diode, None) => format!("f = 1 ÷ (ln 2 × (R1 + R2) × C) = 1 ÷ (0.693147 × ({r1} + {r2}) × {c}) = {}", show::hertz(t.frequency())),
            (Mode::Astable, Some(_)) => format!("R1 = (2 × duty − 1) ÷ (ln 2 × f × C) = {r1}; R2 = (1 − duty) ÷ (ln 2 × f × C) = {r2}"),
            (Mode::Diode, Some(_)) => format!("R1 = duty ÷ (ln 2 × f × C) = {r1}; R2 = (1 − duty) ÷ (ln 2 × f × C) = {r2}"),
        }
    }

    /// What the rounded constants of the datasheets give for the same parts.
    pub fn datasheet_value(&self) -> f64 {
        self.mode.datasheet(self.standard.map_or(self.parts, |s| s.parts))
    }

    pub fn datasheet_text(&self) -> String {
        match self.mode {
            Mode::Monostable => format!("{} with the rounded 1.1 of the datasheets (0.13% longer)", show::seconds(self.datasheet_value())),
            _ => format!("{} with the rounded 1.44 of the datasheets (0.19% lower)", show::hertz(self.datasheet_value())),
        }
    }

    fn spread_text(&self) -> Option<String> {
        let s = self.spread?;
        let plain = |v: f64| gizza_ai_number_text::plain(v, ECHO);
        let range = match self.mode {
            Mode::Monostable => format!("pulse width {} to {}", show::seconds(s.pulse_width.0), show::seconds(s.pulse_width.1)),
            _ => format!(
                "frequency {} to {}, duty cycle {}",
                show::hertz(s.frequency.0), show::hertz(s.frequency.1),
                // The capacitor does not change the duty cycle.
                if s.r_tolerance > 0.0 { format!("{} to {}", self.duty_text(s.duty.0), self.duty_text(s.duty.1)) } else { "unchanged".into() }
            ),
        };
        Some(format!("With resistors ±{}% and capacitor ±{}%: {range}. The timer itself adds to this.", plain(s.r_tolerance), plain(s.c_tolerance)))
    }

    pub fn report(&self) -> String {
        let circuit = match self.mode {
            Mode::Astable => "astable",
            Mode::Diode => "astable with a diode across R2",
            Mode::Monostable => "monostable",
        };
        let c = show::farads_twice(self.parts.c);
        let mut out = String::new();
        match (&self.wanted, &self.standard) {
            (Some(w), Some(s)) => {
                let wanted = match self.mode {
                    Mode::Monostable => show::seconds(w.pulse_width),
                    _ => format!("{}, duty cycle {}%", show::hertz(w.frequency), gizza_ai_number_text::plain(w.duty, ECHO)),
                };
                out += &format!("Calculated: {}\n", parts_text(self.mode, self.parts, DIGITS));
                out += &format!("Nearest {} values: {}\n\n", s.series, parts_text(self.mode, s.parts, ECHO));
                out += &format!("With the {} values:\n{}\n", s.series, self.timing_text(s.timing));
                let what = if self.mode == Mode::Monostable { "Pulse width" } else { "Frequency" };
                out += &format!("{what} compared with wanted: {}\n\n", show::change(s.error_percent));
                out += &format!("Circuit: {circuit}, C = {c}\nWanted: {wanted}\n");
            }
            _ => {
                out += &format!("{}\n\nCircuit: {circuit}, {}, C = {c}\n", self.timing_text(self.timing), parts_text(self.mode, self.parts, ECHO));
            }
        }
        out += &format!("Calculation: {}\n", self.calculation());
        out += &format!("Datasheet constant: {}", self.datasheet_text());
        if let Some(spread) = self.spread_text() {
            out += &format!("\n\nTolerances: {spread}");
        }
        if !self.notes.is_empty() {
            out += "\n\nNotes:";
            for note in &self.notes {
                out += &format!("\n- {note}");
            }
        }
        out
    }

    pub fn round(value: f64) -> f64 {
        show::round(value, DIGITS)
    }

    /// A part as in the text: entered values keep their digits.
    pub fn round_part(&self, value: f64) -> f64 {
        show::round(value, self.digits())
    }
}
