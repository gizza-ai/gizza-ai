//! Metric names, values and weights: CVSS v3.1 specification, tables 15 and 16.

pub struct Metric {
    pub key: &'static str,
    pub name: &'static str,
    /// Letter, name and weight. The weight of PR and MPR depends on the scope, see `weight`.
    pub values: &'static [(&'static str, &'static str, f64)],
}

const NOT_DEFINED: (&str, &str, f64) = ("X", "Not Defined", 1.0);

const REQUIREMENT: &[(&str, &str, f64)] = &[NOT_DEFINED, ("L", "Low", 0.5), ("M", "Medium", 1.0), ("H", "High", 1.5)];

/// The base metric with these values, and its modified version, which has Not Defined as well.
macro_rules! with_modified {
    ($base:ident, $modified:ident, $($value:expr),+) => {
        const $base: &[(&str, &str, f64)] = &[$($value),+];
        const $modified: &[(&str, &str, f64)] = &[NOT_DEFINED, $($value),+];
    };
}

with_modified!(AV, MAV, ("N", "Network", 0.85), ("A", "Adjacent", 0.62), ("L", "Local", 0.55), ("P", "Physical", 0.2));
with_modified!(AC, MAC, ("L", "Low", 0.77), ("H", "High", 0.44));
with_modified!(PR, MPR, ("N", "None", 0.85), ("L", "Low", 0.62), ("H", "High", 0.27));
with_modified!(UI, MUI, ("N", "None", 0.85), ("R", "Required", 0.62));
with_modified!(SCOPE, MS, ("U", "Unchanged", 0.0), ("C", "Changed", 0.0));
with_modified!(IMPACT, MIMPACT, ("N", "None", 0.0), ("L", "Low", 0.22), ("H", "High", 0.56));

const fn metric(key: &'static str, name: &'static str, values: &'static [(&'static str, &'static str, f64)]) -> Metric {
    Metric { key, name, values }
}

/// In the order of table 15: base (0 to 7), temporal (8 to 10), environmental (11 to 21).
pub const METRICS: [Metric; 22] = [
    metric("AV", "Attack Vector", AV),
    metric("AC", "Attack Complexity", AC),
    metric("PR", "Privileges Required", PR),
    metric("UI", "User Interaction", UI),
    metric("S", "Scope", SCOPE),
    metric("C", "Confidentiality", IMPACT),
    metric("I", "Integrity", IMPACT),
    metric("A", "Availability", IMPACT),
    metric("E", "Exploit Code Maturity", &[NOT_DEFINED, ("U", "Unproven", 0.91), ("P", "Proof-of-Concept", 0.94), ("F", "Functional", 0.97), ("H", "High", 1.0)]),
    metric("RL", "Remediation Level", &[NOT_DEFINED, ("O", "Official Fix", 0.95), ("T", "Temporary Fix", 0.96), ("W", "Workaround", 0.97), ("U", "Unavailable", 1.0)]),
    metric("RC", "Report Confidence", &[NOT_DEFINED, ("U", "Unknown", 0.92), ("R", "Reasonable", 0.96), ("C", "Confirmed", 1.0)]),
    metric("CR", "Confidentiality Requirement", REQUIREMENT),
    metric("IR", "Integrity Requirement", REQUIREMENT),
    metric("AR", "Availability Requirement", REQUIREMENT),
    metric("MAV", "Modified Attack Vector", MAV),
    metric("MAC", "Modified Attack Complexity", MAC),
    metric("MPR", "Modified Privileges Required", MPR),
    metric("MUI", "Modified User Interaction", MUI),
    metric("MS", "Modified Scope", MS),
    metric("MC", "Modified Confidentiality", MIMPACT),
    metric("MI", "Modified Integrity", MIMPACT),
    metric("MA", "Modified Availability", MIMPACT),
];

pub const BASE: std::ops::Range<usize> = 0..8;
pub const TEMPORAL: std::ops::Range<usize> = 8..11;
pub const ENVIRONMENTAL: std::ops::Range<usize> = 11..22;

// Positions in METRICS.
pub const PRIVILEGES: usize = 2;
pub const SCOPE_AT: usize = 4;
/// From a base metric to its modified version.
pub const TO_MODIFIED: usize = 14;

/// Weight of a value. Scope has none: it selects the formula.
pub fn weight(at: usize, letter: &str, scope_changed: bool) -> f64 {
    match (at, letter) {
        (PRIVILEGES, "L") if scope_changed => 0.68,
        (PRIVILEGES, "H") if scope_changed => 0.5,
        _ => METRICS[at].values.iter().find(|v| v.0 == letter).map_or(1.0, |v| v.2),
    }
}
