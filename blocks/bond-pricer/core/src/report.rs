//! The result as text.
use crate::number::{fixed, short};
use crate::Valuation;

pub fn summary(v: &Valuation) -> String {
    let clean = format!("{} per 100 of face value", short(v.clean_price, 4));
    let y = format!("{}%", short(v.yield_to_maturity_percent, 6));
    let first = if v.solved_for == "price" { format!("At a yield of {y} the clean price is {clean}.") } else { format!("At a clean price of {clean} the yield to maturity is {y}.") };
    let second = if v.accrued_interest == 0.0 {
        " No interest has accrued, so this is also what the buyer pays.".to_string()
    } else {
        format!(" With accrued interest of {} the buyer pays {}.", short(v.accrued_interest, 4), short(v.dirty_price, 4))
    };
    first + &second
}

pub fn text(v: &Valuation) -> String {
    let mut out = format!("{}\n\n", v.summary);
    let a = &v.amounts;
    let heading = format!("For {}", fixed(a.face_amount, 2));
    let rows = [
        ("Clean price (quoted)", v.clean_price, a.clean_price),
        ("Accrued interest", v.accrued_interest, a.accrued_interest),
        ("Dirty price (paid)", v.dirty_price, a.dirty_price),
        ("Value of 1 basis point", v.basis_point_value, a.basis_point_value),
    ]
    .map(|(name, per_100, amount)| (name, fixed(per_100, 6), fixed(amount, if name.starts_with("Value") { 4 } else { 2 })));
    let w1 = rows.iter().map(|r| r.1.len()).max().unwrap_or(0).clamp(7, 80);
    let w2 = rows.iter().map(|r| r.2.len()).max().unwrap_or(0).clamp(heading.len().min(80), 80);
    out += &format!("{:<22}  {:>w1$}  {heading:>w2$}\n", "", "Per 100");
    for (name, per_100, amount) in &rows {
        out += &format!("{name:<22}  {per_100:>w1$}  {amount:>w2$}\n");
    }
    out.push('\n');
    let times = crate::terms::times(v.coupons_per_year);
    for (name, value) in [
        ("Yield to maturity", format!("{}% (compounded {times})", short(v.yield_to_maturity_percent, 6))),
        ("Effective annual yield", format!("{}%", short(v.effective_annual_yield_percent, 6))),
        ("Current yield", if v.clean_price > 0.0 { format!("{}%", short(v.current_yield_percent, 6)) } else { "none".into() }),
        ("Macaulay duration", format!("{} years", fixed(v.macaulay_duration_years, 6))),
        ("Modified duration", format!("{} years", fixed(v.modified_duration_years, 6))),
        ("Convexity", format!("{} years squared", fixed(v.convexity_years_squared, 6))),
    ] {
        out += &format!("{name:<22}  {value}\n");
    }
    if let (Some(s), Some(m), Some(p), Some(n), Some(d)) = (&v.settlement, &v.maturity, &v.previous_coupon_date, &v.next_coupon_date, &v.days) {
        out.push('\n');
        for (name, value) in [
            ("Settlement", s.clone()),
            ("Maturity", m.clone()),
            ("Previous coupon date", p.clone()),
            ("Next coupon date", n.clone()),
            ("Days accrued", format!("{} of {}", d.accrued, short(d.in_coupon_period, 4))),
            ("Days to next coupon", short(d.to_next_coupon, 4)),
        ] {
            out += &format!("{name:<22}  {value}\n");
        }
    }
    if !v.notes.is_empty() {
        out += "\nNotes\n";
        v.notes.iter().for_each(|n| out += &format!("- {n}\n"));
    }
    out += "\nConventions\n";
    v.conventions.iter().for_each(|c| out += &format!("- {c}\n"));

    out += &format!("\nCash flows for a face amount of {} ({} left)\n", fixed(a.face_amount, 2), if v.payments_left == 1 { "1 payment".into() } else { format!("{} payments", v.payments_left) });
    let header = [if v.settlement.is_some() { "Date" } else { "No." }, "Years", "Payment", "Present value"].map(String::from);
    let mut table = vec![header];
    for (i, c) in v.cash_flows.iter().enumerate() {
        table.push([c.date.clone().unwrap_or_else(|| (i + 1).to_string()), fixed(c.years, 4), fixed(c.payment, 2), fixed(c.present_value, 2)]);
    }
    let widths: [usize; 4] = std::array::from_fn(|i| table.iter().map(|r| r[i].len()).max().unwrap_or(0).min(80));
    for r in &table {
        out += &format!("{:<a$}  {:>b$}  {:>c$}  {:>d$}\n", r[0], r[1], r[2], r[3], a = widths[0], b = widths[1], c = widths[2], d = widths[3]);
    }
    out.trim_end().to_string()
}
