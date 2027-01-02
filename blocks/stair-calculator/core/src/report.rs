//! The result as text.
use crate::show::{right, System};
use crate::{Flight, Stair, COMFORT_MM};

pub fn report(f: &Flight, r: &Stair) -> String {
    let s = f.system;
    let unit = s.unit();
    let top = if f.level { "the top tread is level with the upper floor" } else { "one fewer: the upper floor is the last step" };
    let range = match s {
        System::Metric => format!("{} to {} mm", COMFORT_MM.0, COMFORT_MM.1),
        System::Imperial => format!("{} to {} mm (23.6 to 25.2 in)", COMFORT_MM.0, COMFORT_MM.1),
    };
    let comfort = match s {
        System::Metric => format!("{} mm", r.comfort_mm),
        System::Imperial => format!("{} in ({} mm)", r.comfort_value, r.comfort_mm),
    };
    let plural = if r.treads == 1 { "tread" } else { "treads" };
    let mut out = vec![
        format!("{} risers of {} and {} {plural} of {}", r.risers, s.length(&f.riser), r.treads, s.length(&f.going)),
        String::new(),
        format!("Total rise: {}", s.long(&f.rise)),
        format!("Risers: {} ({})", r.risers, f.risers_from),
        format!("Treads: {} ({top})", r.treads),
        format!("Riser height: {}", s.length(&f.riser)),
        format!("Going (tread depth without nosing): {} ({})", s.length(&f.going), f.going_from),
        format!("Total run: {}", s.long(&f.run)),
        format!("Stringer length: {} {unit} (√(rise² + run²), before cutting)", r.stringer_length),
        format!("Angle: {}° (riser against going)", r.angle_degrees),
        format!("Comfort, 2 × riser + going: {comfort}, {} the rule of thumb of {range}", r.comfort),
    ];
    if !f.level {
        out.insert(9, format!("Along the step corners: {} {unit} ({} × √(riser² + going²))", r.pitch_line_length, r.treads));
    }
    if !r.checks.is_empty() {
        out.extend([String::new(), "Your limits".into()]);
        out.extend(r.checks.iter().map(|c| c.detail.clone()));
    }
    out.extend([String::new(), format!("Steps, in {}", if s == System::Metric { "mm" } else { "inches" }), format!("Height is from the lower floor, Mark is the same to the nearest {}, Distance is from the first riser.", s.mark_name())]);
    let header = ["Step", "Height", "Mark", "Distance"].map(String::from);
    let rows: Vec<[String; 4]> =
        std::iter::once(header).chain(r.steps.iter().map(|p| [p.step.to_string(), p.height.to_string(), p.mark.clone(), p.distance.to_string()])).collect();
    let width = |i: usize| rows.iter().map(|row| row[i].chars().count()).max().unwrap_or(0);
    let widths = [width(0), width(1), width(2), width(3)];
    out.extend(rows.iter().map(|row| (0..4).map(|i| right(&row[i], widths[i])).collect::<Vec<_>>().join("  ")));
    out.extend([String::new(), "Notes".into()]);
    out.extend(r.notes.iter().map(|n| format!("- {n}")));
    out.join("\n")
}
