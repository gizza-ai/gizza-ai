//! The result as text.
use crate::{Near, Output, Run};
use gizza_ai_number_text::{fixed, group, plain};

pub const BASIS: &str = "Calculated for one solid, round wire from the ASTM B258 formula and the resistivity at 20 °C. Handbook tables can differ in the last digit, because they round the diameter first.";
pub const NO_AMPACITY: &str = "This is not the current that the wire can carry safely (ampacity). That depends on insulation, bundling, ambient temperature and the electrical code, such as NEC table 310.16.";
pub const NO_SAFETY_RATING: &str = "A voltage drop is not a safety rating: a wire with a small drop can still overheat. The safe current (ampacity) is not checked. It depends on insulation, bundling, ambient temperature and the electrical code, such as NEC table 310.16.";

/// For people: `211,600`, `0.3`.
pub fn digits(value: f64, significant: usize) -> String {
    group(&plain(value, significant))
}

/// Small values with a prefix: 4.5 mV, not 0.0045 V.
pub fn unit(value: f64, unit: &str) -> String {
    let (factor, prefix) = match value.abs() {
        v if v == 0.0 || v >= 0.1 => (1.0, ""),
        v if v >= 1e-4 => (1e3, "m"),
        v if v >= 1e-7 => (1e6, "µ"),
        v if v >= 1e-10 => (1e9, "n"),
        _ => (1e12, "p"),
    };
    format!("{} {prefix}{unit}", digits(value * factor, 5))
}

/// Four digits. `exceeded` is the limit that this value is above, even if both look the same.
fn percent(p: f64, exceeded: Option<f64>) -> String {
    if p < 0.0001 {
        return "less than 0.0001%".into();
    }
    let short = plain(p, 4);
    match exceeded {
        Some(l) if short == plain(l, 4) => "slightly more than ".to_string() + &digits(l, 5) + "%",
        _ => group(&short) + "%",
    }
}

fn compare(d: f64) -> String {
    match d {
        0.0 => "the same area".into(),
        d if d > 0.0 => format!("{}% more area", plain(d, 3)),
        d => format!("{}% less area", plain(-d, 3)),
    }
}

/// Feet and metres, for a length in metres.
fn length(m: f64) -> String {
    format!("{} m ({} ft)", digits(m, 5), digits(m / 0.3048, 4))
}

pub fn sentence(o: &Output, found: bool) -> String {
    let mut s = String::new();
    if found {
        if let Some(r) = &o.run {
            s = format!("Smallest wire for a drop of at most {}%: {}. ", digits(r.allowed_drop_percent.unwrap_or(3.0), 5), o.size);
        }
    }
    s += &format!(
        "{} {} wire at {} °C: {} mm diameter, {} mm², {} Ω/km ({} Ω per 1000 ft).",
        o.size,
        o.metal,
        plain(o.temperature_c, 5),
        digits(o.diameter_mm, 5),
        digits(o.area_mm2, 5),
        digits(o.ohm_per_km, 5),
        digits(o.ohm_per_1000_ft, 5)
    );
    if let Some(g) = &o.gauges {
        s += &format!(" Nearest: {}.", g.nearest.size);
    }
    if let Some((r, v)) = o.run.as_ref().and_then(|r| Some((r, r.voltage_drop_v?))) {
        s += &format!(" Voltage drop: {}", unit(v, "V"));
        if let (Some(p), Some(supply)) = (r.voltage_drop_percent, r.supply_voltage_v) {
            s += &format!(" ({} of {})", percent(p, r.exceeded()), unit(supply, "V"));
        }
        s.push('.');
        if let (false, Some(small)) = (found, &r.smallest_size) {
            s += &format!(" Smallest size within {}%: {}.", digits(r.allowed_drop_percent.unwrap_or(3.0), 5), small.size);
        }
    }
    s
}

impl Output {
    /// The result for the page.
    pub fn report(&self) -> String {
        let mut out = vec![format!("{}, {}, {} °C", self.size, self.metal, plain(self.temperature_c, 5))];
        let mut line = |name: &str, text: String| out.push(format!("{name}: {text}"));
        line("Diameter", format!("{} mm ({} in)", digits(self.diameter_mm, 5), digits(self.diameter_in, 5)));
        line("Area", format!("{} mm² ({} kcmil, {} circular mils)", digits(self.area_mm2, 5), digits(self.area_kcmil, 5), digits(self.circular_mils, 5)));
        line("Resistance", format!("{} Ω/km ({} Ω per 1000 ft)", digits(self.ohm_per_km, 5), digits(self.ohm_per_1000_ft, 5)));
        line("Nearest metric size", self.metric());
        if let Some(g) = &self.gauges {
            out.push(String::new());
            let near = |n: &Near| format!("{} ({} mm, {} mm², {})", n.size, digits(n.diameter_mm, 5), digits(n.area_mm2, 5), compare(n.area_difference_percent));
            out.push(format!("Nearest gauge: {}", near(&g.nearest)));
            // Without repeating the nearest one
            for (name, n) in [("Next thicker", &g.next_thicker), ("Next thinner", &g.next_thinner)] {
                if let Some(n) = n.as_ref().filter(|n| n.size != g.nearest.size) {
                    out.push(format!("{name}: {}", near(n)));
                }
            }
            if let Some(c) = g.calculated_gauge {
                out.push(format!("Calculated gauge number: {}", fixed(c, 2)));
            }
        }
        if let Some(r) = &self.run {
            out.push(String::new());
            r.report(&self.size, &mut out);
        }
        if !self.notes.is_empty() {
            out.push(String::new());
            out.push("Notes:".into());
            out.extend(self.notes.iter().map(|n| format!("- {n}")));
        }
        out.extend([String::new(), self.warning.into(), self.basis.into()]);
        out.join("\n")
    }

    fn metric(&self) -> String {
        let (Some(m), Some(d)) = (self.nearest_metric_mm2, self.nearest_metric_difference_percent) else {
            return "none, the IEC 60228 sizes start at 0.5 mm²".into();
        };
        if d == 0.0 {
            return format!("{} mm², a nominal size of IEC 60228", digits(m, 5));
        }
        let larger = self.next_larger_metric_mm2.map(|l| format!("; next larger: {} mm²", digits(l, 5))).unwrap_or_default();
        format!("{} mm² (not equal: {}){larger}", digits(m, 5), compare(d))
    }
}

impl Run {
    fn exceeded(&self) -> Option<f64> {
        self.allowed_drop_percent.filter(|_| self.within_allowed_drop == Some(false))
    }

    fn report(&self, size: &str, out: &mut Vec<String>) {
        out.push(format!("Run: {}, {} one way", self.system, length(self.one_way_length_m)));
        out.push(format!("Resistance of the run: {} ({})", unit(self.resistance_ohm, "Ω"), self.length_used));
        let (Some(i), Some(drop), Some(power)) = (self.current_a, self.voltage_drop_v, self.power_lost_w) else { return };
        match (self.voltage_drop_percent, self.supply_voltage_v) {
            (Some(p), Some(v)) => {
                let between = if self.system.starts_with("three") { " between two lines" } else { "" };
                out.push(format!("Voltage drop: {}, {} of {}{between}", unit(drop, "V"), percent(p, self.exceeded()), unit(v, "V")));
            }
            _ => out.push(format!("Voltage drop: {}", unit(drop, "V"))),
        }
        if let Some(v) = self.voltage_at_load_v {
            out.push(format!("Voltage at the load: {}", unit(v, "V")));
        }
        out.push(format!("Power lost in the wire: {} at {}", unit(power, "W"), unit(i, "A")));
        if let (Some(limit), Some(within)) = (self.allowed_drop_percent, self.within_allowed_drop) {
            let limit = digits(limit, 5);
            out.push(format!("Allowed drop: {limit}%, {size} is {}", if within { "within it" } else { "above it" }));
            let with = |d: &crate::SizeDrop| format!("{}, with a drop of {}", d.size, percent(d.drop_percent, None));
            out.push(match &self.smallest_size {
                Some(d) => format!("Smallest size within {limit}%: {}", with(d)),
                None => format!("Smallest size within {limit}%: none up to 2000 kcmil"),
            });
            if let Some(d) = &self.next_even_gauge {
                out.push(format!("Next even gauge, easier to buy: {}", with(d)));
            }
            if let Some(m) = self.longest_one_way_length_m {
                let feet = digits(crate::round_down(m / 0.3048), 5);
                out.push(format!("Longest run of {size} within {limit}%: {} m ({feet} ft) one way", digits(m, 5)));
            }
        }
        if let Some(c) = &self.calculation {
            out.push(format!("Calculation: {c}"));
        }
        out.push("Only the resistance counts (power factor 1), not reactance or skin effect.".into());
    }
}
