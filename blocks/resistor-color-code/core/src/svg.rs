//! The band picture. Only fixed text and table values go into it, never user text.
use crate::Report;
use std::fmt::Write;

const WIDTH: usize = 640;
const BODY: (usize, usize) = (70, 500);

pub fn draw(r: &Report) -> String {
    let names: Vec<_> = r.colors.iter().map(|c| c.name).collect();
    let title = format!("Resistor {}: {}", r.headline(), names.join(", "));
    let mut s = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH} 210" width="{WIDTH}" height="210" role="img" font-family="system-ui, sans-serif" text-anchor="middle"><title>{title}</title><rect width="{WIDTH}" height="210" fill="#ffffff"/><path d="M0 75H{WIDTH}" stroke="#9aa3ad" stroke-width="8"/><rect x="{}" y="25" width="{}" height="100" rx="26" fill="#ead7b0" stroke="#8d7a50" stroke-width="2"/>"##,
        BODY.0, BODY.1
    );
    let n = r.colors.len();
    let roles = r.roles();
    // The last band after the multiplier stands apart, as on a real resistor.
    let gap = if n >= 4 { 26 } else { 0 };
    let pitch = if n == 1 { 0 } else { ((BODY.1 - 90 - gap) / (n - 1)).min(92) };
    let first = BODY.0 + (BODY.1 - gap - pitch * (n - 1)) / 2;
    for (i, c) in r.colors.iter().enumerate() {
        let after_gap = roles.get(i).is_some_and(|role| matches!(role, crate::Role::Tolerance | crate::Role::Tempco));
        let x = first + pitch * i + if after_gap { gap } else { 0 };
        let meaning = roles.get(i).and_then(|role| role.meaning(c)).unwrap_or_else(|| "0 Ω".into());
        let _ = write!(
            s,
            r##"<rect x="{}" y="26" width="30" height="98" fill="{}" stroke="#000000" stroke-opacity="0.45"/><text x="{x}" y="156" font-size="16" fill="#111827">{}</text><text x="{x}" y="180" font-size="15" fill="#4b5563">{meaning}</text>"##,
            x - 15,
            c.css,
            c.name
        );
    }
    s + "</svg>"
}
