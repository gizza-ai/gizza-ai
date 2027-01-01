//! The result as text, for the page.
use crate::num::{text, R};
use crate::{indonesian, malay, parse, percent, probability, Forms, Odds, Payout, Row};
use num_traits::One;

pub fn decimal(b: &R) -> String {
    text(&(b + R::one()), 2, 4)
}

fn usual(f: &Forms) -> String {
    match (f.customary_fraction, f.customary_is_exact) {
        (Some(c), Some(true)) => c.to_string(),
        (Some(c), _) => format!("~{c}"),
        _ => "-".into(),
    }
}

/// One price, one form per line.
fn lines(f: &Forms, payout: &Option<Payout>, stake: &Option<String>) -> String {
    let fractional = f.fractional.as_deref().unwrap_or("-");
    let customary = match (f.customary_fraction, f.customary_is_exact) {
        (Some(c), Some(true)) if c == fractional => String::new(),
        (Some(c), Some(true)) => format!(" (the same as {c}, as bookmakers print it)"),
        (Some(c), _) => format!(" (nearest usual fraction: {c}, approximate, {} decimal)", text(&f.customary_value(), 2, 4)),
        _ => String::new(),
    };
    let rounded = match (&f.american_rounded, f.american_rounded_probability_percent) {
        (Some(r), Some(p)) => format!(" (rounded: {r}, which is {p:.2}%)"),
        _ => String::new(),
    };
    let mut out = format!(
        "Decimal:              {}\nFractional:           {fractional}{customary}\nAmerican:             {}{rounded}\nHong Kong:            {}\nIndonesian:           {}\nMalay:                {}\nImplied probability:  {}",
        decimal(&f.b),
        f.american,
        text(&f.b, 2, 4),
        text(&indonesian(&f.b), 2, 4),
        text(&malay(&f.b), 2, 4),
        percent(&probability(&f.b)),
    );
    if let (Some(p), Some(s)) = (payout, stake) {
        out += &format!("\n\nStake:                {s}\nProfit if it wins:    {}\nTotal return:         {}", p.texts.0, p.texts.1);
    }
    out
}

/// The first column to the left, the others to the right.
fn table(head: &[&str], rows: Vec<Vec<String>>) -> String {
    let widths: Vec<usize> = (0..head.len()).map(|i| rows.iter().map(|r| r[i].chars().count()).chain([head[i].len()]).max().unwrap_or(0).min(80)).collect();
    let line = |cells: Vec<&str>| {
        let cells: Vec<String> = cells.iter().zip(&widths).enumerate().map(|(i, (c, w))| if i == 0 { format!("{c:<w$}") } else { format!("{c:>w$}") }).collect();
        cells.join("  ").trim_end().to_string()
    };
    std::iter::once(line(head.to_vec())).chain(rows.iter().map(|r| line(r.iter().map(String::as_str).collect()))).collect::<Vec<_>>().join("\n")
}

fn title(r: &Row) -> String {
    match &r.name {
        Some(n) => format!("{n}: {}", r.input),
        None => r.input.clone(),
    }
}

fn conversions(rows: &[Row]) -> String {
    let paid = rows.iter().any(|r| r.payout.is_some());
    // The forms that are looked up most come first; narrow screens cut off the others.
    let mut head = vec!["Odds", "Decimal", "Fraction", "Usual", "American", "Probability"];
    if paid {
        head.extend(["Profit", "Return"]);
    }
    head.extend(["Hong Kong", "Indonesian", "Malay"]);
    let cells = |r: &Row| {
        let f = &r.forms;
        let mut c = vec![title(r), decimal(&f.b), f.fractional.clone().unwrap_or_else(|| "-".into()), usual(f), f.american.clone(), percent(&probability(&f.b))];
        if let Some(p) = &r.payout {
            c.extend([p.texts.0.clone(), p.texts.1.clone()]);
        }
        c.extend([text(&f.b, 2, 4), text(&indonesian(&f.b), 2, 4), text(&malay(&f.b), 2, 4)]);
        c
    };
    table(&head, rows.iter().map(cells).collect())
}

pub fn report(o: &Odds) -> String {
    let mut parts = vec![o.summary.clone()];
    if let [only] = &o.values[..] {
        parts = vec![format!("{}, read as {}", title(only), parse::reading(only.read_as)), lines(&only.forms, &only.payout, &o.stake_text)];
    }
    if let Some(m) = &o.market {
        let rows = o.values.iter().filter_map(|r| {
            let f = r.fair.as_ref()?;
            Some(vec![title(r), percent(&probability(&r.forms.b)), percent(&probability(&f.b)), decimal(&f.b), f.fractional.clone().unwrap_or_else(|| "-".into()), f.american.clone()])
        });
        parts.push(format!("Sum of the implied probabilities:  {}\nOverround:                         {}\nBookmaker's hold (1 - 1 / sum):    {}", percent(&m.sum), percent(&(&m.sum - R::one())), percent(&(R::one() - R::one() / &m.sum))));
        parts.push(format!("Fair odds, without the margin:\n{}", table(&["Outcome", "Implied", "Fair", "Decimal", "Fraction", "American"], rows.collect())));
    }
    if let Some(p) = &o.parlay {
        parts.push(format!("The whole parlay:\n{}", lines(&p.forms, &p.payout, &o.stake_text)));
    }
    if o.values.len() > 1 {
        let head = match (&o.market, &o.parlay) {
            (Some(_), _) => "The odds as given:\n",
            (_, Some(_)) => "The legs:\n",
            _ => "",
        };
        parts.push(format!("{head}{}", conversions(&o.values)));
        if o.values.iter().any(|r| r.forms.customary_is_exact == Some(false)) {
            parts.push("Fraction is exact. Usual is the fraction a bookmaker would print; ~ means approximate.".into());
        }
    }
    if !o.notes.is_empty() {
        parts.push(format!("Notes:\n{}", o.notes.iter().map(|n| format!("- {n}")).collect::<Vec<_>>().join("\n")));
    }
    parts.join("\n\n")
}
