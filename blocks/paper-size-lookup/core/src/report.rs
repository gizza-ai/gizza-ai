//! The result as text for the page.
use crate::{Lookup, Match, Near, Sheet};
use gizza_ai_number_text::{group, plain};

fn number(value: f64) -> String {
    plain(value, 12)
}

pub fn all_units(s: &Sheet, dpi: f64) -> String {
    format!(
        "{} × {} mm = {} × {} in = {} × {} px at {} DPI",
        number(s.width_mm), number(s.height_mm), number(s.width_in), number(s.height_in), s.width_px, s.height_px, number(dpi)
    )
}

/// "1 mm wider and 2.5 mm shorter" than the named size.
pub fn difference(near: &Near) -> String {
    let side = |d: f64, more: &str, less: &str, same: &str| match d {
        d if d > 0.0 => format!("{} mm {more}", number(d)),
        d if d < 0.0 => format!("{} mm {less}", number(-d)),
        _ => format!("the same {same}"),
    };
    format!("{} and {}", side(near.difference_width_mm, "wider", "narrower", "width"), side(near.difference_height_mm, "taller", "shorter", "height"))
}

fn lines(out: &mut Vec<String>, s: &Sheet, dpi: f64) {
    out.push(format!("Millimeters: {} × {} mm", number(s.width_mm), number(s.height_mm)));
    out.push(format!("Inches: {} × {} in", number(s.width_in), number(s.height_in)));
    out.push(format!("Pixels at {} DPI: {} × {} px", number(dpi), s.width_px, s.height_px));
    out.push(format!("Points (1/72 in): {} × {} pt (unrounded {} × {})", s.width_pt, s.height_pt, number(s.width_pt_exact), number(s.height_pt_exact)));
    out.push(format!("Area: {} cm² = {} m² = {} sq in", group(&number(s.area_cm2)), number(s.area_m2), group(&number(s.area_sq_in))));
    out.push(format!("Aspect ratio: 1 : {}", number(s.aspect_ratio)));
}

impl Lookup {
    pub fn report(&self) -> String {
        let mut out = vec![match (&self.size, self.matched) {
            // The lines below it have the other units.
            (Some(s), Some(Match::Name)) => format!("{}: {} × {} mm", s.name.as_deref().unwrap_or_default(), number(s.width_mm), number(s.height_mm)),
            _ => self.summary.clone(),
        }];
        if let (Some(size), Some(dpi)) = (&self.size, self.dpi) {
            let named = size.name.as_deref().unwrap_or_default();
            let given = self.given.as_ref().filter(|_| self.matched != Some(Match::Rounded));
            if let Some(given) = given {
                out.extend([String::new(), "Your size".into()]);
                lines(&mut out, given, dpi);
            }
            out.extend([String::new(), format!("{named}, {} ({})", size.orientation, size.standard.unwrap_or_default())]);
            lines(&mut out, size, dpi);
            let (of, sheet) = given.map_or((named, size), |g| ("your size", g));
            out.extend([String::new(), format!("Pixels of {of} at other resolutions")]);
            out.extend(sheet.pixels_by_dpi.iter().filter(|p| p.dpi != dpi).map(|p| format!("- {} DPI: {} × {} px", number(p.dpi), p.width, p.height)));
            if given.is_some() {
                out.extend([String::new(), "Nearest named sizes".into()]);
                out.extend(self.nearest.iter().map(|n| format!("- {} ({} × {} mm): yours is {}", n.name, number(n.width_mm), number(n.height_mm), difference(n))));
            }
        }
        if !self.readings.is_empty() {
            out.extend([String::new(), format!("{} on paper", self.read_as)]);
            out.extend(self.readings.iter().map(|r| {
                let near = match r.matched {
                    Match::Exact | Match::Name => r.nearest.name.clone(),
                    Match::Rounded => format!("{}, rounded", r.nearest.name),
                    Match::WithinTolerance => format!("{} within the ISO 216 tolerance, {}", r.nearest.name, difference(&r.nearest)),
                    Match::Nearest => format!("nearest {}, {}", r.nearest.name, difference(&r.nearest)),
                };
                format!("- {} DPI: {} × {} mm ({near})", number(r.dpi), number(r.width_mm), number(r.height_mm))
            }));
        }
        if !self.notes.is_empty() {
            out.extend([String::new(), "Notes".into()]);
            out.extend(self.notes.iter().map(|n| format!("- {n}")));
        }
        out.join("\n")
    }
}
