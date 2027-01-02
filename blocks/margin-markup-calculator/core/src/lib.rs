//! Margin and markup from any two of cost, selling price, profit, margin and markup, with
//! exact fractions.
//!
//! margin = (price − cost) ÷ price, markup = (price − cost) ÷ cost, with the price
//! without tax. Nothing is rounded before it is shown.
mod parse;
mod show;
mod solve;
#[cfg(test)]
mod tests;

pub use parse::{Field, MAX_AMOUNT, MAX_CHARS, MAX_DECIMALS, MAX_PERCENT, MAX_TAX};
pub use show::Shown;

use num_rational::BigRational;
use num_traits::{One, Signed, Zero};
use parse::{blank, Percent, Value};
use solve::Given;

pub const DECIMALS: [&str; 8] = ["auto", "0", "1", "2", "3", "4", "5", "6"];

/// All fields as text, blank if not used.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input<'a> {
    pub cost: Field<'a>,
    pub price: Field<'a>,
    pub profit: Field<'a>,
    pub margin: Field<'a>,
    pub markup: Field<'a>,
    pub tax_rate: Field<'a>,
    pub price_includes_tax: bool,
    pub discount: Field<'a>,
    pub decimals: &'a str,
}

/// One price with what follows from it. Margin and markup are in percent, and None if
/// they would be a division by 0.
#[derive(Debug)]
pub struct Sale {
    pub cost: Option<Shown>,
    pub price: Option<Shown>,
    pub profit: Option<Shown>,
    pub margin: Option<Shown>,
    pub markup: Option<Shown>,
    pub tax: Option<Shown>,
    pub price_with_tax: Option<Shown>,
}

#[derive(Debug)]
pub struct Read {
    pub field: &'static str,
    pub entered: String,
    pub read_as: String,
}

#[derive(Debug)]
pub struct Output {
    /// What was calculated, in one line.
    pub summary: String,
    pub sale: Sale,
    pub tax_rate: Option<Shown>,
    pub discount: Option<Shown>,
    /// After the discount.
    pub discounted: Option<Sale>,
    /// The discount that leaves no profit, in percent.
    pub zero_profit_discount: Option<Shown>,
    pub formulas: Vec<String>,
    pub inputs: Vec<Read>,
    pub notes: Vec<String>,
}

/// How amounts are shown.
struct Money {
    decimals: usize,
    keep_small: bool,
}

impl Money {
    fn show(&self, v: &BigRational) -> Shown {
        show::amount(v, self.decimals, self.keep_small)
    }

    /// An entered amount keeps all its decimals.
    fn entered(&self, value: &Value) -> Shown {
        show::amount(&value.v, self.decimals.max(value.decimals), false)
    }
}

const PERCENT_DECIMALS: usize = 2;

fn pct(share: &BigRational) -> Shown {
    show::percent(share, PERCENT_DECIMALS)
}

fn pct_entered(value: &Value) -> Shown {
    show::percent(&value.v, PERCENT_DECIMALS.max(value.decimals))
}

/// `Name = left = result`, with ≈ if a number in it is rounded.
fn formula(name: &str, rule: &str, parts: &[&Shown], units: &[&str], result: &Shown, unit: &str) -> String {
    let mut numbers = rule.to_string();
    for (i, (part, u)) in parts.iter().zip(units).enumerate() {
        let text = format!("{}{u}", part.grouped());
        numbers = numbers.replace(&format!("{{{i}}}"), &if text.starts_with('-') { format!("({text})") } else { text });
    }
    let sign = if result.exact && parts.iter().all(|p| p.exact) { '=' } else { '≈' };
    format!("{name} = {numbers} {sign} {}{unit}", result.grouped())
}

fn relation(shown: &Shown) -> char {
    if shown.exact { '=' } else { '≈' }
}

/// `margin = 40%`, or `no margin`.
fn said(name: &str, value: &Option<Shown>) -> String {
    match value {
        Some(s) => format!("{name} {} {}%", relation(s), s.grouped()),
        None => format!("{name}: none"),
    }
}

fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |c| c.to_uppercase().collect::<String>() + chars.as_str())
}

/// Two shown numbers add up to a third one.
fn adds_up(a: &Option<Shown>, b: &Option<Shown>, sum: &Option<Shown>) -> bool {
    let value = |s: &Option<Shown>| s.as_ref().and_then(|s| {
        let (w, f) = s.text.split_once('.').unwrap_or((&s.text, ""));
        let n: num_bigint::BigInt = format!("{w}{f}").parse().ok()?;
        Some(BigRational::new(n, num_traits::pow(10.into(), f.len())))
    });
    match (value(a), value(b), value(sum)) {
        (Some(a), Some(b), Some(s)) => a + b == s,
        _ => true,
    }
}

/// The entered value is the result, rounded to the decimals of the entered value.
fn agrees(entered: &Value, result: &BigRational, is_percent: bool) -> bool {
    let places = entered.decimals + if is_percent { 2 } else { 0 };
    let unit = BigRational::new(1.into(), num_traits::pow(10.into(), places));
    (&entered.v - result).abs() * BigRational::from(num_bigint::BigInt::from(2)) <= unit
}

pub fn calculate(input: &Input) -> Result<Output, String> {
    let mut notes = Vec::new();
    let mut inputs = Vec::new();
    let fixed: Option<usize> = match input.decimals.trim() {
        "" | "auto" => None,
        d if DECIMALS.contains(&d) => d.parse().ok(),
        d => return Err(format!("decimals is \"{}\", but must be auto or a whole number from 0 to 6.", gizza_ai_number_text::shorten(d, 20))),
    };

    let used = |f: &Field| !blank(f.text);
    let mut money = |name: &'static str, field: &Field| -> Result<Option<Value>, String> {
        if used(field) { parse::amount(name, *field, &mut notes).map(Some) } else { Ok(None) }
    };
    let cost = money("cost", &input.cost)?;
    let price = money("price", &input.price)?;
    let profit = money("profit", &input.profit)?;
    let mut share = |name: &'static str, kind: Percent, field: &Field| -> Result<Option<Value>, String> {
        if used(field) { parse::percent(name, kind, *field, &mut notes).map(Some) } else { Ok(None) }
    };
    let margin = share("margin", Percent::Margin, &input.margin)?;
    let markup = share("markup", Percent::Markup, &input.markup)?;
    let tax_rate = share("tax_rate", Percent::Tax, &input.tax_rate)?;
    let discount = share("discount", Percent::Discount, &input.discount)?;

    // Amounts in different currencies cannot be subtracted.
    let amounts = [("cost", cost.clone()), ("price", price.clone()), ("profit", profit.clone())];
    let signs: Vec<_> = amounts.iter().filter_map(|(n, v)| v.as_ref().and_then(|v| v.currency).map(|c| (*n, c))).collect();
    for (i, (a, x)) in signs.iter().enumerate() {
        if let Some((b, y)) = signs[i + 1..].iter().find(|(_, y)| !parse::compatible(*x, *y)) {
            return Err(format!("The {a} is in {} and the {b} is in {}. Convert one of them, so that both have the same currency.", x.0, y.0));
        }
    }

    // The price that counts is the one without tax.
    let rate = tax_rate.as_ref().map(|t| t.v.clone());
    let mut includes = false;
    if input.price_includes_tax {
        match (&price, &rate) {
            (Some(_), Some(_)) => includes = true,
            (Some(_), None) => return Err("price_includes_tax is on, but tax_rate is empty. Write the tax rate, such as 20%, or turn price_includes_tax off.".into()),
            (None, _) => notes.push("price_includes_tax was not used, because no price was entered.".into()),
        }
    }
    let net = price.as_ref().map(|p| match &rate {
        Some(t) if includes => &p.v / (BigRational::one() + t),
        _ => p.v.clone(),
    });

    // Two values are used. More are accepted if they agree with those two.
    let entered = [("cost", cost.is_some()), ("price", price.is_some()), ("profit", profit.is_some()), ("margin", margin.is_some()), ("markup", markup.is_some())];
    let names: Vec<&str> = entered.iter().filter(|(_, there)| *there).map(|(n, _)| *n).collect();
    // A margin and a markup alone: the margin is used.
    let count = if names == ["margin", "markup"] { 1 } else { 2 };
    let (base, extra) = names.split_at(names.len().min(count));
    let keep = |name: &str, v: &Option<Value>| v.clone().filter(|_| base.contains(&name));
    let (all_profit, all_margin, all_markup) = (profit, margin, markup);
    let (profit, margin, markup) = (keep("profit", &all_profit), keep("margin", &all_margin), keep("markup", &all_markup));
    let v = |x: &Option<Value>| x.as_ref().map(|x| x.v.clone());
    let given = match (v(&cost), net, v(&profit), v(&margin), v(&markup)) {
        (Some(c), Some(p), None, None, None) => Given::CostPrice(c, p),
        (Some(c), None, Some(g), None, None) => Given::CostProfit(c, g),
        (Some(c), None, None, Some(m), None) => Given::CostMargin(c, m),
        (Some(c), None, None, None, Some(k)) => Given::CostMarkup(c, k),
        (None, Some(p), Some(g), None, None) => Given::PriceProfit(p, g),
        (None, Some(p), None, Some(m), None) => Given::PriceMargin(p, m),
        (None, Some(p), None, None, Some(k)) => Given::PriceMarkup(p, k),
        (None, None, Some(g), Some(m), None) => Given::ProfitMargin(g, m),
        (None, None, Some(g), None, Some(k)) => Given::ProfitMarkup(g, k),
        (None, None, None, Some(m), None) => Given::Margin(m),
        (None, None, None, None, Some(k)) => Given::Markup(k),
        _ if names.is_empty() => return Err("Enter two of cost, price, profit, margin and markup, or only a margin or only a markup to convert it.".into()),
        _ => return Err(format!("Only the {} is filled in. Enter one more of cost, price, profit, margin and markup.", names[0])),
    };
    let (c, p) = solve::solve(&given)?;
    let calculated = [
        ("profit", &all_profit, Some(&p - &c), false),
        ("margin", &all_margin, solve::margin(&c, &p), true),
        ("markup", &all_markup, solve::markup(&c, &p), true),
    ];
    for (name, value, result, is_percent) in &calculated {
        let Some(value) = value.as_ref().filter(|_| extra.contains(name)) else { continue };
        if !result.as_ref().is_some_and(|r| agrees(value, r, *is_percent)) {
            let (show, unit): (fn(&BigRational, usize) -> Shown, _) = if *is_percent { (show::percent, "%") } else { (|v, d| show::amount(v, d, true), "") };
            let follows = result.as_ref().map_or(format!("no {name}"), |r| {
                let s = show(r, value.decimals.max(2));
                format!("a {name} of {}{}{unit}", if s.exact { "" } else { "about " }, s.grouped())
            });
            return Err(format!(
                "The values do not fit together. From the {} follows {follows}, not {}{unit}. Two values are enough: leave the others empty.",
                base.join(" and the "),
                show(&value.v, value.decimals.max(2)).grouped()
            ));
        }
    }
    if !extra.is_empty() {
        let (word, verb) = if extra.len() == 1 { ("value", "fits") } else { ("values", "fit") };
        notes.push(format!("The result was calculated from the {}. The other {word} ({}) {verb} it, as far as the entered decimals go.", base.join(" and the "), extra.join(", ")));
    }
    let only_percent = matches!(given, Given::Margin(_) | Given::Markup(_));

    let most = amounts.iter().filter_map(|(_, v)| v.as_ref().map(|v| v.decimals)).max().unwrap_or(0);
    let money = Money { decimals: fixed.unwrap_or(most.clamp(2, 4)), keep_small: fixed.is_none() };
    // What was entered is shown as it is.
    let sale_of = |c: &BigRational, p: &BigRational, first: bool| {
        let pick = |v: &BigRational, e: &Option<Value>| match e {
            Some(e) if first => money.entered(e),
            _ => money.show(v),
        };
        let some = |s: Shown| (!only_percent).then_some(s);
        let pick_percent = |s: Option<BigRational>, e: &Option<Value>| match e {
            Some(e) if first => s.map(|_| pct_entered(e)),
            _ => s.as_ref().map(pct),
        };
        let taxed = rate.as_ref().filter(|_| !only_percent);
        Sale {
            cost: some(if let Some(e) = &cost { money.entered(e) } else { money.show(c) }),
            price: some(if includes { money.show(p) } else { pick(p, &price) }),
            profit: some(pick(&(p - c), &profit)),
            margin: pick_percent(solve::margin(c, p), &margin),
            markup: pick_percent(solve::markup(c, p), &markup),
            tax: taxed.map(|t| money.show(&(p * t))),
            price_with_tax: taxed.map(|t| if includes { pick(&(p * (BigRational::one() + t)), &price) } else { money.show(&(p * (BigRational::one() + t))) }),
        }
    };
    let sale = sale_of(&c, &p, true);
    let after = discount.as_ref().map(|d| &p * (BigRational::one() - &d.v));
    let discounted = after.as_ref().map(|a| sale_of(&c, a, false));
    let rate_shown = tax_rate.as_ref().map(pct_entered);
    let discount_shown = discount.as_ref().map(pct_entered);

    // Formulas
    let mut formulas = Vec::new();
    let unknown = Shown { text: String::new(), exact: true };
    let get = |s: &Option<Shown>| s.clone().unwrap_or_else(|| unknown.clone());
    let (sc, sp, sg) = (get(&sale.cost), get(&sale.price), get(&sale.profit));
    let (sm, sk) = (get(&sale.margin), get(&sale.markup));
    let (em, ek) = (margin.as_ref().map(pct_entered).unwrap_or(sm.clone()), markup.as_ref().map(pct_entered).unwrap_or(sk.clone()));
    if let (true, Some(t), Some(full)) = (includes, &rate_shown, &sale.price_with_tax) {
        formulas.push(formula("Price without tax = price with tax ÷ (1 + tax rate)", "{0} ÷ (1 + {1})", &[full, t], &["", "%"], &sp, ""));
    }
    let price_from_cost = || formula("Price = cost + profit", "{0} + {1}", &[&sc, &sg], &["", ""], &sp, "");
    let cost_from_price = || formula("Cost = price − profit", "{0} − {1}", &[&sp, &sg], &["", ""], &sc, "");
    match &given {
        Given::CostPrice(..) | Given::Margin(_) | Given::Markup(_) => {}
        Given::CostProfit(..) => formulas.push(price_from_cost()),
        Given::CostMargin(..) => formulas.push(formula("Price = cost ÷ (1 − margin)", "{0} ÷ (1 − {1})", &[&sc, &em], &["", "%"], &sp, "")),
        Given::CostMarkup(..) => formulas.push(formula("Price = cost × (1 + markup)", "{0} × (1 + {1})", &[&sc, &ek], &["", "%"], &sp, "")),
        Given::PriceProfit(..) => formulas.push(cost_from_price()),
        Given::PriceMargin(..) => formulas.push(formula("Cost = price × (1 − margin)", "{0} × (1 − {1})", &[&sp, &em], &["", "%"], &sc, "")),
        Given::PriceMarkup(..) => formulas.push(formula("Cost = price ÷ (1 + markup)", "{0} ÷ (1 + {1})", &[&sp, &ek], &["", "%"], &sc, "")),
        Given::ProfitMargin(..) => {
            formulas.push(formula("Price = profit ÷ margin", "{0} ÷ {1}", &[&sg, &em], &["", "%"], &sp, ""));
            formulas.push(cost_from_price());
        }
        Given::ProfitMarkup(..) => {
            formulas.push(formula("Cost = profit ÷ markup", "{0} ÷ {1}", &[&sg, &ek], &["", "%"], &sc, ""));
            formulas.push(price_from_cost());
        }
    }
    match &given {
        Given::Margin(_) => formulas.push(formula("Markup = margin ÷ (1 − margin)", "{0} ÷ (1 − {0})", &[&em], &["%"], &sk, "%")),
        Given::Markup(_) if sale.margin.is_some() => formulas.push(formula("Margin = markup ÷ (1 + markup)", "{0} ÷ (1 + {0})", &[&ek], &["%"], &sm, "%")),
        Given::Markup(_) => {}
        _ => {
            if !matches!(given, Given::CostProfit(..) | Given::PriceProfit(..) | Given::ProfitMargin(..) | Given::ProfitMarkup(..)) {
                formulas.push(formula("Profit = price − cost", "{0} − {1}", &[&sp, &sc], &["", ""], &sg, ""));
            }
            if sale.margin.is_some() {
                formulas.push(formula("Margin = (price − cost) ÷ price", "{0} ÷ {1}", &[&sg, &sp], &["", ""], &sm, "%"));
            }
            if sale.markup.is_some() {
                formulas.push(formula("Markup = (price − cost) ÷ cost", "{0} ÷ {1}", &[&sg, &sc], &["", ""], &sk, "%"));
            }
        }
    }
    if let (Some(d), Some(s)) = (&discount_shown, &discounted) {
        if only_percent {
            if let (Some(after), true) = (&s.margin, sale.margin.is_some()) {
                formulas.push(formula("Margin after discount = 1 − (1 − margin) ÷ (1 − discount)", "1 − (1 − {0}) ÷ (1 − {1})", &[&sm, d], &["%", "%"], after, "%"));
            }
        } else {
            formulas.push(formula("Price after discount = price × (1 − discount)", "{0} × (1 − {1})", &[&sp, d], &["", "%"], &get(&s.price), ""));
            if let Some(after) = &s.margin {
                formulas.push(formula("Margin after discount = (price − cost) ÷ price", "{0} ÷ {1}", &[&get(&s.profit), &get(&s.price)], &["", ""], after, "%"));
            }
        }
    }

    // How each field was read
    let trimmed = |f: &Field| gizza_ai_number_text::shorten(f.text.trim(), 60);
    let mut read = |field: &'static str, f: &Field, read_as: String| inputs.push(Read { field, entered: trimmed(f), read_as });
    let money_read = |v: &Value| money.entered(v).grouped();
    let percent_read = |v: &Value| {
        let s = pct_entered(v);
        format!("{}{}%", if s.exact { "" } else { "about " }, s.grouped())
    };
    if let Some(x) = &cost {
        read("cost", &input.cost, money_read(x));
    }
    if let Some(x) = &price {
        read("price", &input.price, format!("{}, the price {} tax{}", money_read(x), if includes { "with" } else { "without" }, if discount.is_some() { ", before the discount" } else { "" }));
    }
    if let Some(x) = &all_profit {
        read("profit", &input.profit, money_read(x));
    }
    if let Some(x) = &all_margin {
        read("margin", &input.margin, format!("{} of the price without tax", percent_read(x)));
    }
    if let Some(x) = &all_markup {
        read("markup", &input.markup, format!("{} of the cost", percent_read(x)));
    }
    if let Some(x) = &tax_rate {
        read("tax_rate", &input.tax_rate, format!("{} on top of the price without tax", percent_read(x)));
    }
    if let Some(x) = &discount {
        read("discount", &input.discount, format!("{} off the price", percent_read(x)));
    }

    // Notes
    if rate.is_some() && price.is_some() && !includes {
        notes.push("The price was read as the price without tax. If it includes the tax, turn on price_includes_tax.".into());
    }
    if rate.is_some() && only_percent {
        notes.push("tax_rate was not used: a margin and a markup do not depend on it, because both use the price without tax.".into());
    }
    let positive = |x: &BigRational| x.is_positive();
    let other_word = match &given {
        Given::CostMargin(c, m) if positive(m) => Some((&em, "margin", "markup", "price", c * (BigRational::one() + m))),
        Given::CostMarkup(c, k) if positive(k) && *k < BigRational::one() => Some((&ek, "markup", "margin", "price", c / (BigRational::one() - k))),
        Given::PriceMargin(p, m) if positive(m) => Some((&em, "margin", "markup", "cost", p / (BigRational::one() + m))),
        Given::PriceMarkup(p, k) if positive(k) && *k < BigRational::one() => Some((&ek, "markup", "margin", "cost", p * (BigRational::one() - k))),
        _ => None,
    };
    if let Some((s, word, other, what, v)) = other_word {
        let x = money.show(&v);
        let about = if s.exact { "" } else { "about " };
        let tax = if rate.is_some() && what == "price" { " without tax" } else { "" };
        notes.push(format!("{}{}% is a {word} here. With a {other} of {about}{}%, the {what}{tax} would be {}{}.", capital(about), s.grouped(), s.grouped(), if x.exact { "" } else { "about " }, x.grouped()));
    }
    if c > p {
        notes.push("The price is below the cost, so this is a loss. Profit, margin and markup are negative.".into());
    } else if c == p {
        notes.push("The price is equal to the cost, so there is no profit.".into());
    }
    if c.is_zero() {
        notes.push("The cost is 0. The margin is then 100%, and there is no markup, because that would be a division by 0.".into());
    }
    if p.is_zero() {
        notes.push("The price is 0. There is then no margin, because that would be a division by 0.".into());
    }
    if let Some(a) = &after {
        if a.is_zero() && !p.is_zero() {
            notes.push("After this discount the price is 0, so there is no margin.".into());
        } else if c > *a && c <= p {
            notes.push("After this discount the price is below the cost, so you sell at a loss.".into());
        }
    }
    let sums = |s: &Sale| adds_up(&s.cost, &s.profit, &s.price) && adds_up(&s.price, &s.tax, &s.price_with_tax);
    if !sums(&sale) || !discounted.as_ref().is_none_or(sums) {
        notes.push("Each amount was rounded on its own, so the sums can differ in the last decimal.".into());
    }

    // A discount equal to the margin leaves price = cost.
    let zero_profit_discount = (discount.is_some() && p >= c).then(|| solve::margin(&c, &p)).flatten().map(|m| match &margin {
        Some(e) => pct_entered(e),
        None => pct(&m),
    });

    let amount_said = |name: &str, s: &Option<Shown>| s.as_ref().map(|s| format!("{name} {} {}", relation(s), s.grouped()));
    let mut parts = Vec::new();
    let has_tax = rate.is_some() && !only_percent;
    if cost.is_none() {
        parts.extend(amount_said("cost", &sale.cost));
    }
    if price.is_none() || includes {
        parts.extend(amount_said(if has_tax { "price without tax" } else { "price" }, &sale.price));
    }
    if has_tax && !includes {
        parts.extend(amount_said("price with tax", &sale.price_with_tax));
    }
    if profit.is_none() {
        parts.extend(amount_said("profit", &sale.profit));
    }
    if margin.is_none() {
        parts.push(said("margin", &sale.margin));
    }
    if markup.is_none() {
        parts.push(said("markup", &sale.markup));
    }
    let mut summary = capital(&parts.join(", "));
    if let (Some(d), Some(s)) = (&discount_shown, &discounted) {
        let mut parts: Vec<String> = amount_said(if has_tax { "price without tax" } else { "price" }, &s.price).into_iter().collect();
        parts.extend(amount_said("price with tax", &s.price_with_tax));
        parts.push(said("margin", &s.margin));
        parts.push(said("markup", &s.markup));
        summary += &format!(". After {}{}% off: {}", if d.exact { "" } else { "about " }, d.grouped(), parts.join(", "));
    }

    Ok(Output { summary, sale, tax_rate: rate_shown, discount: discount_shown, discounted, zero_profit_discount, formulas, inputs, notes })
}

impl Output {
    /// The result as text for the page.
    pub fn report(&self) -> String {
        let mut lines = vec![self.summary.clone()];
        let with_tax = self.sale.tax.is_some();
        let table = |lines: &mut Vec<String>, s: &Sale| {
            let mut row = |name: &str, v: &Option<Shown>, unit: &str| {
                if let Some(v) = v {
                    lines.push(format!("{name} {} {}{unit}", relation(v), v.grouped()));
                }
            };
            row("Cost", &s.cost, "");
            row(if with_tax { "Selling price without tax" } else { "Selling price" }, &s.price, "");
            row("Tax", &s.tax, "");
            row("Selling price with tax", &s.price_with_tax, "");
            row("Profit", &s.profit, "");
            row("Margin", &s.margin, "% of the price");
            row("Markup", &s.markup, "% of the cost");
        };
        lines.push(String::new());
        table(&mut lines, &self.sale);
        if let (Some(d), Some(s)) = (&self.discount, &self.discounted) {
            lines.extend([String::new(), format!("After {}{}% off:", if d.exact { "" } else { "about " }, d.grouped())]);
            table(&mut lines, s);
            if let Some(z) = &self.zero_profit_discount {
                lines.push(format!("Discount that leaves no profit {} {}%, the same as the margin before it", relation(z), z.grouped()));
            }
        }
        if !self.formulas.is_empty() {
            lines.extend([String::new(), "Formulas:".into()]);
            lines.extend(self.formulas.iter().cloned());
        }
        lines.extend([String::new(), "How the input was read:".into()]);
        lines.extend(self.inputs.iter().map(|r| format!("{}: {}  →  {}", r.field, r.entered, r.read_as)));
        if !self.notes.is_empty() {
            lines.extend([String::new(), "Notes:".into()]);
            lines.extend(self.notes.iter().cloned());
        }
        lines.join("\n")
    }
}
